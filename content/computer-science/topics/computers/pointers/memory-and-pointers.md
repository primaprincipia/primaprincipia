---
title: Memory and pointers
minutes: 20
introduces: [pointer]
license: CC BY-SA 4.0
license_url: https://creativecommons.org/licenses/by-sa/4.0/
---

::: figure memory
caption: The memory of a very small computer: 16 bytes, at addresses 0 to 15.
widget: memory
:::

::: show memory step=0

Memory is a long sequence of bytes. Each byte holds a number from 0 to 255, and each has its own number, the **address**, which says where in the sequence it is.

To keep things visible, we'll use a computer with only 16 bytes of memory. Real ones have billions, but the principle is the same.

::: show memory step=1

## Variables

Declaring a variable reserves space for it. In `char x = 72;`, the compiler picks a free byte, here the one at address 1, and stores 72 in it.

The name `x` exists for our benefit. In the compiled program only the address is left.

::: show memory step=2

## Storing an address

An address is itself just a number, so it can be stored in memory like any other. A variable that holds an address is called a **pointer**.

In `char *p = &x;`, the `&` means "the address of". So `p` receives the value 1. The arrow in the figure isn't something the computer knows about. It is only a way of drawing that number.

On our computer an address fits in a single byte. On a 64-bit machine, a pointer takes up 8.

::: show memory step=3

## Following a pointer

Writing `*p` means "the value at the address stored in `p`". Reading it takes two memory accesses: one to get the address out of `p`, and one to get the value at that address. This is called *dereferencing*.

::: show memory step=4

Assignment works in the same way. `*p = 74;` never mentions `x`, but it changes `x`, since that is the byte `p` refers to. The value of `p` stays the same.

::: show memory step=5

## Strings

C has no real string type. Text is a run of bytes, with a number standing for each character: 72 for `H`, 105 for `i`, 33 for `!`.

Nothing in memory says how long the text is. Instead, a zero byte marks its end, so `char s[] = "Hi!";` takes four bytes rather than three.

::: show memory step=6

To print a string, you pass the address of its first character. `puts(p)` prints the byte at that address, moves on to the next one, and continues until it reaches a zero.

::: show memory step=7

## When the zero is missing

Suppose another variable, `pin`, happens to be stored right behind our string, and a bug overwrites the terminating zero with a question mark.

`puts` has no way to know that the string was meant to end there. It continues into `pin` and prints that too. Reading past the end of a buffer like this is a common source of real vulnerabilities. In C it is *undefined behaviour*: the language makes no promise about what happens.

::: show memory step=8

## Try it

You can now change the memory yourself. Select a byte to edit it or to point `p` at it, then print from `p`.

Some things to try: can you make it print only `Hi` by changing a single byte? What happens if `p` holds an address that doesn't exist?

::: quiz
`p` is stored at address 13 and holds the value 4. The byte at address 4 holds 72. What is the value of `*p`?
answer: 72
hint: There are two steps: look into `p`, then go to the address you find there.
why: `p` holds the address 4, and the byte at that address is 72.
see: Following a pointer
:::

::: quiz
How many bytes of memory does `char s[] = "hello";` take up?
answer: 6
hint: Something is stored after the last letter.
why: Five letters, and the zero that marks the end.
see: Strings
:::

::: quiz
`p` points at `x`. What does `*p = 74;` change?
- [ ] The address stored in `p`
- [x] The value of `x`
- [ ] Both
hint: Compare `*p = …` with `p = …`.
why: `*p` refers to the byte that `p` points at, which is `x`. The address in `p` stays the same.
see: Following a pointer
:::
