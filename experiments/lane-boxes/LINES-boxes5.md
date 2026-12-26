# The lane boxes on n46: time and paths (T-01a2acd0-4e66)

Written on 26 December 2026, before any run of `581c2a9c1`. It takes the place of LINES-boxes4.md, sha256 `3009d165…`, whose run gave no speed: its reader took a closing line of a stopped run for a
step of the path. The coordinator (T-01a29a57) asked for this measurement, and ruled that the finished runs of LINES-boxes4 are not read again.

**Builds.** Old: n46, `3c1805375`. New: `581c2a9c1`, which is n46 and the two commits of the boxes. They applied without a conflict. The earlier runs compared `422d9af6a` with `442d6dd06`; this one asks
about the build that the boxes would join. Portable profile, built by `build.sh … rel`:

- `36a467b96928bdcf0e3e72d056393a852b100e1647ccad2aa3eebf0411420e24` old
- `e0c80d5bcbb312e9853cb5e434bd1127b0dd69766e7de2e4932b78522c2e0c6f` new

**Reader.** `lanes.py` beside this file, sha256 `994def4258e098f40f89b761543fab20521cd3f50cf45d4aaed287f6b5051a7b`, committed before this line. It isn't changed after a run has started.

**Seen before.** The first run, seeds 1 to 3, on a server with other jobs: neos-565672 0.664 (0.532 to 0.830), neos-4966258-blicks 0.889 (0.729 to 1.085), neos-4736745-arroux 1.080 (0.864 to 1.351).
Of the second run only neos-565672 seed 5 was seen, and full solves of that seed on b5: both favour the boxes. No time of `581c2a9c1` and none of the seeds below has been seen for any build.

## 1. Time

Files neos-565672, neos-4966258-blicks and neos-4736745-arroux: those of 23 profiled files whose solve waited for lanes in more than 10% of the wall on `422d9af6a`. Seeds 21 to 28, one pair each. 8 threads
on eight cores of one socket, one processor a core, 90 seconds a run, zero gaps, node-LP kernel on, no other job on the server. The two builds take turns at going first. The ratio of a pair is new over
old, the time to the last progress line that both print. The mean is geometric, with a 95% t interval over the eight seeds.

**Met means all of:**

- neos-565672: the whole interval is below 1.
- neos-4966258-blicks: the mean is at most 1.02.
- neos-4736745-arroux: the interval isn't wholly above 1.
- No pair is on another path, and each of the 24 pairs has a common line.

It is read once, when all 24 pairs are there. A run that the server stops goes on from its finished pairs. If the line is missed, the boxes stay out of this freeze and no more seeds are added.

## 2. Paths

`paths.py`, sha256 `004b64e2…`, 69 files of `names69.txt`, seed 1, zero gaps, node-LP kernel on and off, 1 and 8 threads. The runs of `3c1805375` are those of LINES-n45.md, by the same binary.
**Met:** no file on another path, and no run without a result that n46 has.

The boxes can join the freeze only if both parts are met. The gates of the build that takes them are not part of this line. The claim is the time on files that wait for lanes, and not a mean over a benchmark.
