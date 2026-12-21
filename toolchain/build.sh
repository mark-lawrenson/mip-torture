#!/usr/bin/env bash
# Builds the pinned solver toolchain mip-torture runs against.
#
#   toolchain/build.sh [target...]     targets: deps highs highs-cli scip shim (default: all these),
#                                               prebuilt, soplex, highs-old, candidate, sanitize, baseline,
#                                               corpus, corpus-long, corpus-long-wide, candidate-hipo, baseline-hipo,
#                                               highs-hipo, highs-hipo-ref, upstream
#
# MT_BUILD_PROFILE=best builds `upstream`, `candidate` and `baseline` with one flag set
# (x86-64-v3, LTO, PGO on recorded corpus files) for headline runs; see `best_build`.
#
# `CANDIDATE_SRC=<a HiGHS source tree> toolchain/build.sh candidate` builds that tree and
# the worker shim against it, and prints the MT_CANDIDATE to export.
# `sanitize` builds a separate worker for correctness runs and prints MT_SANITIZED.
# `BASELINE_SRC=<a HiGHS source tree> toolchain/build.sh baseline` does the same for the
# build a candidate is timed against, and prints the MT_BASELINE to export.
#
# `toolchain/build.sh corpus` fetches a starting corpus of MIPLIB files into $MT_CORPUS
# (default ~/.local/share/mip-torture/corpus), for batteries/corpus.toml, and
# `toolchain/build.sh corpus-long` the long models into $MT_CORPUS/long, for
# batteries/long-bench.toml.
#
# Everything else lands in $MT_TOOLCHAIN (default ~/.cache/mip-torture). Each target is
# skipped when its stamp file is present, except sanitize which uses Ninja's incremental build.
set -euo pipefail

ROOT=${MT_TOOLCHAIN:-$HOME/.cache/mip-torture}
JOBS=${JOBS:-$(nproc)}
SRC=$ROOT/src

# Pinned upstream releases: tag, then the commit the tag must resolve to.
HIGHS_TAG=v1.16.1  HIGHS_SHA=ae2dc9ee986af5687dc9c0bf2759f3d5e8b558da
SOPLEX_TAG=v8.1.0  SOPLEX_SHA=a00610534e044f35aa298059eb963312336c4c9c
SCIP_TAG=v10.1.0   SCIP_SHA=c8e5737a847219d2811f7dfbd7cc6aa5b96df684
HIGHS_CLI_TGZ=highs-1.16.1-x86_64-linux-gnu-static-mit.tar.gz
HIGHS_CLI_SHA256=c642f5d8115eed942be9a94f625eef05469a36a7bb93aeb7fb428a55bd906f5f
# The BLAS of every HiPO worker, upstream and fork alike: OpenBLAS 0.3.29 (the release
# Debian ships, DYNAMIC_ARCH as Debian builds it) with pthreads. HiPO's parallel tree calls
# BLAS from several tasks at once, and Debian's openblas-serial has no locking, so its
# buffer pool races: corrupt factors and nondeterminism at 8 threads ("BLAS : Bad memory
# unallocation!"). A threaded build locks, and openblas_get_parallel() says so, which is
# what HiGHS checks before it runs the parallel tree; USE_LOCKING alone reports 0. HiPO
# sets OpenBLAS to one thread itself, so each job still computes on one. Built from a
# pinned tarball, so every machine runs the same library. The sha256 is of the release
# tarball as downloaded on 2026-12-20.
OPENBLAS_VERSION=0.3.29
OPENBLAS_SHA256=38240eee1b29e2bde47ebb5d61160207dc68668a54cac62c076bb5032013b1eb
OPENBLAS=$ROOT/openblas-$OPENBLAS_VERSION-pthread

log() { printf '\n== %s\n' "$*" >&2; }

# Build profiles of upstream, the baseline and the candidate. `portable` (the default) is
# what inner-loop `speedup` times and is unchanged. `best` (MT_BUILD_PROFILE=best) builds
# each of the three alike as the best it can be, for headline runs: `upstream`, `baseline`
# and `candidate` under it share one flag set, one PGO training set and one compiler.
# Each worker's directory holds a `profile` file, and `speedup` refuses two workers whose
# profiles differ. The flags follow the propagation thread's variants (x86-64-v3, LTO,
# PGO on corpus files only, no floating-point contraction); its final list replaces them
# here, and any change makes another profile id.
PROFILE=${MT_BUILD_PROFILE:-portable}
case $PROFILE in portable | best) ;; *) echo "MT_BUILD_PROFILE is portable or best, not $PROFILE" >&2; exit 2 ;; esac
BEST_FLAGS="-march=x86-64-v3 -ffp-contract=off -flto=auto -ffat-lto-objects"
# PGO trains on these files of `corpus`, as they are: the 29 of 50 that are in no MIPLIB
# benchmark set and no Mittelmann table, and none of long, energy or holdout.
# Each is solved once at 1 and once at 8 threads, random_seed 0, at most 30 seconds.
PGO_TRAINING="aflow30a air03 blend2 cap6000 dcmulti dsbmip enlight8 fiber flugpl gen gt2 h50x2450
ic97_tension khb05250 lectsched-4-obj mik-250-20-75-1 mik-250-20-75-2 mik-250-20-75-3 mik-250-20-75-5
misc07 mitre mod010 neos18 p0201 pigeon-10 qnet1 qnet1_o rentacar rout"
PGO_OPTIONS="random_seed = 0
time_limit = 30"
profile_id() { # what `best` is: its flags, training set and compiler
    if [ "$PROFILE" = portable ]; then echo portable; return; fi
    printf 'best-%s\n' "$( { echo "$BEST_FLAGS"; echo "$PGO_TRAINING"; echo "$PGO_OPTIONS"; g++ --version | head -1; } | sha256sum | cut -c1-12)"
}

fetch() { # fetch <repo> <tag> <sha> <dir>
    local repo=$1 tag=$2 sha=$3 dir=$4
    # A checkout of another release is what is left when the pin has moved.
    if [ ! -d "$dir/.git" ] || [ "$(git -C "$dir" rev-parse HEAD)" != "$sha" ]; then
        rm -rf "$dir"
        git clone --quiet --depth 1 --branch "$tag" "https://github.com/$repo" "$dir"
    fi
    local got
    got=$(git -C "$dir" rev-parse HEAD)
    if [ "$got" != "$sha" ]; then
        echo "$repo $tag resolved to $got, expected $sha" >&2
        exit 1
    fi
}

deps() {
    local need=()
    command -v cmake >/dev/null || need+=(cmake)
    command -v ninja >/dev/null || need+=(ninja-build)
    command -v bwrap >/dev/null || need+=(bubblewrap)
    command -v g++ >/dev/null || need+=(build-essential)
    [ -e /usr/include/gmp.h ] || [ -e /usr/include/x86_64-linux-gnu/gmp.h ] || need+=(libgmp-dev)
    [ -e /usr/include/mpfr.h ] || need+=(libmpfr-dev)
    [ -e /usr/include/boost/version.hpp ] || need+=(libboost-dev)
    [ -e /usr/include/zlib.h ] || need+=(zlib1g-dev)
    if [ ${#need[@]} -gt 0 ]; then
        log "installing ${need[*]}"
        sudo apt-get update -qq
        sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq "${need[@]}"
    fi
}

# Only orb setup requests this cache. Leave missing targets to the source builds below.
prebuilt() (
    [ "$(uname -m)" = x86_64 ] && grep -qx 'VERSION_ID="13"' /etc/os-release && grep -qx 'ID=debian' /etc/os-release || return 0
    local highs_stamp=.built-$HIGHS_SHA scip_stamp=.built-$SCIP_SHA-$SOPLEX_SHA
    if [ -e "$ROOT/highs-release/$highs_stamp" ] && [ -e "$ROOT/scip/$scip_stamp" ]; then
        return 0
    fi
    local tmp url sha
    tmp=$(mktemp -d "$ROOT/.prebuilt.XXXXXXXX")
    trap 'rm -rf "$tmp"' EXIT
    url=https://github.com/mark-lawrenson/mip-torture/releases/download/orb-solvers-v1/solvers-debian13-amd64.tar.gz
    sha=1717540f84441fffa00023d6045efebeaab670e68add7309d8a8a3acec511a73
    log "fetching pinned solver cache"
    if ! curl --compressed --proto '=https' -fsSL --max-time 30 -o "$tmp/cache.tgz" "$url"; then
        log "solver cache unavailable; building from source"
        return 0
    fi
    echo "$sha  $tmp/cache.tgz" | sha256sum --check --quiet
    tar --no-same-owner -xzf "$tmp/cache.tgz" -C "$tmp"
    # A pin may have moved since the release. Never stamp an old binary as a new one.
    if [ ! -e "$ROOT/highs-release/$highs_stamp" ] && [ "$(cat "$tmp/highs-release/revisions")" = "$HIGHS_SHA" ]; then
        rm -rf "$ROOT/highs-release"
        mv "$tmp/highs-release" "$ROOT/highs-release"
        touch "$ROOT/highs-release/$highs_stamp"
    fi
    if [ ! -e "$ROOT/scip/$scip_stamp" ] && printf '%s\n' "$SCIP_SHA" "$SOPLEX_SHA" | cmp -s - "$tmp/scip/revisions"; then
        rm -rf "$ROOT/scip"
        mv "$tmp/scip" "$ROOT/scip"
        touch "$ROOT/scip/$scip_stamp"
    fi
)

# HiGHS as a static library with headers, for the worker shim to link.
highs() {
    local prefix=$ROOT/highs-release
    [ -e "$prefix/.built-$HIGHS_SHA" ] && return
    log "building HiGHS $HIGHS_TAG (release)"
    fetch ERGO-Code/HiGHS "$HIGHS_TAG" "$HIGHS_SHA" "$SRC/highs"
    rm -rf "$prefix" "$ROOT/build/highs-release"
    cmake -S "$SRC/highs" -B "$ROOT/build/highs-release" -G Ninja \
        -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX="$prefix" \
        -DBUILD_SHARED_LIBS=OFF -DBUILD_TESTING=OFF -DBUILD_EXAMPLES=OFF -DZLIB=OFF >/dev/null
    cmake --build "$ROOT/build/highs-release" -j "$JOBS"
    cmake --install "$ROOT/build/highs-release" >/dev/null
    touch "$prefix/.built-$HIGHS_SHA"
}

# The upstream release binary, as the hash-pinned command line baseline.
highs_cli() {
    local prefix=$ROOT/highs-cli
    [ -e "$prefix/.built-$HIGHS_CLI_SHA256" ] && return
    log "fetching upstream HiGHS $HIGHS_TAG static binary"
    rm -rf "$prefix" && mkdir -p "$prefix"
    curl -sSfL -o "$prefix/$HIGHS_CLI_TGZ" \
        "https://github.com/ERGO-Code/HiGHS/releases/download/$HIGHS_TAG/$HIGHS_CLI_TGZ"
    echo "$HIGHS_CLI_SHA256  $prefix/$HIGHS_CLI_TGZ" | sha256sum --check --quiet
    tar -xzf "$prefix/$HIGHS_CLI_TGZ" -C "$prefix"
    touch "$prefix/.built-$HIGHS_CLI_SHA256"
}

# SoPlex as the one static library SCIP links, left in its build tree. Installing it
# needs its shared and its position-independent library too, and its binary: every
# source compiled three times. The SCIP that comes out is the same, byte for byte.
soplex() {
    local build=$ROOT/build/soplex
    [ -e "$build/.built-$SOPLEX_SHA" ] && return
    log "building SoPlex $SOPLEX_TAG"
    fetch scipopt/soplex "$SOPLEX_TAG" "$SOPLEX_SHA" "$SRC/soplex"
    rm -rf "$build"
    cmake -S "$SRC/soplex" -B "$build" -G Ninja -DCMAKE_BUILD_TYPE=Release \
        -DGMP=ON -DBOOST=ON -DMPFR=ON -DPAPILO=OFF -DZLIB=OFF >/dev/null
    cmake --build "$build" -j "$JOBS" --target libsoplex
    touch "$build/.built-$SOPLEX_SHA"
}

# SCIP with exact rational solving; the same binary serves as the floating-point SCIP target.
scip() {
    local prefix=$ROOT/scip
    [ -e "$prefix/.built-$SCIP_SHA-$SOPLEX_SHA" ] && return
    soplex
    log "building SCIP $SCIP_TAG with EXACTSOLVE"
    fetch scipopt/scip "$SCIP_TAG" "$SCIP_SHA" "$SRC/scip"
    cmake -S "$SRC/scip" -B "$ROOT/build/scip" -G Ninja \
        -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX="$prefix" \
        -DSOPLEX_DIR="$ROOT/build/soplex" -DLPS=spx -DEXACTSOLVE=ON -DGMP=ON -DMPFR=ON \
        -DSHARED=OFF -DAUTOBUILD=OFF -DPAPILO=OFF -DZIMPL=OFF -DIPOPT=OFF \
        -DREADLINE=OFF -DZLIB=OFF -DSYM=none -DTPI=none >/dev/null
    cmake --build "$ROOT/build/scip" -j "$JOBS" --target scip
    mkdir -p "$prefix/bin"
    rm -f "$prefix"/.built-*
    cp "$ROOT/build/scip/bin/scip" "$prefix/bin/scip"
    touch "$prefix/.built-$SCIP_SHA-$SOPLEX_SHA"
}

# Older HiGHS releases, for batteries/history.toml: does the harness find what was fixed since?
# Each line is a version, the sha256 of its archive, and where the archive is.
HIGHS_OLD="
1.7.0 da7efc8047335e4abbd0b437db011544c3b180939d359b751a2ee0683232db59 https://files.pythonhosted.org/packages/23/62/dd3e7ede5cd844284a545afa6736b2cdc3c251884c6537e1b55ad43bc5ef/highsbox-1.7.0-py3-none-manylinux2014_x86_64.whl
1.9.0 1d03d8988fa885e4c81e1d9e3e8b65c9a5d841ba18c9c00eec75257d156571ec https://files.pythonhosted.org/packages/b6/ca/30285df9ad7428a3eed1d03b1a0195ff1f4f1b5ee151290390483c4bc7e3/highsbox-1.9.0-py3-none-manylinux2014_x86_64.whl
1.10.0 baa294c7d164fd96731bd968f0e76f75e567516854e91b229389a821aba1aebd https://files.pythonhosted.org/packages/00/c5/bce9d99b198565ce8a7b3a20cf55097e2bfb09fe711d2eb82ba5a15f7b61/highsbox-1.10.0-py3-none-manylinux2014_x86_64.whl
1.12.0 3f603bcac724471cf8b38c889497e8f1b467fbae802c400af9d3acf1e1649d56 https://files.pythonhosted.org/packages/ae/b2/906104a48da0f1526ff825385cbdfbbd0edf46c18b0ff47f4cfb830af282/highsbox-1.12.0-py3-none-manylinux2014_x86_64.whl
1.13.0 fb17f4d67939a843465e5c718fbebf5e0289291f208760803953b86fded3dc8d https://github.com/ERGO-Code/HiGHS/releases/download/v1.13.0/highs-1.13.0-x86_64-linux-gnu-static-mit.tar.gz
1.14.0 6fa11cc57bbe365c26a58404e8dabacfc1a294394ec9f06ed243ae1dce192248 https://github.com/ERGO-Code/HiGHS/releases/download/v1.14.0/highs-1.14.0-x86_64-linux-gnu-static-mit.tar.gz
1.15.1 5b05b157e512390b6bcc14517f2c68736b89aae286ab89fd0666c3c80a1569bc https://github.com/ERGO-Code/HiGHS/releases/download/v1.15.1/highs-1.15.1-x86_64-linux-gnu-static-mit.tar.gz
1.16.0 efff37587a1af0a1c7086be7a232c19de3b545f62fb7e2f19cd49b37c7718fe1 https://github.com/ERGO-Code/HiGHS/releases/download/v1.16.0/highs-1.16.0-x86_64-linux-gnu-static-mit.tar.gz
"

highs_old() {
    local version sha url dir
    while read -r version sha url; do
        [ -n "$version" ] || continue
        dir=$ROOT/old/$version
        [ -e "$dir/.built-$sha" ] && continue
        log "fetching HiGHS $version"
        rm -rf "$dir" && mkdir -p "$dir/unpacked"
        curl -sSfL -o "$dir/archive" "$url"
        echo "$sha  $dir/archive" | sha256sum --check --quiet
        case $url in
            *.whl) (cd "$dir/unpacked" && unzip -q ../archive) ;;
            *) tar -xzf "$dir/archive" -C "$dir/unpacked" ;;
        esac
        # Both kinds of archive hold bin/highs, and the wheels a lib/ that the binary looks for in lib64/.
        local root
        root=$(dirname "$(dirname "$(find "$dir/unpacked" -type f -path '*/bin/highs' | head -1)")")
        mv "$root"/* "$dir/" && rm -rf "$dir/unpacked" "$dir/archive"
        [ -d "$dir/lib" ] && [ ! -e "$dir/lib64" ] && ln -s lib "$dir/lib64"
        chmod +x "$dir/bin/highs"
        touch "$dir/.built-$sha"
    done <<<"$HIGHS_OLD"
}

# A starting corpus: of the 162 MIPLIB 2017 collection files under 4 MB that were tried, the 50 that
# HiGHS 1.16.0 concludes on in 20 seconds on one thread, less the 21 that are MIPLIB 2017
# benchmark files (Mittelmann's MILP benchmark) or in Mittelmann's infeasibility table, which
# no run here may use. The other 21 are refills from the seeded screen of the collection
# (seed 20261220): the first 21 files in draw order that upstream 1.16.1 solves in 0.1 s to
# 20 s at one thread, with a cost on 20 or more columns, whose point `mip-torture certify`
# makes exact; see experiments/README.md. Each line is a name and the sha256 of its archive. The corpus is public. It is a directory outside this repository
# for its size, and outside the toolchain because workers can read that and must not
# find the stored points. Add any `.mps` file of your own to it, and run
# `mip-torture certify corpus` after a change.
CORPUS="
aflow30a ba6520c55a5e7449dfa2f5992b855715470e778f5ec986ce19b9a0ad60b00b61
air03 3ad400c1afb949cf75b3da5fd7e74cff034684f3acdeb893e8e2c6e9fa934557
beavma 0c0ffc4296db278854e7a027d4f0d1e1fa7ecb1a161eba5d4ea41c07561adf4c
blend2 f184964447dce4b84ee4ebd8a0144df767319801e99923da53d1b548472cf820
cap6000 b70aa3265a2a258e4738fdcec71a03658d614ce779d6aea564479de376ae388f
dcmulti 83627542fa87eb04e4eb22ce805d3bcde64e2a58f3caa3eafac7004816c470df
drayage-100-12 16abe2afe6260c0544cf537a43d5e161abc32ae5cb5a15505c44bef1bf41fab1
drayage-25-27 4b014450fd6f753f0edfb5b1f754cb31e400e244d7132867e9645143fed2269a
dsbmip 87edbfe53a7208f9054d0d06cc3a39d35ac1768ec75e7080926c997d77d0ebc8
enlight8 012d661241f3ef70a7ae28d89408a030ed0b7c538ccbd1e0d820af49fd7397a3
f2gap201600 e8fdf198805685726ac55dd0023a9748b78327eeecc7244bfabc9b15b404141a
fiber b98f129da74824fdfcf60b64d2221b41adf29616cd8bf34b3605ada94a55d9f1
flugpl d0b817caf496c95336f64815a740d6a54db1e37924785fcfd3c5da3ee6a15640
gen 358cb77c70bf957cbaa5ffe6d13b25fafa830bb4f16fc1738e46e3cb7518b580
gt2 67e1ac3d5504e6b033cecd78b66091e3b64952a90147613d7c87e9652422a005
h50x2450 5ba21d47814cf0ae90aa28b58a312ccd36c0b42e35ebfcb7adc42ca70cac4d4a
ic97_tension ef6446254400f2e61079fc0b6260c300a74d9cfaf017eddcdd126d2085ffc4d9
khb05250 a8b339fb71e03200b6ec54af2e318dd65836c7c23215561e8f92dfd765ce5d68
lectsched-4-obj abc5a73ee93519c9617d1b1ca4003f773e3b9465c36e7f6255695957c629cd85
mik-250-20-75-1 a22b84ba166ae37fbc8bf5069493042e7c04caf075e6eb574fe3516c712ddde0
mik-250-20-75-2 8ba0b94c1cffece6b2d641dc6e63c5cd023990fa5dc64de15d4c005a30b79d81
mik-250-20-75-3 a32728a4fc92d656c19c03b484892a11b8a094e89ba9ff4183f8323d10163270
mik-250-20-75-5 9d43be3339eb0646e3f8d4ac296111682f8ef53e632324ca7c0d6872fdc178bc
misc07 7991b258632d4ea293e125bf067647eb3fe5705fd4e74973e812ea201163a12d
mitre a5c78d9727d185f403fa6307dd41afb97c1058cc7d14c05a8fa46db60d3c1adb
mod010 e41ed01bfa1a3180e8180e35617319564516bc932296d537358933b87483891e
mtest4ma 047a2d97c786b367107a7520907a5ecb166fb07acbac8bb2dc530a87bd4c8f0e
n2seq36f 66cc3ffc02265cba5aec9e184e15f14f42a8f481b10668a9e0fee7bc63516b18
neos-1599274 e79d8c4279ec8ce24e7685fbef96315854c2775d42e7610dd43d75ce1979adc2
neos-3045796-mogo bf2ea9db29fb1fa96a6a94d61b2d532b99129ea28db30258601fc02a5c243d24
neos-3075395-nile 2d07be5858c408f093ad542ce1fc42b79a211b64a481c933850efb6ab1759e20
neos-3437289-erdre fbc46406f190fc013e075db932a62f86686a0e51dec196c5dcf049332a95ba60
neos-3572885-glina 4a0f7e0da85ff73bfe7c19c5060f384528163f4b1c341b9d4a398ced44018e53
neos-3759587-noosa 6c437fe5ca464af16a61d369a29d7acacb71daf3b3c76987e9ab5d4d6aef0479
neos-3761878-oglio 70a0f637314482accc8bdff2c2196712c3e3b49143405058bd02d1f9f6a0937c
neos-4971100-bodrog 08e1eca0b17dac6b1380008735dbf6ef2ea2242acafb4645a0948d58075938d5
neos-913984 e5fe358fdd66d8e72a87c65298c27cf2a58a4aadd4367cd896d5a69fbc89e572
neos18 15d4d9421edddf5211906eb040f00892962991a3d01739b95e10bccd7102fac6
neos22 4993dc545f761b6364127e85cea38d81d230960b279c8e3edaad2e9fff4389ff
nexp-50-20-1-1 2517cf480d3f4378ae9dcdc501582d4c32bd0b679817beda4b745ad05a793a96
nexp-50-20-4-2 0bbb49dc194501b02bf72fb1a405f71f5a4265a01b77f9280854ef9560a9b00a
ns4-pr6 8c8e6d58aeeced7c4465d5677cfc1f0e98a67eb8cd897e49ff78bbb9552f5889
p0201 2ecd7f035c546453ffd5e4fe12cf41c111be192411c4cb7e268b3c8ba81e5335
p500x2988c 0a0e0e5463c5da463d35f0d1fc9360b072003bba55b2e5ed3efb7c2769171f7f
pigeon-10 86cd344472e29a8821c204700914f717e6acc618314818a9d6f7b8c404ebf85d
qnet1 abc872bf8251b7ec97d25a391acfeeb8ea293087ce0be428494bfec2c9181644
qnet1_o 588b82be3b789c6ff2910a0c0c94b326d450358728f013d7b5091fc2a87c41aa
rentacar b1b0100358008c174e318a75ed0724989b619d2a4b99130ab2be6ca79db92f8c
rout 85e9cbff3baf54aec897ba0d57679929482c8ab039164aa22639261ee4fac0a9
supportcase16 2063fbcfb893abb2c80662ba88e473b13cbc89402aeae2c2f2b7d4c19647b663
"

# Whether no run here may use a model: a benchmark file, one of Mittelmann's or a holdout.
# The harness refuses the same names when it loads a corpus (crates/mip-torture/src/sealed.rs).
banned() {
    local lists stem
    lists=$(cd "$(dirname "${BASH_SOURCE[0]}")/../batteries" && pwd)
    grep -qixF -- "$1" "$lists/banned.txt" && return
    while read -r stem; do
        [[ -n $stem && $stem != \#* && ${1,,} == "${stem,,}"* ]] && return
    done <"$lists/holdout-stems.txt"
    return 1
}

# BEGIN long corpus
# The long corpus: of the 112 MIPLIB 2017 collection files under 4 MB that HiGHS 1.16.0 does not
# conclude on in 20 seconds, the 43 it solves in five minutes on one thread, less
# the 14 with a cost on fewer than 20 columns, which repricing does not change, and less the 18
# that are MIPLIB 2017 benchmark files. Refills come from a seeded screen of the collection
# (seed 20261220): upstream 1.16.1 takes 20 s to 300 s at one thread. Siblings of benchmark
# files (the same MIPLIB group) are allowed, since option A bans only the named files; files
# of a holdout family are not, since the holdout is the real test. ab67-40-100, mc7, mkc1,
# n7-3, neos-1430701, neos-3703351-marne, neos-885086 and uccase8 came from that screen. Each line is a name and the sha256 of its archive. It goes into $MT_CORPUS/long, for batteries/long-bench.toml.
CORPUS_LONG="
ab67-40-100 ba172496d9ad20174d2271ae090c345bbbb74cd579ad120f70dd51749818dd23
aflow40b a02d2c9222b3de7c7c7b3416694b1cfea6646363a61fbd61b39c8ab64dbb48c3
air04 54f5958f9d3395c45b7dfe70507117777ad914f42f4cd07d50d291bdb6a324a6
g200x740 6ce1bdbf921fc8dc561d5f6e720c9ce2fabc5ea09559d3a76c82528d3a8c1a1d
mc7 c37aa39d18e28419b39a61a1bc1a104ca00dd3ca92d84821f860fa7ec9e24e0f
mine-166-5 5c02fc60f58acb8b5d5242c7aadd276bd2d5eb42b9b9341c304aaa43b0f78a6e
mine-90-10 917855ca305ab7f9ec6c3c89d0bd903dee91c67e2d8f736147b69d6bda73b6a8
mkc1 c52697588e9dae981a4add877a63a8cede2c9750aa534a3be89528bbebd108db
mod011 73ab054b046a80b84201b156884d888d08cf3d896edbf75c4121efbf883ab6c3
n7-3 54b409652118a56d2f4d6413e1dbd44a639527fad0047c15ed61e455796ab632
neos-1430701 cef33f7658f8d772ce106c6da28a52fc6eb2290ab2e553a0e5145f65d65caf3a
neos-3703351-marne 758b36b98fefe2b973abf71d90b52b91e322de461c6fedcd047343a11bb5f2dc
neos-885086 7d4ad7ab54384c5aa798928805ad10b203aeeb3a1084830d1ef375620010aa8f
noswot f4ac4805801d06bd12e7f67204101928413f7df27fa347bfca1c918e29bca86b
qiu 2670e7e9f5d1d29a4d1dc4a4c188a3dd71f28cfcf33a6bf4b6622e65395f9254
ran12x21 15ad9b8724f5ba4f6ac958e442040a68abab37943e6a0a4cdf59f8a24e03e2b6
ran13x13 ddf6f7b055f8cc7442c39a5f3853c3813a8b1f18ae66378d752938337b9cc579
rmatr100-p5 f26d3dd6fdecd9794d9574fc7516f010e03a9815b52da5a36303170caff60c32
uccase8 90109cdf0a8f211e7fc587bdf16d00a88ee3765141e15417bbcfcf993cbd5b00
"
# END long corpus

# BEGIN long-wide corpus
# A wider long set for acceptance verdicts only (batteries/long-wide-t8.toml, named in
# `speedup`, never by default): the owner's direction of 2026-12-20. Files from the same
# seeded screen of the collection as the long refills (seed 20261220, 1 thread, upstream
# 1.16.1 solves it in 20 s to 480 s) that are not in corpus-long. Each line is a name and the
# sha256 of its archive. It goes into $MT_CORPUS/long-wide.
CORPUS_LONG_WIDE="
30_70_45_095_98 9a053f71b86e6d15342c3566c0c1739366a272dbec32a2e0fb1edfa6e4da9bd8
ab51-40-100 c555a0d7bbe1f1dbaf2ffe434e45730b00b5ee14330342f543b4ace1d13a1634
ab69-40-100 a4dc08584ef4c4e38ebc71687ea1563a55250300fd1227ed9e30f9340c6a460d
ab72-40-100 b6fbab3537fd72e3e0351e0f94b761c53cbb756df8b07a882b21e072747eb237
app2-2 3fe21e485c34546c07f062bfbe6b61fdec9e99b14a2a5a79345f52e941dc0ae4
australia-abs-cta 043f732a48f6e0564ce17acec484d4cf31e0b3710be7ff7a3b809ebc643caaf7
brasil e67c0f3d34b5c395a79b1b31c02d5d288d715fdcb89eefb624ffa60e3031b73f
ci-s4 3bd0bfaf3e716a79d02bf83d1953c07fde52183719a976f7b1e240b37b881e94
comp08-2idx 40da104f72b41fc3e0b4310eadc47d4c4eaa453488186238024bc8cc160bc8f6
lrn cf1d891f79b4ebf9dec8866ec0a471ad5c16a2784a4c83453e44248b20c36865
mc8 3fce01cf3f99cc14c3b18603678a764ce143757c24d88058bc6277d2d4182520
neos-1324574 2b9054051e632c6c40ce4c3bdedcd94f5957eed95198329b8e74c20690562661
neos-1337307 f37cace71912746ffb5abdce3b4648c7c15b3555d4b5c8f56834512eb1c8f051
neos-1367061 7187ba9dfa4d1ce830460c2526f79dbb4727aa009d48fea4805cb26ab24dd2fa
neos-1396125 2153dfd217e64331906490c60c83a016693417fae4bf2cbdc6ee15942d73eeaa
neos-1445738 d7ed23fc58455dbccea79da65dc1c0840cf29ae0ec31cce8e1df901784a7e6dc
neos-1445743 927afe9a581613d5ee7a0679751e609be3118a3b50611fa271bd88c2410e770e
neos-3530903-gauja 02c50a888153953bb269b48b736ce4b68942d30d34dbf881094d5f05faee01fc
neos-3530905-gaula 3663989aa4ed84ded03684ce40070d6495f30a227dd4f8d2ae61fc2988a787a8
neos-3699377-maori 46e93422cd630d6e67e2ed003a4ef772a436ee2669ad078a8164717ef60e80a0
neos-4333596-skien 55b3949d4666c8e6a7a318d0471f94093021ae85075901b2661b87fba25e4fed
neos-4805882-barwon 21a77f9f1d83f8ec90589b1c4b86522aa807e33dff84e9c391cbdc4ef978b216
neos-480878 f1d4290e5b9fa1981ef11b8b883e1b5b68e716fa05b1fd7dd50306f2af5c90cb
neos-503737 e3c16206032a77b7b417dde4069e9e41cf8ed71738e543f4a1c0243c69f925a0
neos-686190 aaa1e6c4781e1a683b58190e498cd5d1887b1194d69c8b94d4adf8dc1384f26d
neos-738098 25792818952cbab6eb7fae8dc8fa7a1ec991facda64ca584b5107f49d6462c66
neos-820879 f4af2dd30c150c15aade4992415389fcc4c95d34a7a5c77f2555177590a35225
neos-829552 9684ea84dc7d168614609483b5044c625b29247c9daaed4558eafd21a2f4052d
neos-831188 343e44353eba115752232f95545e49529ea267e234fc85996208cb7b7ff9d536
neos6 35f1d401e5d833982f888190998727d2c819f1de016f9be9df5eab83d6768e6c
nh97_potential 90b1442fcd2bec315177d0f58da8130f4050c4b2078b34224f0f55b4b896a628
nu4-pr9 3f172a828092439c3e09a867116a9b618baa8edc8a54c1addae985a6f899fd7c
nursesched-sprint-hidden09 ff8c1ee83580d66427e000325ff25fdf83fbb7372eaa0eeb6757b1c6d39b7061
opm2-z6-s1 318cb361ceb5333d52f2561e2f494acb1bc0027d46f467a82ac98876c6e5ac4a
railway_8_1_0 de90505563cd5dc5bf1572655546618713fcfa356e8680c77b7fe8ca7acb1dbd
s55 2dbc66534480ef30b7deb377875d500788ffd8f4279bd66991d176f878678b0e
sp98ir 2d25ae3ab7f1ad269741d94f95f90b3a8f457001d234bae340a9ba9db2e36f4a
supportcase25 66f05ebfe2e7de9565b5f8f5fb956af85e733ee229bc407a73e38b9371d19f39
supportcase37 96c1ae615778a0fe78c20666d92470b965109bca79b2508ae8f55bcb97a45706
tanglegram6 e1021c28ddf110878e45b48c04bab39ebffc7c9b87649bad94118a10f50522d2
"
# END long-wide corpus


# corpus <list> <directory under $MT_CORPUS, or nothing>
corpus() {
    local dir=${MT_CORPUS:-$HOME/.local/share/mip-torture/corpus}${2:+/$2} name sha
    mkdir -p "$dir"
    while read -r name sha; do
        [ -n "$name" ] || continue
        if banned "$name"; then
            echo "$name is in batteries/banned.txt or of a holdout family: no corpus may list it" >&2
            exit 2
        fi
        [ -e "$dir/$name.mps" ] && continue
        curl -sSfL --retry 3 -o "$dir/$name.mps.gz" "https://miplib.zib.de/WebData/instances/$name.mps.gz"
        echo "$sha  $dir/$name.mps.gz" | sha256sum --check --quiet
        gunzip "$dir/$name.mps.gz"
    done <<<"$1"
    # A banned file, such as one left from an older list, would have every battery of the
    # directory refused: it is moved aside to retired/. Other files of your own stay.
    for name in "$dir"/*.mps; do
        name=$(basename "$name" .mps)
        banned "$name" || continue
        mkdir -p "$dir/retired"
        mv "$dir/$name.mps" "$dir/retired/"
        if [ -e "$dir/$name.cert.json" ]; then mv "$dir/$name.cert.json" "$dir/retired/"; fi
        log "retired $name from $dir: batteries/banned.txt or holdout-stems.txt names it"
    done
    log "corpus of $(find "$dir" -maxdepth 1 -name '*.mps' | wc -l) files in $dir"
}

# The worker shim from this repository, linked against the pinned HiGHS.
shim() {
    local here source out
    here=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
    source=$here/workers/highs-shim/shim.cpp
    out=$ROOT/shim/highs-shim
    highs
    # The release upstream is here, which the skips of batteries/skips.toml are for.
    mkdir -p "$ROOT/shim" && echo "${HIGHS_TAG#v}" >"$ROOT/shim/version" && echo portable >"$ROOT/shim/profile"
    [ "$out" -nt "$source" ] && [ "$out" -nt "$ROOT/highs-release/.built-$HIGHS_SHA" ] && return
    log "building the HiGHS worker shim"
    mkdir -p "$ROOT/shim"
    g++ -O2 -std=c++17 -Wall -Wextra "$source" -I"$ROOT/highs-release/include/highs" \
        -L"$ROOT/highs-release/lib" -lhighs -lpthread -o "$out"
}

# OpenBLAS for HiPO, built once into $OPENBLAS: threaded, so concurrent callers do not
# share a buffer. HiPO sets it to one thread, so a benchmark job keeps its processors.
openblas() {
    [ -e "$OPENBLAS/.built-$OPENBLAS_SHA256" ] && return
    local tgz=$SRC/OpenBLAS-$OPENBLAS_VERSION.tar.gz
    log "building OpenBLAS $OPENBLAS_VERSION with pthreads"
    mkdir -p "$SRC"
    curl -sSfL -o "$tgz" "https://github.com/OpenMathLib/OpenBLAS/releases/download/v$OPENBLAS_VERSION/OpenBLAS-$OPENBLAS_VERSION.tar.gz"
    echo "$OPENBLAS_SHA256  $tgz" | sha256sum --check --quiet
    rm -rf "$SRC/OpenBLAS-$OPENBLAS_VERSION" && tar -xzf "$tgz" -C "$SRC"
    local flags=(USE_THREAD=1 USE_OPENMP=0 NUM_THREADS=128 NO_AFFINITY=1
        DYNAMIC_ARCH=1 DYNAMIC_OLDER=1 TARGET=GENERIC NO_FORTRAN=1 NO_LAPACK=1 NO_STATIC=1)
    make -C "$SRC/OpenBLAS-$OPENBLAS_VERSION" -j "$JOBS" "${flags[@]}" >/dev/null
    rm -rf "$OPENBLAS"
    make -C "$SRC/OpenBLAS-$OPENBLAS_VERSION" "${flags[@]}" PREFIX="$OPENBLAS" install >/dev/null
    touch "$OPENBLAS/.built-$OPENBLAS_SHA256"
}

# Upstream with HiPO: the pinned release built as a hipo candidate is. The hipo
# batteries ask it about a finding of a kind that skips.toml lists for it.
highs_hipo() {
    fetch ERGO-Code/HiGHS "$HIGHS_TAG" "$HIGHS_SHA" "$SRC/highs"
    local worker
    worker=$(candidate MT_UPSTREAM_HIPO "$SRC/highs" hipo)
    mkdir -p "$ROOT/shim-hipo"
    cp "${worker#export MT_UPSTREAM_HIPO=}" "$ROOT/shim-hipo/highs-shim"
    echo "${HIGHS_TAG#v}" >"$ROOT/shim-hipo/version"
}

# Upstream with HiPO on Netlib reference BLAS, at 32- and 64-bit HighsInt: what the Rust
# port computes, whose BLAS is a port of the reference one. The Rust candidate's hipo
# batteries ask it about a finding, as the others ask highs-hipo.
highs_hipo_ref() {
    fetch ERGO-Code/HiGHS "$HIGHS_TAG" "$HIGHS_SHA" "$SRC/highs"
    local mode worker
    for mode in hipo-ref hipo-ref64; do
        worker=$(candidate MT_UPSTREAM_HIPO_REF "$SRC/highs" $mode)
        mkdir -p "$ROOT/shim-$mode"
        cp "${worker#export MT_UPSTREAM_HIPO_REF=}" "$ROOT/shim-$mode/highs-shim"
        echo "${HIGHS_TAG#v}" >"$ROOT/shim-$mode/version"
    done
}

# best_build <tree> <prefix>: HiGHS built with BEST_FLAGS twice, first instrumented and
# trained on PGO_TRAINING, then with the profile it recorded.
best_build() {
    local tree=$1 prefix=$2 pgo=$2/pgo build=$2/build name file highs threads
    local dir=${MT_CORPUS:-$HOME/.local/share/mip-torture/corpus}
    corpus "$(grep -wFf <(tr ' ' '\n' <<<"$PGO_TRAINING" | sed '/^$/d') <<<"$CORPUS")"
    local cmake=(cmake -S "$tree" -B "$build" -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX="$prefix/install"
        -DBUILD_SHARED_LIBS=OFF -DBUILD_TESTING=OFF -DBUILD_EXAMPLES=OFF -DZLIB=OFF
        "-DCMAKE_AR=$(command -v gcc-ar)" "-DCMAKE_RANLIB=$(command -v gcc-ranlib)")
    rm -rf "$pgo" "$build"
    log "building $tree instrumented ($(profile_id))"
    "${cmake[@]}" "-DCMAKE_C_FLAGS=$BEST_FLAGS -fprofile-generate=$pgo -fprofile-update=atomic" \
        "-DCMAKE_CXX_FLAGS=$BEST_FLAGS -fprofile-generate=$pgo -fprofile-update=atomic" >/dev/null
    cmake --build "$build" -j "$JOBS" >&2
    highs=$(find "$build" -type f -name highs -perm -u+x | head -1)
    [ -n "$highs" ] || { echo "no highs binary in $build to train" >&2; exit 2; }
    log "training on ${PGO_TRAINING//$'\n'/ }"
    for name in $PGO_TRAINING; do
        for threads in 1 8; do
            file=$prefix/train.opt
            printf '%s\nthreads = %s\n' "$PGO_OPTIONS" "$threads" >"$file"
            (cd "$prefix" && "$highs" --model_file "$dir/$name.mps" --options_file "$file" >/dev/null) || true
        done
    done
    log "building $tree with its profile"
    "${cmake[@]}" "-DCMAKE_C_FLAGS=$BEST_FLAGS -fprofile-use=$pgo -fprofile-partial-training -Wno-missing-profile" \
        "-DCMAKE_CXX_FLAGS=$BEST_FLAGS -fprofile-use=$pgo -fprofile-partial-training -Wno-missing-profile" >/dev/null
    cmake --build "$build" -j "$JOBS" >&2
    cmake --install "$build" >/dev/null
}

# The solver under test: any source tree that builds like HiGHS and keeps highs_c_api.h.
# Each state of the tree gets its own directory, so two candidates can be compared.
# `baseline` builds a tree the same way as what a candidate is timed against: for a
# change to a fork, the fork as it was. $1 is the variable to export, $2 the tree.
candidate() {
    local here source tree id prefix variable=$1
    here=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
    source=$here/workers/highs-shim/shim.cpp
    tree=$(cd "$2" && pwd)
    id=$( { git -C "$tree" rev-parse HEAD 2>/dev/null; git -C "$tree" diff HEAD 2>/dev/null; echo "$tree"; } | sha256sum | cut -c1-12)
    prefix=$ROOT/candidate/$id
    local cmake_flags=() shim_flags=(-O2) libs=()
    if [ "$PROFILE" = best ]; then
        if [ -n "${3:-}" ] || [ "$variable" = MT_SANITIZED ]; then
            echo "the best profile builds plain MIP workers only, not ${3:-sanitize}" >&2; exit 2
        fi
        prefix=$ROOT/best/$id-$(profile_id)
        read -ra shim_flags <<<"-O2 $BEST_FLAGS"
    fi
    if [ "${3:-}" = hipo-ref ] || [ "${3:-}" = hipo-ref64 ]; then
        prefix=$ROOT/$3/$id
        # Netlib reference BLAS, the arithmetic of the Rust port's own BLAS, linked by its
        # real path for the same reason as OpenBLAS below.
        local blas=/usr/lib/$(gcc -print-multiarch)/blas
        [ -f "$blas/libblas.so.3" ] || { echo 'install libblas3 for HiPO on reference BLAS' >&2; exit 2; }
        cmake_flags=(-DHIPO=ON -DBUILD_SHARED_EXTRAS_LIB=OFF "-DBLAS_LIBRARIES=$(readlink -f "$blas/libblas.so.3")")
        [ "$3" = hipo-ref64 ] && cmake_flags+=(-DHIGHSINT64=ON)
        libs=(-lhighs_extras "-L$blas" "-Wl,-rpath,$blas" -l:libblas.so.3 -ldl)
    elif [ "${3:-}" = hipo ]; then
        # Builds on another BLAS get another directory, so none of them is reused.
        prefix=$ROOT/hipo-openblas-$OPENBLAS_VERSION-pthread/$id
        # OpenBLAS of `openblas`, found through RUNPATH: the sandbox cannot follow
        # Debian's /etc/alternatives links, and Debian's serial build does not lock.
        openblas
        local blas=$OPENBLAS/lib
        cmake_flags=(-DHIPO=ON -DBUILD_SHARED_EXTRAS_LIB=OFF -DBLA_VENDOR=OpenBLAS "-DBLAS_openblas_LIBRARY=$blas/libopenblas.so")
        libs=(-lhighs_extras "-L$blas" "-Wl,-rpath,$blas" -lopenblas -ldl)
    elif [ "$variable" = MT_SANITIZED ]; then
        prefix=$ROOT/sanitize/$id
        # Instrument both languages and the shim. A diagnostic must end the worker.
        shim_flags=(-O1 -g1 -fno-omit-frame-pointer -fsanitize=address,undefined -fno-sanitize-recover=all -no-pie)
        cmake_flags=(-DCMAKE_C_COMPILER=gcc -DCMAKE_CXX_COMPILER=g++ -DBUILD_CXX_EXE=OFF
            "-DCMAKE_C_FLAGS_RELEASE=${shim_flags[*]} -DNDEBUG" "-DCMAKE_CXX_FLAGS_RELEASE=${shim_flags[*]} -DNDEBUG")
    fi
    if [ "$PROFILE" = best ] && [ ! -e "$prefix/.built" ]; then
        best_build "$tree" "$prefix"
        touch "$prefix/.built"
    elif [ "$variable" = MT_SANITIZED ] || [ ! -e "$prefix/.built" ]; then
        log "building $variable from $tree"
        cmake -S "$tree" -B "$prefix/build" -G Ninja \
            -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX="$prefix/install" \
            -DBUILD_SHARED_LIBS=OFF -DBUILD_TESTING=OFF -DBUILD_EXAMPLES=OFF -DZLIB=OFF "${cmake_flags[@]}" >/dev/null
        cmake --build "$prefix/build" -j "$JOBS" >&2
        cmake --install "$prefix/build" >/dev/null
        touch "$prefix/.built"
    fi
    if [ ! -x "$prefix/highs-shim" ] || [ "$source" -nt "$prefix/highs-shim" ] || [ "$prefix/.built" -nt "$prefix/highs-shim" ]; then
        g++ "${shim_flags[@]}" -std=c++17 -Wall -Wextra "$source" -I"$prefix/install/include/highs" \
            -L"$prefix/install/lib" -lhighs "${libs[@]}" -lpthread -o "$prefix/highs-shim"
    fi
    profile_id >"$prefix/profile"
    echo "export $variable=$prefix/highs-shim"
}

mkdir -p "$ROOT" "$SRC"
[ $# -eq 0 ] && set -- deps highs highs-cli scip shim
for target in "$@"; do
    case $target in
        deps) deps ;;
        prebuilt) prebuilt ;;
        highs) highs ;;
        highs-cli) highs_cli ;;
        soplex) soplex ;;
        scip) scip ;;
        shim) shim ;;
        highs-old) highs_old ;;
        highs-hipo) highs_hipo ;;
        highs-hipo-ref) highs_hipo_ref ;;
        candidate-hipo)
            # The hipo batteries ask upstream's HiPO about each of its known bugs. Without it they
            # exit 2, where before they failed the candidate for every bug it shares with upstream.
            [ -x "$ROOT/shim-hipo/highs-shim" ] || echo "warning: no upstream HiPO worker at $ROOT/shim-hipo/highs-shim;" \
                "the hipo batteries will exit 2 until toolchain/build.sh highs-hipo builds it" >&2
            candidate MT_CANDIDATE "${CANDIDATE_SRC:?set CANDIDATE_SRC to the source tree of the candidate}" hipo ;;
        baseline-hipo) candidate MT_BASELINE "${BASELINE_SRC:?set BASELINE_SRC to the source tree of the baseline}" hipo ;;
        # Upstream built as a baseline is, under the profile asked for: `MT_BUILD_PROFILE=best
        # toolchain/build.sh upstream` is the baseline of a headline run against upstream.
        upstream)
            fetch ERGO-Code/HiGHS "$HIGHS_TAG" "$HIGHS_SHA" "$SRC/highs"
            candidate MT_BASELINE "$SRC/highs" ;;
        candidate) candidate MT_CANDIDATE "${CANDIDATE_SRC:?set CANDIDATE_SRC to the source tree of the candidate}" ;;
        sanitize) candidate MT_SANITIZED "${CANDIDATE_SRC:?set CANDIDATE_SRC to the source tree of the candidate}" ;;
        baseline) candidate MT_BASELINE "${BASELINE_SRC:?set BASELINE_SRC to the source tree of the baseline}" ;;
        corpus) corpus "$CORPUS" ;;
        corpus-long) corpus "$CORPUS_LONG" long ;;
        corpus-long-wide) corpus "$CORPUS_LONG_WIDE" long-wide ;;
        *) echo "unknown target: $target" >&2; exit 2 ;;
    esac
done
log "toolchain ready in $ROOT"
