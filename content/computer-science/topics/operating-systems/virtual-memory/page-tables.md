---
title: Page tables in practice
minutes: 20
introduces: [page-table]
license: CC BY-SA 3.0
license_url: https://creativecommons.org/licenses/by-sa/3.0/
source: Computer Science from the Bottom Up, chapter 6, by Ian Wienand
source_url: https://www.bottomupcs.com/ch06.html
changes: Condensed and rewritten, with new figures and an updated description of table depth. Corrects the size of a 64-bit linear page table.
---

::: figure cost
caption: The size of one linear page table, with 4 KiB pages.

| Address bits | Entries | Entry size | Table size |
|--:|--:|--:|--:|
| 32 | 2^20 | 4 bytes | 4 MiB |
| 48 | 2^36 | 8 bytes | 512 GiB |
| 64 | 2^52 | 8 bytes | 32 PiB |
:::

::: figure levels
caption: The same translation with a two-level page table.
widget: levels
:::

::: show cost

## The table is too big

A [linear page table](lesson:cs-os-virtual-memory/translation) is simple, but it needs an entry for every page that *could* exist, used or not. With 32-bit addresses that's about a million entries of 4 bytes, or 4 MiB for every process. That is wasteful, but possible.

With 64-bit addresses it is hopeless: the table alone would take 32 PiB. Current processors use fewer bits than that, commonly 48, but even then a table would need 512 GiB per process. Almost all of it would describe pages that don't exist.

::: show levels step=0-1

## Tables of tables

The solution is to split the page table itself into page-sized pieces, and leave out the pieces that would be empty. A top-level table records where the remaining pieces are.

Now the page number has two parts. In our 32-bit example, the first 10 bits select an entry in the top-level table. Instead of a frame of data, that entry leads to a second table.

::: show levels step=1-3

The next 10 bits select an entry in the second table, and that one holds the frame number. The offset is again carried over unchanged.

Take a process that uses pages in three distant regions: code, heap and stack. It needs three second-level tables and the top-level one. That's four pages, or 16 KiB, instead of 4 MiB.

Longer addresses need more levels. x86-64 usually has four, each using 9 bits of the address: 9 + 9 + 9 + 9 bits, plus 12 for the offset, makes 48. Recent processors can add a fifth.

::: quiz
How many 8-byte entries fit into one 4 KiB page?
answer: 512
hint: Divide the size of the page by the size of an entry.
why: 4096 ÷ 8 is 512, or 2^9. That is why each level on x86-64 uses exactly 9 bits of the address: every table fills one page.
see: Tables of tables
:::

::: quiz
In the two-level example, addresses are split into 10, 10 and 12 bits. Which entry of the top-level table does the address `0x00401000` use?
answer: 1
hint: Shift the address right until only the first 10 bits are left.
why: The lower two parts take up 22 bits, and `0x00401000 >> 22` is 1. One top-level entry covers 4 MiB of address space.
see: Tables of tables
:::

::: quiz
A process uses only two pages, right next to each other and covered by the same top-level entry. How many pages do its two-level page tables take up?
answer: 2
hint: Count the top-level table as well.
why: One page for the top-level table and one for the single second-level table that isn't empty. A linear table would need 1024 pages.
see: Tables of tables
:::

::: quiz
What is the price of adding more levels?
- [ ] Each process can use less memory.
- [x] Each translation needs more memory accesses.
- [ ] Pages have to become larger.
hint: Follow the arrows in the figure and count how often memory is read.
why: Every level is a table in memory that has to be read before the next one can be found.
see: Tables of tables
:::
