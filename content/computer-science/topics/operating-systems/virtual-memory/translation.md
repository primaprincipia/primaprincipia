---
title: Pages and address translation
minutes: 20
introduces: [virtual-memory, page-table]
license: CC BY-SA 3.0
license_url: https://creativecommons.org/licenses/by-sa/3.0/
source: Computer Science from the Bottom Up, chapter 6, by Ian Wienand
source_url: https://www.bottomupcs.com/ch06.html
changes: Condensed and rewritten, with new figures and code. Updates page sizes for current processors.
---

::: figure spaces
caption: Pages of two processes, and the physical frames that hold them.
widget: spaces
:::

::: figure sizes
caption: Common page sizes. Larger pages need more offset bits, and fewer pages cover the same memory.

| Page size | Offset bits | Pages in 4 GiB | Where you find it |
|---|--:|--:|---|
| 4 KiB | 12 | 1,048,576 | x86-64, most ARM systems |
| 16 KiB | 14 | 262,144 | macOS on Apple silicon |
| 64 KiB | 16 | 65,536 | Some ARM servers |
| 2 MiB | 21 | 2,048 | Large pages on x86-64 and ARM |
| 1 GiB | 30 | 4 | Huge pages for databases and virtual machines |
:::

::: figure address
caption: A 32-bit virtual address, bit by bit. Edit the address to see how it divides.
widget: address
:::

::: figure walk
caption: Translating 0x80001234 with a linear page table.
widget: walk
:::

::: figure translate
caption: Address translation written out in C. In practice the processor does this in hardware.

```c
#define PAGE_SHIFT 12
#define PAGE_SIZE  (1u << PAGE_SHIFT)
#define PRESENT    0x1
#define WRITABLE   0x2

uint32_t translate(uint32_t vaddr, bool write)
{
    uint32_t page   = vaddr >> PAGE_SHIFT;
    uint32_t offset = vaddr & (PAGE_SIZE - 1);

    uint32_t entry = page_table[page];

    if (!(entry & PRESENT))
        page_fault(vaddr);   // does not return
    if (write && !(entry & WRITABLE))
        page_fault(vaddr);

    uint32_t frame = entry >> PAGE_SHIFT;
    return (frame << PAGE_SHIFT) | offset;
}
```
:::

::: figure flags
caption: Some of the flags in an x86-64 page table entry.

| Bit | Name | Meaning |
|--:|---|---|
| 0 | Present | The entry holds a valid translation |
| 1 | Writable | Writes are allowed, not only reads |
| 2 | User | Programs may use it, not only the kernel |
| 5 | Accessed | Set by the processor when the page is used |
| 6 | Dirty | Set by the processor when the page is written |
| 63 | No-execute | Instructions may not be run from this page |
:::

::: show spaces step=0

Virtual memory is often described as a way to extend RAM by using the disk as extra, slower memory. Operating systems can do that, and call it *swapping*. But it is a useful side effect, not the purpose.

Virtual memory is about **address space**: the range of addresses a program can use. A processor with 32-bit addresses can name 2^32 different bytes, or 4 GiB, from `0x00000000` to `0xFFFFFFFF`. That is true whether the machine has 1 GiB of RAM installed or 64.

The central idea is that the addresses a program uses don't refer directly to locations in the memory chips. They are *virtual* addresses. On every load and store, the processor converts the virtual address to a *physical* one, following rules set up by the operating system. This lesson is about how that conversion works, and how it can be fast enough to happen on every memory access.

## Pages

Tracking a separate translation for every byte would take far more memory than it manages. So the address space is divided into fixed-size blocks called **pages**, and translation happens a whole page at a time.

A typical process uses only a small part of its address space: some pages for code, some for the heap, some for the stack. Everything between them is unused. Those gaps cost nothing, because no memory stands behind them.

::: show sizes

The most common page size is 4 KiB, but it isn't universal. Choosing one is a trade-off. Small pages mean more of them to keep track of. Large pages waste memory, because even a single byte needs a whole page behind it.

You may object that `malloc` will happily give you 20 bytes. It can, because it requests whole pages from the operating system and divides them up itself. The hardware and the kernel's page tables know nothing of those 20 bytes.

::: show spaces step=0-1

## Frames

Physical memory is divided in the same way. A page-sized block of physical memory is called a **frame**. A page is a range of addresses, and a frame is the actual memory that can stand behind it.

The operating system keeps a record of every frame and whether it is in use. It learns how much memory there is, and where, from the firmware when the machine starts.

::: show spaces step=1-2

## Page tables

What remains is to record which page is held in which frame. That record is the **page table**. When a process asks for memory, the operating system finds a free frame and adds an entry to the table. When the memory is given back, the entry is removed and the frame can be reused.

Neighbouring pages don't need neighbouring frames. Pages `0x80001` and `0x80002` look contiguous to the program, although their frames are apart. Over time, free memory breaks up into scattered holes, and without this indirection every program would have to work around them.

::: show spaces step=2-3

Each process has its own page table. Two processes can use the same virtual address and reach different frames, so neither needs to know that the other exists.

This is also where **protection** comes from. A process can only reach frames that appear in its page table, and only the operating system can change that table. There is simply no address a process could use to read another's private memory.

::: show address step=0

## Splitting an address

To translate an address, we first need to know which page it lies in. Take `0x80001234` as an example, with 4 KiB pages.

A page of 4 KiB holds 4096 bytes, which is 2^12. It therefore takes 12 bits to say which byte *within* a page we mean.

::: show address step=1

So the lowest 12 bits are the **offset** into the page, and the remaining 20 bits are the **page number**. One hexadecimal digit is exactly four bits, so with 4 KiB pages you can split an address by eye: the last three digits are the offset. Here, the page number is `0x80001` and the offset is `0x234`.

Nothing had to be calculated. Because the page size is a power of two, dividing by it only means separating the high bits from the low ones.

::: show walk step=0-2

## Translating it

The simplest page table is an array with one entry per page, known as a **linear page table**. The page number is the index. For our address, that's entry `0x80001`, or 524,289 in decimal.

::: show walk step=2-4

The entry holds the number of a frame, `0x00042`. The offset isn't translated at all: a byte that lies 564 bytes into the page also lies 564 bytes into the frame. Putting the frame number in front of the unchanged offset gives the physical address, `0x00042234`.

::: show translate lines=6-20

## The same thing in code

Written as a C function, translation takes a handful of operations. The `write` argument says whether the program wants to store to the address or just read it. We'll go through it with the same address, `0x80001234`.

::: show translate lines=8-9 watch="page = 0x80001; offset = 0x234"

The first two lines split the address. Shifting right by 12 drops the offset and leaves the page number. For the offset we do the opposite and keep only the low 12 bits. `PAGE_SIZE - 1` is `0xFFF`, which has exactly those bits set.

::: show translate lines=11 watch="page = 0x80001; offset = 0x234; entry = 0x00042003"

Next comes the lookup. It is an ordinary array access, and this matters later: the page table itself lives in memory, so **every translation costs a memory access of its own**.

The entry is `0x00042003`. Its upper 20 bits are the frame number. A frame always starts at a multiple of 4096, so the lower 12 bits of its address are always zero, and the entry can use that space for something else.

::: show flags

That space holds flags that describe the page. `PRESENT` says whether there is a translation at all, and `WRITABLE` whether the page may be modified. The processor checks them on each access.

Two of the flags work in the other direction. The processor sets *accessed* and *dirty* to tell the operating system how a page has been used. If memory runs short, a page that hasn't been accessed for a while is a good one to evict. And if it isn't dirty, any copy already on disk is still current and doesn't need to be written again.

::: show translate lines=13-16 watch="page = 0x80001; offset = 0x234; entry = 0x00042003; entry & PRESENT = 1; entry & WRITABLE = 2"

If a check fails, the processor stops the program and hands control to the operating system. This is a **page fault**, and it doesn't always mean something went wrong. The page may have been swapped out to disk, or never given a frame because nobody had touched it yet. The operating system then fixes the entry and lets the program try again.

If the process really had no right to use that address, the operating system usually ends it. That is the *segmentation fault* you may have met in C.

::: show translate lines=18-19 watch="page = 0x80001; offset = 0x234; entry = 0x00042003; frame = 0x00042; result = 0x00042234"

In our case both checks pass. Shifting the entry right discards the flags and leaves the frame number. Shifting it back makes room for the offset, and combining the two gives `0x00042234`.

::: quiz
With 16 KiB pages, what is the offset of the address `0x80001234`?
answer: 0x1234
hint: Work out how many bits it takes to count to 16 KiB. The offset is that many of the lowest bits.
why: 16 KiB is 2^14, so the offset is the lowest 14 bits: three hexadecimal digits and two more bits. The offset no longer ends exactly between two digits, but here the two extra bits happen to give the digit 1.
see: Splitting an address
:::

::: quiz
A page table maps page `0x00400` to frame `0x00047`, with 4 KiB pages. Which physical address does `0x00400ABC` refer to?
answer: 0x00047ABC
hint: Only the page number is translated.
why: The page number `0x00400` is replaced by the frame number `0x00047`, and the offset `0xABC` is carried over.
see: Translating it
:::

::: quiz
Two processes read the address `0x80001000` at the same moment and get different values. How is that possible?
- [ ] The operating system swaps the contents of that address each time it switches process.
- [x] Their page tables map the same page to different frames.
- [ ] One of the two reads must have failed.
hint: Think about what belongs to a process, and what is shared by all of them.
why: The address is virtual, and each process has its own page table. The same page number can lead to a different frame in each.
see: Page tables
:::

::: quiz
A page fault has just occurred. What do we know for certain?
- [ ] The program has a bug and has to be ended.
- [ ] The computer has run out of physical memory.
- [x] The processor could not complete the access, and the operating system has to step in.
hint: There are several harmless reasons for a page fault.
why: The fault itself only says that the page table didn't allow the access. The operating system then decides whether to fix the entry and continue, or to end the process.
see: The same thing in code
:::
