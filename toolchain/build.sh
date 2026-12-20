#!/usr/bin/env bash
# Builds the pinned solver toolchain mip-torture runs against.
#
#   toolchain/build.sh [target...]     targets: deps highs highs-cli scip shim (default: all these),
#                                               prebuilt, soplex, highs-old, candidate, sanitize, baseline,
#                                               corpus, corpus-long, corpus-long-extra, candidate-hipo, baseline-hipo,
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
# batteries/long-bench.toml. `corpus-long-extra` fetches the optional supplement into
# $MT_CORPUS/long-extra, for batteries/long-extra.toml.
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
# HiGHS 1.16.0 concludes on in 20 seconds on one thread. Each line is a name and the
# sha256 of its archive. The corpus is public. It is a directory outside this repository
# for its size, and outside the toolchain because workers can read that and must not
# find the stored points. Add any `.mps` file of your own to it, and run
# `mip-torture certify corpus` after a change.
CORPUS="
aflow30a ba6520c55a5e7449dfa2f5992b855715470e778f5ec986ce19b9a0ad60b00b61
air03 3ad400c1afb949cf75b3da5fd7e74cff034684f3acdeb893e8e2c6e9fa934557
app1-1 b99272cb3d91f16362ff03459422a1490018f7d10689900d5359a71f761e34bb
beasleyC3 37350bc46bdb84a6373e9044eb3d0d65202427fe2bcba64ed282f894699d75dd
blend2 f184964447dce4b84ee4ebd8a0144df767319801e99923da53d1b548472cf820
cap6000 b70aa3265a2a258e4738fdcec71a03658d614ce779d6aea564479de376ae388f
dcmulti 83627542fa87eb04e4eb22ce805d3bcde64e2a58f3caa3eafac7004816c470df
drayage-100-23 4a7040f86a34e90b9f97edf246fa0438d5b4233073ca4955a2399a69b398aeee
drayage-25-23 207c00284a4edbe92f1cc11705e47f03156830a804fbaf748e19f7c84103e131
dsbmip 87edbfe53a7208f9054d0d06cc3a39d35ac1768ec75e7080926c997d77d0ebc8
enlight4 aedbc5548d52217e0c585f942ed45e69884c19cefee6cdc2203cdc87ac45d49a
enlight8 012d661241f3ef70a7ae28d89408a030ed0b7c538ccbd1e0d820af49fd7397a3
enlight9 925841b99e712bd9bdb754f93fafc777c6c751d3640130ff8beef09db0f8bfb0
enlight_hard 942168c2126a2a91ae3ec1ededea59bc1af0cad55f94223edf4c03d20e831f66
exp-1-500-5-5 6e00da7741d808d331ff37bfcaf498bcc4c57ac24f32622f01047b6bbc7d870f
fiber b98f129da74824fdfcf60b64d2221b41adf29616cd8bf34b3605ada94a55d9f1
flugpl d0b817caf496c95336f64815a740d6a54db1e37924785fcfd3c5da3ee6a15640
gen 358cb77c70bf957cbaa5ffe6d13b25fafa830bb4f16fc1738e46e3cb7518b580
gt2 67e1ac3d5504e6b033cecd78b66091e3b64952a90147613d7c87e9652422a005
h50x2450 5ba21d47814cf0ae90aa28b58a312ccd36c0b42e35ebfcb7adc42ca70cac4d4a
ic97_tension ef6446254400f2e61079fc0b6260c300a74d9cfaf017eddcdd126d2085ffc4d9
irp c587a00599896816d3edf62c1bbed531c27000b635bcd0b9f913442a232792e7
khb05250 a8b339fb71e03200b6ec54af2e318dd65836c7c23215561e8f92dfd765ce5d68
lectsched-4-obj abc5a73ee93519c9617d1b1ca4003f773e3b9465c36e7f6255695957c629cd85
mik-250-20-75-1 a22b84ba166ae37fbc8bf5069493042e7c04caf075e6eb574fe3516c712ddde0
mik-250-20-75-2 8ba0b94c1cffece6b2d641dc6e63c5cd023990fa5dc64de15d4c005a30b79d81
mik-250-20-75-3 a32728a4fc92d656c19c03b484892a11b8a094e89ba9ff4183f8323d10163270
mik-250-20-75-4 1fa6126895fa59d1c613787ad19bb10e6080a39207224b018a43b95440dca4ef
mik-250-20-75-5 9d43be3339eb0646e3f8d4ac296111682f8ef53e632324ca7c0d6872fdc178bc
misc07 7991b258632d4ea293e125bf067647eb3fe5705fd4e74973e812ea201163a12d
mitre a5c78d9727d185f403fa6307dd41afb97c1058cc7d14c05a8fa46db60d3c1adb
mod010 e41ed01bfa1a3180e8180e35617319564516bc932296d537358933b87483891e
neos-2978193-inde 2d978dc8b43a0109207d97eb6fdd497101dcf709ab5a52b213f153f6a7f83e24
neos-3083819-nubu 7e37c23cc5967c52bf9bfb6aa752c74043fde21f31e48bdb67b4f30bb76c39b2
neos-3381206-awhea 58d33361a14a26ae1c497a9c8726fb33a699205a9dfad4f6c90e18ba7994db56
neos-827175 619ae54cacea544bf4e5916c63a8e1ceaad4f96f8dd9c3823abd7bd22daa8729
neos-911970 cf9ad35ade0015d140f33ce83a593d76672c09fd8cc30c0539213be7e4a65ebb
neos-950242 9bd6761fb5f4948a1dbfd22daad64108f76441493a4c731c2325c2d813b41368
neos17 1d50d129c3cbee9e409399314e5a77626811a46c301a2cf2fa2a2e64f65a8ba9
neos18 15d4d9421edddf5211906eb040f00892962991a3d01739b95e10bccd7102fac6
nu25-pr12 161c4c89b351d8671ae4e4d7af0fc222e1910e14564419053f22600460ef3236
p0201 2ecd7f035c546453ffd5e4fe12cf41c111be192411c4cb7e268b3c8ba81e5335
p200x1188c edf0cc0c502379119a65005b5c9a59ad242211598b1741e7fd9f9376b11bc30f
pigeon-10 86cd344472e29a8821c204700914f717e6acc618314818a9d6f7b8c404ebf85d
qnet1 abc872bf8251b7ec97d25a391acfeeb8ea293087ce0be428494bfec2c9181644
qnet1_o 588b82be3b789c6ff2910a0c0c94b326d450358728f013d7b5091fc2a87c41aa
rentacar b1b0100358008c174e318a75ed0724989b619d2a4b99130ab2be6ca79db92f8c
rout 85e9cbff3baf54aec897ba0d57679929482c8ab039164aa22639261ee4fac0a9
sp150x300d 47051527397e27d1a62d0462ded35042d5eb5f4c4a3b5e3257c82279b97f1e42
swath1 05b713125dfdea88f22c1d028a4a4ab081e1d03c31401b302b41025f8b0f844d
"

# BEGIN long corpus
# The long corpus: of the 112 MIPLIB 2017 collection files under 4 MB that HiGHS 1.16.0 does not
# conclude on in 20 seconds, the 43 it solves in five minutes on one thread, less
# the 14 with a cost on fewer than 20 columns, which repricing does not change. Each line is a
# name and the sha256 of its archive. It goes into $MT_CORPUS/long, for batteries/long-bench.toml.
CORPUS_LONG="
aflow40b a02d2c9222b3de7c7c7b3416694b1cfea6646363a61fbd61b39c8ab64dbb48c3
air04 54f5958f9d3395c45b7dfe70507117777ad914f42f4cd07d50d291bdb6a324a6
air05 8e03d2b90834dc1fe15c908247fdd8baf76e208aa310508caa0734e5245692cc
binkar10_1 94282c38edd6c83bb6c2d788d823fd82f218218e8e07c98d1d1ab42c1e91039e
cod105 f0007f47d356d70d1843e371ac75c7dbfdef4a2947785d47059e61821097e15a
eil33-2 2d349f8ba12aaf170c9f8bf85327d6592cc0f4d89d300dfb77197acd34a7ffb1
g200x740 6ce1bdbf921fc8dc561d5f6e720c9ce2fabc5ea09559d3a76c82528d3a8c1a1d
mas76 91f624659e181538020e0c627910f02ffa6b355d6df708ef324e697a69485a74
mc11 55f4d9c9d2022cffeb3e07cd7398753f5aab720f16fa49ab17223375bab83874
mine-166-5 5c02fc60f58acb8b5d5242c7aadd276bd2d5eb42b9b9341c304aaa43b0f78a6e
mine-90-10 917855ca305ab7f9ec6c3c89d0bd903dee91c67e2d8f736147b69d6bda73b6a8
mod011 73ab054b046a80b84201b156884d888d08cf3d896edbf75c4121efbf883ab6c3
n5-3 48efedf21c4057851a4ef7efc79fbbcbd292b68ee5f6b6a16e904d11ab11bacc
neos-1445765 195639d1186c8f70b6cf563b0f67f6090b55b3936ade34a32ed40e5dbb67d6fe
neos-1456979 546c4066daa234fe8191830b9b96be88691fbe5915132fdc779206e04261c22b
neos-1582420 39f3bdab0bf6f68d8ff403f30d071e29bbf52bbf3decabf6711069d9ae49d458
neos-3216931-puriri c16b3b767bd5ad71da47d9c2d22dda4bc4d1ea5887b38200659f66d35697bb55
neos5 2888e9aeb10a4cf16d3b9ad221302fd3de815ce1454b31e660ebd060589c1072
nexp-150-20-8-5 f416735f6e85f3e90f40c7cda1ceca6657dd2d800ac70dc5f325a2e3e4d1f7c7
noswot f4ac4805801d06bd12e7f67204101928413f7df27fa347bfca1c918e29bca86b
ns1830653 a4e3c130f7ff6ebab4d6781a7e95fadc6c4c043e3e65d95b90f3e2e5e46f1017
pg b4344d7361aca3d0ff039e5de05d2ad38cfe7c9b9b8300fab4573b35821457b2
qiu 2670e7e9f5d1d29a4d1dc4a4c188a3dd71f28cfcf33a6bf4b6622e65395f9254
ran12x21 15ad9b8724f5ba4f6ac958e442040a68abab37943e6a0a4cdf59f8a24e03e2b6
ran13x13 ddf6f7b055f8cc7442c39a5f3853c3813a8b1f18ae66378d752938337b9cc579
rmatr100-p10 86e4b03e3db2298c29e3ce5863e76b319e95252da2a834d7441d9346dfa4a423
rmatr100-p5 f26d3dd6fdecd9794d9574fc7516f010e03a9815b52da5a36303170caff60c32
seymour1 fbcef8581c27234abf5816cbd1ddd5b6b6fdc3764b57d36d85c517d9fd3e9bac
timtab1 5867d1a9c1067a849211c1a61bdb8839fb0025255dde09989d0ed333e0674d7a
"
# END long corpus

# Additional MIPLIB 2017 benchmark models, separate so the acceptance draws do not change.
# Screened for moderate HiGHS times in https://plato.asu.edu/ftp/milp_tables/12threads.res,
# under 16 MB uncompressed and enough objective columns to reprice.
CORPUS_LONG_EXTRA="
cbs-cta 4f688482bbf0702ff0176fc027ee13967c1a8dbf8f243f8b2cebbb35bef534fa
mushroom-best 194e8294166d8a5583fb31aabd55ebdce885c36e589dfd9309bc772133a3c4c8
mzzv11 589a65f16ca2dc15161586510e5be20fe6f8b2d8b141386268c9403a209b2371
mzzv42z a4673fa7217171672576f955d6a006eae706741bd1f35c56d5680d5f131a68ae
neos-1122047 c11a94d419ca24d5ae42c43c01d6a950211faa90cb1582996a3b4db6ecc5a1d8
neos-1171448 07c1847ca86e1f1d01895ba2bc207c4592f5db69dd4dda9abc6514ab038133e7
neos-4722843-widden 48159f61eef6da6ca53121d2f3e4694f9fd5e8b99bf199c0e179e0d1ebc4d607
neos-860300 d1b2a0a0500834ef6e3a97a6dbfc17c48226c6619056edfedf990e4d83c01504
neos-960392 3d0f5da52b3cd6519ebeb3f9359b457b2425087da1822160514459c050ea3fca
qap10 86c1f147d75688fe154f9dd402032f0c3b8ce164a70e4d0e350fec6c00d20c66
tr12-30 94f8cf2fd2fc920ed6ea2452b0755aeec110eb8404716554485c25e7a1e06a3d
unitcal_7 e9c83822eacf7b929134baf74c75be489304c545d390858666869e5755fec9a0
"

# corpus <list> <directory under $MT_CORPUS, or nothing>
corpus() {
    local dir=${MT_CORPUS:-$HOME/.local/share/mip-torture/corpus}${2:+/$2} name sha
    mkdir -p "$dir"
    while read -r name sha; do
        [ -n "$name" ] || continue
        [ -e "$dir/$name.mps" ] && continue
        curl -sSfL --retry 3 -o "$dir/$name.mps.gz" "https://miplib.zib.de/WebData/instances/$name.mps.gz"
        echo "$sha  $dir/$name.mps.gz" | sha256sum --check --quiet
        gunzip "$dir/$name.mps.gz"
    done <<<"$1"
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
        prefix=$ROOT/hipo/$id
        # The sandbox cannot follow Debian's /etc/alternatives links. Pin serial
        # BLAS directly so a benchmark job still uses just its one processor.
        local blas=/usr/lib/$(gcc -print-multiarch)/openblas-serial
        [ -f "$blas/libopenblas.so" ] || { echo 'install libopenblas-serial-dev for HiPO' >&2; exit 2; }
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
        *) echo "unknown target: $target" >&2; exit 2 ;;
    esac
done
log "toolchain ready in $ROOT"
