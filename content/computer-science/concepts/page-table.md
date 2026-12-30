---
title: Page table
---

A list that says where in the real memory each part of a program's memory is. Every
program has one of its own.

These parts are called pages, and are often 4 KiB each. The operating system fills in
the table, and the processor looks up addresses in it. Since a single list for all
possible addresses would be huge, it is usually split into several levels.

Looking something up takes time, so the processor remembers recent results in the
[TLB](concept:tlb). The whole idea is called [virtual memory](concept:virtual-memory).
