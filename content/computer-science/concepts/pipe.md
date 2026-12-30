---
title: Pipe
---

A connection between two running programs: whatever the first one writes, the
second one can read. In the shell, `|` creates one.

In `grep error app.log | wc -l`, both programs run at the same time. `grep` finds the
lines, and `wc` counts them. Neither knows about the other, because both only use
their [standard streams](concept:standard-streams).

The data never touches the disk. It goes through a small buffer in memory, and if
that is full, the first program has to wait.
