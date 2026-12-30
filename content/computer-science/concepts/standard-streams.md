---
title: Standard streams
---

The three connections that every program starts with: standard input, where it
reads from, standard output, where its results go, and standard error, where its
error messages go.

Normally, the first one is your keyboard, and the other two are your screen. A
program doesn't have to know, because the shell can connect them to something else,
such as a file or a [pipe](concept:pipe).

Each has a number: 0 for standard input, 1 for standard output, and 2 for standard
error.
