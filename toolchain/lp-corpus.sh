#!/usr/bin/env bash
# Install the Netlib LP sets. See https://netlib.org/lp/data/readme for
# dimensions, sources and related problems. Keep one representative per model
# series: no smaller sizes, alternate objectives or primal/dual pairs across
# the split. In particular PEROLD is a PILOT and GFRD-PNC is related to SIERRA.
# All Ho & Loute staircase examples here are on the holdout side.
# MAROS-R7 is image restoration, unrelated to MAROS (production planning).
# lp-extra adds development families, including one per Kennington series.
set -euo pipefail

root=${MT_CORPUS:-$HOME/.local/share/mip-torture/corpus}
mkdir -p "$root/lp" "$root/lp-extra" "$root/lp-holdout"
tmp=$(mktemp -d "$root/.netlib.XXXXXXXX")
trap 'rm -rf "$tmp"' EXIT

fetch() {
    curl -fsSL --retry 3 -o "$tmp/${1##*/}" "https://netlib.org/lp/data/$1"
    echo "$2  $tmp/${1##*/}" | sha256sum --check --quiet
}

# Directory, Netlib name, SHA256 of compressed input and of expanded MPS.
# Check existing files too: an extra or misplaced model contaminates the split.
declare -A expected
while read -r set name compressed expanded; do
    model=${name##*/}
    input=$tmp/$model
    file=$root/$set/${model%.gz}.mps
    expected[$file]=1
    if [[ -f $file ]]; then
        echo "$expanded  $file" | sha256sum --check --quiet
        continue
    fi
    if [[ ! -x $tmp/emps ]]; then
        fetch emps.c fee41f544f6873a5e12bc598947828dc9964ef0676162e4df55e915760e2be22
        cc -std=c99 -o "$tmp/emps" "$tmp/emps.c"
    fi
    fetch "$name" "$compressed"
    # Kennington files have an extra layer of compression.
    if [[ $input == *.gz ]]; then
        gzip -d "$input"
        input=${input%.gz}
    fi
    # The harness reads whitespace-separated fields; replace embedded blanks.
    "$tmp/emps" -b < "$input" > "$tmp/model"
    echo "$expanded  $tmp/model" | sha256sum --check --quiet
    mv "$tmp/model" "$file"
done <<'NETLIB'
lp 25fv47 1a73d906caca6002d3aa29e8886493a08199b0b2815398f4edefb30e5abac025 07290b464eb79c0ed722e16ed29454b5802fb67daaa03b8ee7fd40aee7f9b508
lp 80bau3b 52bfce64dd3bf8a2eeabcb74be9d56e423b8d2b5360685a51798424c4c3f580a 79029616b71faf3d8690c5565695e93bc2f6dff3aaadbeb71ece21c10a9c50d0
lp bnl2 972ea8ea18826f5231c22afee33845cbd11538c537060f2fd65086ce588ca0f3 e57f068952efde4c829b24edc375db0d49fc1bde675b76db03aa706d30cb45ae
lp d2q06c 1026d25b8bc8334fc5035892f1943fe147890c30dcd4ad11f9b03d957cbb01c6 7e284eca79a87fe4b528a710e93a395a6e646f6df381ee131a38ace1fc1bf808
lp degen3 1c0fac4b7df3809d28b7b5059c49bee67749eb4b9460017dbc1863f7feb5d73e 7a149f601961000bc365c3431276d52d1e13e04ae459f98177d6b459d9a65475
lp fit2p 37430fabc613b188d3c600ad13f761e08cab1c72be1c9de9375035ed0edbe9c8 8133edb636b8ea454beb58e75b0366e21c32ee95409d2bd8cc7ed6eb5efa3d89
lp ganges caffb480d85b9c2fda5168a71153c5a1c6dec41b8e4ac71fdb116e5830e08cd4 a9f686e6ddd618b0d80a8231e0a08c73b3512a5df7a2869dce47b81472876e37
lp maros f4321ff3ddae49605951c1be5eec4dcd9f9f78439bedfd02ff9d0e3aebbe56f6 cbd7dcd034941ed87c07f89578c175abc496730ddaac25cceacd4d7b5f463c31
lp modszk1 83648640da99e2c52b05198eba62762621635a49814a5dbdb98eefd808f9d6de f2fa28c90f7a08c326aad2679700839b8fd5b1757a4165622c3867e1ab063f9a
lp nesm b6a4754e24e5a6dd505f8d0c67342d3d04e4ce2b7e8b85212bcc87e236c09d65 cdd411268cd14d5ec056da87c39a0c6d7a93fb15da9b9604e961729312a79cde
lp ship12l bb6c65988f8fa9ecab7b3c4e5600e9d51a58ddea5ee5928f0cd9a0addaf5af3f 9b48a8f1640f18ee53bf74d13e12de4946868c8f889bec8f9321dec5baa1c4e3
lp stocfor2 4629a0f9a9de2c997df324ae25ffe6df859929e5c08fdd60f12fe9cea17ac378 60ca18819fe3361758e5ee4aca80badb0d98e94c886adeb83c6299b4f02e5625
lp-holdout cycle 3dd36ead25abe287b3512fa392a275ed59ed2945b6f806378d4af3b678257fbf ea7686737ea072fefde9dc72974709e97064deb59b48c38032ffc8732b314053
lp-holdout czprob 2547dd2ac381d8f4f71545e4c47d1b7dbbd72ab20069731f35e00d299455652c 0fe601cb47e6af3d3b037ba5d142229ca0ab2b944e56085d45a1421140f029fe
lp-holdout d6cube 22d3c58afb2056fd3b41a8610a4638e9bcdfb4d89567a0841c0e599fda3eee6c 2fc3a84a1cabcb963446f185e4c57424530d0a9832619c62c505a2c9aadaedad
lp-holdout dfl001 72b94c3e25515c18eb50defe623f8563e299d5dcfb82050c69d86dc86d17e655 8892f47505701ccd6b16dac350e7a504b073fc3450be0f53d55948ad63090115
lp greenbea d495408c62df4410084ca8193a347fe9c2d5f56aa0e12f7fcb42b94f8a87fcc9 3d978068e59e9126ddd7599d845a111c66cc7a60709b7ea8c2441dc5f0e44fdf
lp-holdout grow22 7281c8d504188a88c60e5041bec459bceda9a9b37a4c0424b40af1811c9f02df 94c090772b8531459bc9097fca3805a871831b87c80438abefc070eec01b8bcb
lp pilot c5dde8c311f47e83f6f9d057639b957ad8dc1a2ccbe4a8a4835fd8289b73f3d8 bc521184b033a3450ce81b68e593d560fcbb10ea023d444af1d99fa240b64d27
lp-holdout scfxm3 c0e448521020b717f8c28fba1b51a7631a93b27ad04e1724eee6e4da14a4f9ad fc0c8dc4d05f8b6c8105ee5552fcdae7974c11cd9e48e97b8fc078057057bea9
lp-holdout scsd8 e11b8599a835b1dbde2831cb4238a14aee6fd65c839a347c0528507431b2e9ba e63c14bbbc69433770a41b2495966d7484de6aa13877f79cbf1d606a8a41eece
lp-holdout sctap3 8430eb65344251203343cad72e65ab27d1732ce720544bd60a4c3753a2b11057 e0ecf5f8b3cc81f4c712fd36fc360b12ac636387a9bc791bded03a62568bed34
lp shell c4b251254bfc79e88a491f885d708fa3474736898685b101beb80bd5efbbc2d2 3ef58427f7f252865fe258102e152558e59c16003f7880022c53d2eaf5ed7d81
lp-holdout sierra e3ba231fa5999bb11f5842c12815a3d72464537936e3cde5221b6c1844727420 2d5d36fde544c09ccb1484695db97a84e8fca63661deddaaeb014e27d98fe96e
lp-extra adlittle a8d81309f69682bdc02ff7b57841f06c7254fa5cca997c2b3deea794ea8efdfd fec81e24fa91bc545d97239b108b43e6034f37b4bf2455a3f8c179726b44d44c
lp-extra agg3 f37c2359d040151ce28f9a4a33f916652dc9be0c7277ae1645229f459c66a8cd 165982069c227d9ea8cd4256e14971145d7cb366395343991ed1343c284c0c43
lp-extra bandm 2d43005a87d997095ad6752523232cfb7c35f7482f60bbcf8052639bb9bbb097 244420cb770da5a27d579b09d0cf07228cd3a7f9d6392516edbb6445eff1013d
lp-extra beaconfd 70af4bb43fe8746b1575baac7c9a261b8e93e8d02e7f21ddfa2cd9302ddfc0b4 277ffc68fc6ab348066c708f362c5db1bc97d56c8d48d2d86094f5c537fd17d1
lp-extra boeing1 88623456e80f94c55647e19114e849598bccc8b41224a47655ec85e2aeef4353 3f67c9b14db80aa0f4cff29baccb450623eb8aa609e37dd03aeb936dc785d362
lp-extra bore3d 92bda52f562dc51c4f2608089e15b68f1618c7199305084738f18e7082715872 1bd24817ff568b4418181c1c40be017adf7c98e38ffbdd827a720d0609a32ca3
lp-extra e226 c1ad07f2f725dd452ed7090946d9d9d3fbfc5ccc571589936420c71c357463db bbcec15c6e75ebe51040315386388b83099ab578e9b84131dc0568227a9901bb
lp-extra forplan 1ef55691acd820a39c425338f3b3728037507fd6e07cb429007eff21dd08d6fb dfa31c8f298d92068e38bd44ff15681fa0edc6bd5179c6dd575c54f7d1f3bea6
lp-extra israel 8cf3fe7674408837937907493b00086b9a3206d75b1b8e859d90dbbccdbb20d5 119a04d815f7db33d67c0647144703a348087397f4440b2d83f1458d9253e5ab
lp-extra maros-r7 aeb112c0ffe264c73f5f8cb09efc4428f51a99cbeb61bc991c7b78d11e7e3103 ecf03c549d6babb5118186fdcf03d405c1b751d36185b1f5110631cea1f38f1b
lp-extra recipe cc053f4111f619da90b223455192543893a638b2d5e0490aeb8afad778ed9736 f967ab6466e4e9ad1914eb40d07d912149b4c5a6005252e86ba181048c3ca59c
lp-extra seba 5ca2b3c2d363d89493789f7e7c8691beafd4d730f8d7d2998a5d349e795d740e 0df2fe9070d28a4da3fa91f5c08fa41cb1937d6b4d43f44bcaf06f155eb6a712
lp-extra share1b b3071aa424f9af9385c1d9b156577caa1b59fb7217d8e57aeaeb817293f2736a e31eb15e886236ff331c29433bb930017793606c7c5e86feb6c4e9f41fae4dde
lp-extra kennington/cre-b.gz 435c8b2f78614b9b550db07ccfb96c13c04ea0caeeeb18ce31da755449ea6de5 1636ddb200a23f58e4a8ea36ffa6f6bdc73d5bfbce5ca9ee4a3d9f9b6e987bfc
lp-extra kennington/ken-13.gz c9a42842f00ad05ecf7b3e65c27c147a650e6a381148faf1926aa75095a616c8 f381842db705d5c7968131c330f22f2b15f9def2f758525678bc3b3d9484e4cb
lp-extra kennington/osa-14.gz 49bf6a1547ad9c277d3da07dad5f12c408196e0c0a130023407b4bdd77d52658 4037b2c6d969133c7ac57742e281be467964efd0e4b65ab6404eba7262aa5b0d
lp-extra kennington/pds-10.gz 8ba7011728cc7237875be3468f6e3e4eb4d67c1b866cfc5855788bb84155c00f 3b188a766c3489d0d03bffa23c0a0936c001555e292631fb63cebc3d706fb4bf
NETLIB

shopt -s dotglob
for file in "$root"/{lp,lp-extra,lp-holdout}/*.mps; do
    if [[ ! ${expected[$file]:-} ]]; then
        echo "Unexpected LP corpus file: $file" >&2
        exit 1
    fi
done
echo "Netlib: ${#expected[@]} LPs in $root/lp, $root/lp-extra and $root/lp-holdout" >&2
