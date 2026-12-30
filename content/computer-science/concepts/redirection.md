---
title: Redirection
---

Connecting the input or output of a program to a file, instead of the keyboard or
the screen.

The shell does this before it starts the program, which doesn't notice:

- `< file` reads the input from a file.
- `> file` writes the output to a file, and replaces what was in it.
- `>> file` adds the output to the end of a file.
- `2> file` does the same as `>`, but with error messages.

It works for all programs, because each of them uses the same
[standard streams](concept:standard-streams).
