---
title: Virtual memory
---

Every program has addresses of its own, and the processor translates them to places
in the real memory each time that the program uses one.

So two programs can use the same address without getting in each other's way, and none
of them can read what belongs to another. The operating system decides what each
address leads to, and writes it down in a [page table](concept:page-table).
