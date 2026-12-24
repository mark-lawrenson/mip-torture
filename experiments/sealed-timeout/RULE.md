# Is a repeated timeout on one sealed file a bug? Rule for opening it, written 2026-12-24 before anything was run on it

In the 2x verdict of `8295a31e6` one file of `long-wide` ran to the limit of 300 s in three of its four rounds, each
time on a drawn neighbour that upstream 1.16.1 solved. The owner's order, relayed by the Space on 2026-12-24: look for
the fault on altered copies of permitted models first; if that finds none, this one file may be opened to find out
whether there is a genuine bug. "if there's a bug it can get a bug fix seperate from tuning."

**The condition is met.** 177 permitted files gave one hit, on neos-1601936, and 174 altered copies of permitted files
gave another, on acc-tight4. Fresh seeds showed that both were luck.

**What may be run.** This file alone, as it is, and its four neighbours from the verdict. No other file of `long-wide`.
Builds: upstream 1.16.1, `8295a31e6`, and commits between the two for a bisect. 8 threads, zero gaps.

1. *Does it repeat?* The four texts of the verdict at seeds 0 to 5, both builds, 300 s. It repeats if on at least two
   texts the stack is unsolved, or more than 3 times as slow, on at least four of the six seeds, and solves fewer of the
   six than upstream. If it doesn't, the timeouts are recorded as chance and the file is closed.
2. *Which commit?* A bisect on a text that repeats, reading at least four seeds a step.
3. *What is it?* A **bug** is code that does something other than what it is meant to do: a wrong or lost bound, a limit
   that isn't kept, a loop that makes no progress, work thrown away by mistake, an answer to a stale question. It is shown
   by counts or a trace at the faulty place, not by the time. Everything else is the search taking another path, and
   it is recorded and left alone.

**What may follow.** A bug gets a repair of its root cause, in a commit of its own, with a generated or hand-made model
as its unit case. No parameter, threshold, heuristic or order is chosen by what it does on this file, and no speed is
claimed on it. The repair is judged by the usual gates and on permitted files.

**Afterwards** the file leaves `long-wide` and another takes its place before the next `speedup wide`.
