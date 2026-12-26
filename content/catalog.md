<!--
The overview, in order. `#` is a topic, `##` a module (`id: title`), and each
list item a lesson: either a file in the module's folder, or `planned: title`.
-->

path: Learn to code = python, shell, c
path: What happens when a program runs? = python, shell, binary, processor, c, compiling, processes, syscalls
path: From Python to Rust = python, shell, binary, c, pointers, memory, rust

# Programming

## python: Python basics
about: Write your first programs: variables, decisions and functions.
- planned: Values and variables
- planned: Decisions and loops
- planned: Functions
- planned: Practical: a small command-line tool

## shell: The shell
about: Work with your computer by typing: commands, files and pipes.
- planned: Commands and files
- planned: Pipes and redirection
- planned: Practical: automate something

## c: C basics
about: A small language that hides very little of what the computer does.
needs: python, shell
- planned: Types and functions
- planned: Arrays and structs
- planned: Practical: build a program with several files

## pointers: Pointers
about: Memory, addresses, and variables that hold addresses.
needs: c, binary
- memory-and-pointers
- planned: Pointers and arrays
- planned: Practical: find a memory bug with a debugger

## memory: Stack and heap
about: Where variables live, and for how long.
needs: pointers
- planned: The stack
- planned: The heap
- planned: Practical: write a small allocator

## rust: Rust ownership
about: Let the compiler rule out whole classes of memory mistakes.
needs: memory
- planned: Ownership and moves
- planned: Borrowing
- planned: Practical: port a C program

# Data representation

## binary: Binary and hexadecimal
about: How numbers are written in bits, and why programmers count in sixteens.
- planned: Bits and bytes
- planned: Hexadecimal
- planned: Masks and flags

## numbers: Numbers and text
about: Negative numbers, fractions and text, and what gets lost in each.
needs: binary
- planned: Two's complement
- planned: Floating point
- planned: Text and Unicode

# Computer architecture

## processor: The processor
about: Fetching, decoding and executing instructions, many at a time.
needs: binary
- planned: Fetch, decode, execute
- planned: Pipelines and branch prediction

## caches: Caches
about: Why two loops that do the same work can differ hugely in speed.
needs: processor, memory
- planned: The memory hierarchy
- planned: How a cache finds data
- planned: Practical: measure your caches

## assembly: Reading assembly
about: See the instructions that your C code turns into.
needs: processor, pointers
- planned: Registers and instructions
- planned: Function calls
- planned: Practical: step through a program

# Operating systems

## processes: Files and processes
about: What is actually running when you run a command?
needs: shell
- planned: What a process is
- planned: Fork and exec
- planned: File descriptors

## syscalls: System calls
about: How programs ask the operating system to do things for them.
needs: processes, c
- planned: Crossing into the kernel
- planned: Practical: trace a program

## virtual-memory: Virtual memory
about: Why two programs can use the same address without getting in each other's way.
needs: pointers, processes
- translation
- page-tables
- tlb
- planned: What virtual memory makes possible
- planned: Practical: explore the memory of a process

# Toolchain

## compiling: From source to program
about: What the compiler, assembler and linker each do.
needs: c
- planned: The stages of a build
- planned: Practical: build a program by hand

## linking: Dynamic linking
about: How programs share code, and find it when they start.
needs: compiling, virtual-memory
- planned: Shared libraries
- planned: Relocations and the GOT
