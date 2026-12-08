#!/usr/bin/env bash
# Builds the pinned solver toolchain mip-torture runs against.
#
#   toolchain/build.sh [target...]     targets: deps highs highs-cli soplex scip shim (default: all these),
#                                               highs-old, candidate, corpus
#
# `CANDIDATE_SRC=<a HiGHS source tree> toolchain/build.sh candidate` builds that tree and
# the worker shim against it, and prints the MT_CANDIDATE to export.
#
# `toolchain/build.sh corpus` fetches a starting corpus of MIPLIB files into $MT_CORPUS
# (default ~/.local/share/mip-torture/corpus), for batteries/corpus.toml.
#
# Everything else lands in $MT_TOOLCHAIN (default ~/.cache/mip-torture). Each target is
# skipped when its stamp file is present, so the script is cheap to re-run.
set -euo pipefail

ROOT=${MT_TOOLCHAIN:-$HOME/.cache/mip-torture}
JOBS=${JOBS:-$(nproc)}
SRC=$ROOT/src

# Pinned upstream releases: tag, then the commit the tag must resolve to.
HIGHS_TAG=v1.16.0  HIGHS_SHA=f3f113d230429a8c0014b12ab0dd1a3847e58c55
SOPLEX_TAG=v8.1.0  SOPLEX_SHA=a00610534e044f35aa298059eb963312336c4c9c
SCIP_TAG=v10.1.0   SCIP_SHA=c8e5737a847219d2811f7dfbd7cc6aa5b96df684
HIGHS_CLI_TGZ=highs-1.16.0-x86_64-linux-gnu-static-mit.tar.gz
HIGHS_CLI_SHA256=efff37587a1af0a1c7086be7a232c19de3b545f62fb7e2f19cd49b37c7718fe1

log() { printf '\n== %s\n' "$*" >&2; }

fetch() { # fetch <repo> <tag> <sha> <dir>
    local repo=$1 tag=$2 sha=$3 dir=$4
    if [ ! -d "$dir/.git" ]; then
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

# HiGHS as a static library with headers, for the worker shim to link.
highs() {
    local prefix=$ROOT/highs-release
    [ -e "$prefix/.built-$HIGHS_SHA" ] && return
    log "building HiGHS $HIGHS_TAG (release)"
    fetch ERGO-Code/HiGHS "$HIGHS_TAG" "$HIGHS_SHA" "$SRC/highs"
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
    mkdir -p "$prefix"
    curl -sSfL -o "$prefix/$HIGHS_CLI_TGZ" \
        "https://github.com/ERGO-Code/HiGHS/releases/download/$HIGHS_TAG/$HIGHS_CLI_TGZ"
    echo "$HIGHS_CLI_SHA256  $prefix/$HIGHS_CLI_TGZ" | sha256sum --check --quiet
    tar -xzf "$prefix/$HIGHS_CLI_TGZ" -C "$prefix"
    touch "$prefix/.built-$HIGHS_CLI_SHA256"
}

soplex() {
    local prefix=$ROOT/soplex
    [ -e "$prefix/.built-$SOPLEX_SHA" ] && return
    log "building SoPlex $SOPLEX_TAG"
    fetch scipopt/soplex "$SOPLEX_TAG" "$SOPLEX_SHA" "$SRC/soplex"
    cmake -S "$SRC/soplex" -B "$ROOT/build/soplex" -G Ninja \
        -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX="$prefix" \
        -DGMP=ON -DBOOST=ON -DMPFR=ON -DPAPILO=OFF -DZLIB=OFF >/dev/null
    cmake --build "$ROOT/build/soplex" -j "$JOBS"
    cmake --install "$ROOT/build/soplex" >/dev/null
    touch "$prefix/.built-$SOPLEX_SHA"
}

# SCIP with exact rational solving; the same binary serves as the floating-point SCIP target.
scip() {
    local prefix=$ROOT/scip
    [ -e "$prefix/.built-$SCIP_SHA" ] && return
    soplex
    log "building SCIP $SCIP_TAG with EXACTSOLVE"
    fetch scipopt/scip "$SCIP_TAG" "$SCIP_SHA" "$SRC/scip"
    cmake -S "$SRC/scip" -B "$ROOT/build/scip" -G Ninja \
        -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX="$prefix" \
        -DSOPLEX_DIR="$ROOT/soplex" -DLPS=spx -DEXACTSOLVE=ON -DGMP=ON -DMPFR=ON \
        -DSHARED=OFF -DAUTOBUILD=OFF -DPAPILO=OFF -DZIMPL=OFF -DIPOPT=OFF \
        -DREADLINE=OFF -DZLIB=OFF -DSYM=none -DTPI=none >/dev/null
    cmake --build "$ROOT/build/scip" -j "$JOBS" --target scip
    mkdir -p "$prefix/bin"
    cp "$ROOT/build/scip/bin/scip" "$prefix/bin/scip"
    touch "$prefix/.built-$SCIP_SHA"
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
1.16.1 c642f5d8115eed942be9a94f625eef05469a36a7bb93aeb7fb428a55bd906f5f https://github.com/ERGO-Code/HiGHS/releases/download/v1.16.1/highs-1.16.1-x86_64-linux-gnu-static-mit.tar.gz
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

corpus() {
    local dir=${MT_CORPUS:-$HOME/.local/share/mip-torture/corpus} name sha
    mkdir -p "$dir"
    while read -r name sha; do
        [ -n "$name" ] || continue
        [ -e "$dir/$name.mps" ] && continue
        curl -sSfL -o "$dir/$name.mps.gz" "https://miplib.zib.de/WebData/instances/$name.mps.gz"
        echo "$sha  $dir/$name.mps.gz" | sha256sum --check --quiet
        gunzip "$dir/$name.mps.gz"
    done <<<"$CORPUS"
    log "corpus of $(find "$dir" -maxdepth 1 -name '*.mps' | wc -l) files in $dir"
}

# The worker shim from this repository, linked against the pinned HiGHS.
shim() {
    local here source out
    here=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
    source=$here/workers/highs-shim/shim.cpp
    out=$ROOT/shim/highs-shim
    highs
    [ "$out" -nt "$source" ] && [ "$out" -nt "$ROOT/highs-release/.built-$HIGHS_SHA" ] && return
    log "building the HiGHS worker shim"
    mkdir -p "$ROOT/shim"
    g++ -O2 -std=c++17 -Wall -Wextra "$source" -I"$ROOT/highs-release/include/highs" \
        -L"$ROOT/highs-release/lib" -lhighs -lpthread -o "$out"
}

# The solver under test: any source tree that builds like HiGHS and keeps highs_c_api.h.
# Each state of the tree gets its own directory, so two candidates can be compared.
candidate() {
    local here source tree id prefix
    here=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
    source=$here/workers/highs-shim/shim.cpp
    tree=$(cd "${CANDIDATE_SRC:?set CANDIDATE_SRC to the source tree of the candidate}" && pwd)
    id=$( { git -C "$tree" rev-parse HEAD 2>/dev/null; git -C "$tree" diff HEAD 2>/dev/null; echo "$tree"; } | sha256sum | cut -c1-12)
    prefix=$ROOT/candidate/$id
    if [ ! -e "$prefix/.built" ]; then
        log "building the candidate from $tree"
        cmake -S "$tree" -B "$prefix/build" -G Ninja \
            -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX="$prefix/install" \
            -DBUILD_SHARED_LIBS=OFF -DBUILD_TESTING=OFF -DBUILD_EXAMPLES=OFF -DZLIB=OFF >/dev/null
        cmake --build "$prefix/build" -j "$JOBS" >&2
        cmake --install "$prefix/build" >/dev/null
        g++ -O2 -std=c++17 -Wall -Wextra "$source" -I"$prefix/install/include/highs" \
            -L"$prefix/install/lib" -lhighs -lpthread -o "$prefix/highs-shim"
        touch "$prefix/.built"
    fi
    echo "export MT_CANDIDATE=$prefix/highs-shim"
}

mkdir -p "$ROOT" "$SRC"
[ $# -eq 0 ] && set -- deps highs highs-cli soplex scip shim
for target in "$@"; do
    case $target in
        deps) deps ;;
        highs) highs ;;
        highs-cli) highs_cli ;;
        soplex) soplex ;;
        scip) scip ;;
        shim) shim ;;
        highs-old) highs_old ;;
        candidate) candidate ;;
        corpus) corpus ;;
        *) echo "unknown target: $target" >&2; exit 2 ;;
    esac
done
log "toolchain ready in $ROOT"
