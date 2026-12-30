---
title: Exit status
---

A number that every program reports when it ends. 0 means that it succeeded, and
anything else that something went wrong.

Other programs can use it to decide what to do next. In the shell, `$?` is the status
of the last command, and `a && b` only runs `b` if `a` succeeded.
