# Two corrections to RULE.md, before the run is read

Coordinator, thread [T-01a29a57](https://ampcode.com/threads/T-01a29a57-9cde-7724-b009-6bfc0d86208f), 25 December 2026. 26 of the 30 files are done, and no result has been
read. Nothing about the run, the score or the reading changes. [T-01a2aaef](https://ampcode.com/threads/T-01a2aaef-17de-77bb-b63b-db65d95f41ef) found both points by reading the scripts.

1. **Rows and columns keep the order of the file.** `RULE.md` and the comment in `mini.toml` say that they are shuffled once. They aren't: `transforms` is empty, and what is left gives fresh names only.
   Both builds still get the same text, so the comparison holds. It is one more difference from Mittelmann, who permutes them.
2. **The published optima come from version 31 of `miplib2017.solu`.** Version 38 differs on two of the 240 names, by about 1e-4 of the value. Neither was drawn.
