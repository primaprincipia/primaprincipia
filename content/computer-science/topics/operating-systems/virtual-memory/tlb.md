---
title: The TLB
minutes: 20
introduces: [tlb]
license: CC BY-SA 3.0
license_url: https://creativecommons.org/licenses/by-sa/3.0/
source: Computer Science from the Bottom Up, chapter 6, by Ian Wienand
source_url: https://www.bottomupcs.com/ch06.html
changes: Condensed and rewritten, with new figures and an updated description of how current processors handle misses.
---

::: figure tlb
caption: A TLB with four entries that evicts the least recently used one. Choose a page to access it.
widget: tlb
:::

::: show tlb step=0

## Making it fast

[Page tables with several levels](lesson:cs-os-virtual-memory/page-tables) save space but cost time. With four of them, a single load could need four extra memory accesses just to find out where to look.

Processors avoid most of this work with a small cache of recent translations, the **translation lookaside buffer**, or TLB. It is checked first, and the [page table](concept:page-table) is consulted only if the translation isn't there.

::: show tlb step=0-2

The first access to page `0x80001` is a *miss*. The translation has to be found in the page table, and is then stored in the TLB. The next access is to a different address, but in the same page, so it is a *hit*.

That is why such a small cache works. Programs tend to stay in the same few pages for a while, and one entry covers all 4096 bytes of a page.

::: show tlb step=2-6

Once the TLB is full, adding a translation means evicting another. A common strategy is to evict the one that has gone unused for longest, or an approximation of that. Here, `0x00401` replaces `0x80001`.

On x86 and ARM, the processor handles a miss by itself: it walks the page table and carries on, and the operating system isn't involved unless no valid translation exists. Some other architectures, such as older MIPS processors, raise an exception on each miss and let the operating system fill the TLB. That is more flexible, but slower.

## Switching processes

There is one more catch. Two processes can use the same virtual address for different frames, so a translation cached for one would be wrong for the other.

The simple answer is to empty the TLB whenever the processor switches to another process. The new process then starts with nothing but misses. Many processors avoid this by storing an **address space identifier** with each entry. Entries of several processes can then coexist, and only those of the running process match.

::: quiz
A TLB with four entries evicts the least recently used one. It holds pages A, B, C and D, which were accessed in that order. Now the program accesses A, and then a new page, E. Which entry is evicted?
- [ ] A
- [x] B
- [ ] C
- [ ] D
hint: The access to A was a hit, but it still counts as a use.
why: After the second access to A, the page that has gone unused for longest is B.
see: Making it fast
:::

::: quiz
A program reads 16 KiB of memory from beginning to end, starting at the beginning of a page. Pages are 4 KiB and the TLB is empty. How many TLB misses does the data cause?
answer: 4
hint: What matters is the number of pages, not the number of reads.
why: 16 KiB is four pages. The first access to each one is a miss, and all others are hits.
see: Making it fast
:::

::: quiz
What does storing an address space identifier with each TLB entry achieve?
- [ ] Two processes can share the same page table.
- [ ] Each process gets a larger address space.
- [x] The TLB doesn't have to be emptied when the processor switches to another process.
hint: What would go wrong if entries of several processes were mixed without it?
why: The identifier shows which process an entry belongs to, so entries of several processes can be kept side by side.
see: Switching processes
:::
