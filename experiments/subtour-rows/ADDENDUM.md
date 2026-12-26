# CUT-79, addendum 1: the closed file list, the build and the reader (T-01a2a9fa-13ac)

Written on 26 December 2026, before any solve with the change on a file of part 3. Lines: `LINES.md`, sha256 `027b02c8…`. Nothing in them changes.

**Files of part 3, closed.** `reach3.py` (`44b1cf2b…`) has read 869 permitted texts: 761 of up to 5 MB packed and 108 of 5 to 60 MB. The 22 above 60 MB are not read. HiGHS can't read the section INDICATORS of five files that hold the structure. The other files with it are the four development files and these eleven:

- Never run by me: ns1905800, neos-5260764-orauea, neos-5266653-tugela, neos-5221106-oparau, neos-5189128-totara, **ns2137859** (new, 320 places, from the larger files).
- Run by me without the change: ns1905797, neos-3695882-vesdre, ns1456591, ns1631475 and **neos-3572885-glina** (new, 3 places). glina is one of the 69 files of part 2, which said that none of them holds the structure. My first scan grouped the copies of a time in another way and saw 2 places there. The registered script sees 3, so I read all 761 again with it; nothing else changed. glina leaves part 2, which has 68 files.

`mip-torture permitted` lets all eleven pass. ns1905800 and ns2137859 have no page in MIPLIB 2017 and so no published point.

**Build.** HiGHS `e78502b04` on n46 `3c1805375`, Release, one binary for both arms: `75f60c043aa5e9476446b1fc5f4f965b0004ac07dfd19fdd7f58965bd242ee66`. It was built from `cd4154be6`, which has the same `highs/`, `extern/`, `app/` and `cmake/`. `e78502b04` only makes the unit test stronger.

**Hashes** (sha256; the file `SHA256SUMS` that lists them is `37a3b575…`). The scripts are in this folder, and the job checks the hashes before each start.

| File | Hash |
|---|---|
| `pair79.py` | `a4b3c3d50e24b8a6f95fa1fe7d8e4a2021bf34e1c8cf5f2f71c48d2dda10c682` |
| `read79.py` | `9041b9cba31682cee7f3f1dc383fc7fd1033500da1662eaa669b4811fc550b9f` |
| `check.py` | `ea3a245caa5d476e7c18bce65df7726e44e3f13ce91187145563bce7c59ce7c6` |
| `settle.py` | `28a8a5e756a3a9fe6dec22f4636e0bcde17e25bee8df5ec924dfbc99cf517ff7` |
| `cut79/part3.txt` | `c0304ebcfc8aa85917b445533b0f46d23e1629ff8512f2257c847dc794d7fbbc` |
| `cut79/never.txt` | `00d97e94ad6afcc65e7253bbd585ba87a2d94fa75dab2666425428828446967d` |
| `cut79/seeds.txt` | `1000ab1ab1dded451024b4d32eb05d129f7761585bee2bcc0edecce52d0fe0d3` |
| `cut79/arms.json` | `4b07729e0ce521dcefd0053917a4b4e5d1e374db5a673c010564238098da72c8` |
| `cut79/best79.tsv` | `c2bb0a0be0c413baf3c02f0525889ced284a58f501a7c2af5394ae024ff5080e` |
| `cut79/settled.tsv` | `9486a7e1c32029944d98133854239ddb88eed5247db21adcef1f3dcdf25cb2c7` |
| `cut79/models.sha256` | `cc85d4c7fac80aebc273baef90a2dd4fdce3a6b7e202d9cbde2f4fbc680aa337` |

**Check of the rows before the freeze.** `fuzz.py` with a build of `mutants.sh` solves small random models and holds every row that the separator adds against the presolved model: a second solve without the rows finds the largest value of its left side. An earlier form compared only the optima with and without the rows, and a planted fault got past it, because a wrong row does no harm once the optimum is known.

- The real separator: 7,000 models, 1,382 with the structure, 2,954 rows, all of them hold, and no optimum differs.
- Eight planted faults: each gives invalid rows. They are bounded sides mixed, a right side too small by one, arcs that take no time, arcs with negative time, copies that overlap, at-most-two rows read as at-most-one, other binaries of a row ignored, and a row that holds only a part of a set.
- Only 23 of the rows come from the 2,000 models with separate arrival and departure times, since the structure is rare there.

**Reference points.** `settled.tsv` holds MIPLIB's points for nine files, with their integers fixed and rows and bounds held to 1e-10 by upstream HiGHS. Only a settled point, or a settled point of a solve here, can make an answer wrong. For neos-3695882-vesdre that is 518.5; the listed 518.05 breaks a row by 0.15 once its integers are whole.

**What the reader does where the lines leave room.**

- A gap of an infeasible or unread point can't arise: every point is audited exactly, and the count stops at a wrong answer.
- "Improves" means that the whole interval of the ratio is below 1. A file without a point in either arm has the ratio 1 and doesn't improve, however much its bound rises.
- The dual bounds are printed beside the figures. They decide nothing.

**Order.** Seed by seed over all eleven files, so that a run that is cut short has whole seeds. At most 9.2 hours at 8 threads on c2.
