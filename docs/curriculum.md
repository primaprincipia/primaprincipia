# Curriculum

A draft of what we want to teach, for both of us to edit. Nothing in here is on
the site until we change `content/`. Computer science comes first, and the other
subjects only as far as it needs them.

Steps: goals, comparing with other curricula, topics, modules, courses. Lessons
are planned later, one module at a time.

How to edit: change anything, delete what you don't want, and write `TODO` or a
question next to what you aren't sure about.

## About this plan

### Decided

- Practical. Universities often teach too much theory with too little practice.
- Opinionated: few languages, and one way to do things.
- Rust is the main language of computer science. Bash and Python come next.
- Rust is also the first language, although it is an unusual choice. Readers learn
  one language well, the compiler explains mistakes, and all later modules can use
  it. It also shows what Python hides, above all types. Python comes second.
  Ownership waits until the second module. We test the first lessons with a
  beginner before writing more, and could still start with Python after that.
- JavaScript only for the web, where nothing replaces it.
- We teach what all cloud providers have in common, not one of them. Practical work
  runs on the reader's own computer where possible.
- One Linux distribution, required for all practical work. WSL2 on Windows, UTM
  on macOS.
- Mathematics lives in its own subject, and other modules need it from there.
- Every computer science module has at least one practical lesson.
- Ubuntu LTS, because it is the default in WSL2 and also runs on ARM.
- Every topic and every module has an id, which is only used internally. That of a
  module starts with its topic, such as `cs-base-intro`.

### Suggested, not decided

- C only for reading, because Linux and most libraries are described in it. No
  Go or Zig, they add few ideas beyond Rust and C.
- Languages and ideas are separate modules. An idea is taught in a language that
  the reader already knows.

### Open questions

1. Do we want a functional language, such as Haskell, or is Rust enough?
2. Do we want object-oriented programming at all? If so, is Python enough for it?
3. Which processor do we teach assembly for? Most PCs are x86, but Linux on newer
   Macs runs on ARM.
4. What about readers who already use another Linux distribution?
5. What do we use for GPU computing? CUDA is what most people use, but only runs
   on Nvidia cards, so not on Macs. WebGPU runs on almost any computer, even
   within a lesson, but has fewer features.

### How to read the modules

Each says which modules it needs, what it is for, what it teaches, and what
readers do in its practical part. The points are a first idea, not a list of
lessons. Apart from a few lessons, everything on the site today is only a
placeholder.

## Foundations (cs-base)

### Introduction to computer science (cs-base-intro)

What it is about, why it is interesting, and which questions it answers. Works
in the browser.

- What computer science is, beyond programming
- One small question from each topic, such as how a map finds the shortest way
- What a computer does, from a key press to the screen
- How the modules and courses fit together

### Setting up Linux (cs-base-linux)

A working Linux on any computer, with an editor and Rust.

- What an operating system and a distribution are
- What a virtual machine is
- WSL2 on Windows, UTM on macOS, nothing to do on Linux
- Installing software with the package manager
- An editor, and Rust
- Practical: compile and run a first program, without understanding it yet

### The command line (cs-base-shell)

*Needs Setting up Linux (cs-base-linux).*

Commands, files, pipes, a first script.

- Terminal and shell, commands with options and arguments, getting help
- The tree of folders, absolute and relative paths
- Creating, copying, moving and deleting files, wildcards
- Output, redirection, pipes
- Variables, quoting, `PATH`
- Practical: a first script

### Computer science and society (cs-base-society)

What software does to people, and what those who write it are responsible for.

- How we got here: a short history of computing
- Privacy, and what data says about someone
- When programs treat people unfairly
- Who owns software: licences and open source
- Technology that can be used for good and for harm
- Making decisions when there is no right answer
- How much energy computers use
- Practical: find out what a website or an app stores about you

## Programming (cs-prog)

### Introduction to programming (cs-prog-intro)

*Needs The command line (cs-base-shell).*

What a program is, and how to describe a problem with values, types and functions.
In Rust.

- What a program is, and what programming is for
- Values, their types, and names for them
- Functions, and what their types say about them
- Decisions and loops
- Types of our own: this *and* that (structs), this *or* that (enums)
- Handling every case with `match`
- Reading error messages
- Practical: a small game or tool in the terminal

### Rust (cs-prog-rust)

*Needs Introduction to programming (cs-prog-intro).*

Who owns a value, what to do when something fails, and code that works for many
types.

- Ownership and borrowing
- `String` and `&str`
- Errors with `Option` and `Result`
- Vectors and hash maps
- Traits and generics
- Recursion
- Reading and writing files
- Practical: a command-line tool

### Bash scripting (cs-prog-bash)

*Needs The command line (cs-base-shell), Introduction to programming
(cs-prog-intro).*

Conditions, loops, exit codes, and when to use something else.

- Exit codes and conditions
- Loops over files and lines
- Functions and arguments
- Common mistakes, and how to find them
- When to use Python or Rust instead
- Practical: automate a chore

### Python (cs-prog-python)

*Needs Introduction to programming (cs-prog-intro).*

A second language: what is different, and what it is good for.

- What is different from Rust: no compiler, types are checked while running
- Lists, dictionaries, comprehensions
- Packages and virtual environments
- Practical: analyse a file of data

### Functional programming (cs-prog-functional)

*Needs Rust (cs-prog-rust).*

Closures, iterators, pattern matching, avoiding state. In Rust.

- Functions as values, closures
- Iterators: `map`, `filter`, `fold`
- Values that don't change, and why that helps
- Recursion
- Practical: rewrite a program with loops

### Asynchronous programming (cs-prog-async)

*Needs Concurrency (cs-os-concurrency), Network programming
(cs-net-programming).*

How one program handles thousands of things that mostly wait, such as network
connections, without a thread for each.

- Waiting or computing: when async helps, and when threads are better
- Futures, `async` and `await`
- What a runtime does: an event loop, step by step
- Doing several things at once, timeouts and cancelling
- Common mistakes: blocking the runtime, holding a lock while waiting
- Practical: the chat again, now for thousands of people

### Programs with an interface (cs-prog-interfaces)

*Needs Rust (cs-prog-rust).*

Most programs that people use wait for a click or a key, and then react.

- Events, and code that reacts to them
- State, and keeping the screen in step with it
- Buttons, fields and layout
- Staying responsive during slow work
- Practical: a small app with a window

### Object-oriented programming (cs-prog-objects)

*Needs Python (cs-prog-python).*

Classes and inheritance, and when they help. Optional, in Python.

- Objects and classes
- Inheritance, and why many avoid it
- Interfaces, compared with traits
- Practical: the same program with and without classes

### Reading C (cs-prog-c)

*Needs Rust (cs-prog-rust), Pointers (cs-arch-pointers).*

Enough to read manuals, headers and small programs.

- Types, functions, headers
- Pointers and arrays
- Strings that end with a zero
- What Rust checks and C doesn't
- Practical: read a manual page and use its function from Rust

### Building an interpreter (cs-prog-interpreter)

*Needs Rust (cs-prog-rust), Lists, trees and hash tables (cs-alg-structures).*

From text to a tree to a result, for a small language of our own.

- From text to tokens
- From tokens to a tree
- Working out the result
- Variables and functions of our own language
- Bytecode and just-in-time compilation
- Practical: a small language that can run programs

### Building a compiler (cs-prog-compiler)

*Needs Building an interpreter (cs-prog-interpreter), Reading assembly
(cs-arch-assembly).*

Types, generating machine code, simple optimisations.

- Checking types
- A simpler form in between
- Generating machine code
- Where variables go: registers and the stack
- Simple optimisations
- Practical: compile our own language

## Algorithms and theory (cs-alg)

### Cost of an algorithm (cs-alg-cost)

*Needs Rust (cs-prog-rust).*

How work grows with the input, by measuring and by counting.

- Measuring a program
- Counting steps
- Big O notation, and what it hides
- Best, worst and average case
- Practical: find out why a program is slow

### Lists, trees and hash tables (cs-alg-structures)

*Needs Cost of an algorithm (cs-alg-cost).*

How they work, what they cost, and which to choose.

- Growing arrays and linked lists
- Stacks and queues
- Search trees
- Hash tables
- Heaps and priority queues
- Practical: write a hash table

### Sorting and searching (cs-alg-sorting)

*Needs Cost of an algorithm (cs-alg-cost).*

Classic algorithms, and recursion.

- Binary search
- Simple sorting, and why it is slow
- Merge sort and quicksort
- Divide and conquer
- Practical: compare them on real data

### Designing algorithms (cs-alg-design)

*Needs Sorting and searching (cs-alg-sorting).*

Ways to approach a problem for which there is no ready-made algorithm.

- Trying everything, and backtracking
- Greedy algorithms, and when they fail
- Dynamic programming
- Good enough answers
- Invariants: showing that a loop is right
- Practical: solve the same problem in three ways

### Graph algorithms (cs-alg-graphs)

*Needs Lists, trees and hash tables (cs-alg-structures), Graphs (math-graphs).*

Shortest paths, and problems that are graphs in disguise.

- Storing a graph
- Breadth-first and depth-first search
- Shortest paths with Dijkstra's algorithm
- Order of dependencies
- Minimum spanning trees
- Practical: find the way on a map

### Automata and languages (cs-alg-automata)

*Needs Introduction to programming (cs-prog-intro).*

State machines, regular expressions, grammars.

- State machines
- Regular expressions
- Grammars
- What each of them can't describe
- Practical: write a small regular expression engine

### Limits of computers (cs-alg-limits)

*Needs Automata and languages (cs-alg-automata), Cost of an algorithm
(cs-alg-cost).*

What can't be computed, and what takes too long.

- Turing machines
- The halting problem
- P and NP
- What to do about problems that are too hard
- Practical: solve a hard puzzle with a solver

## Computers (cs-arch)

### Binary and hexadecimal (cs-arch-binary)

Bits, bytes, masks.

- Bits and bytes
- Hexadecimal
- Masks and flags
- Practical: read a file byte by byte

### Numbers and text (cs-arch-numbers)

*Needs Binary and hexadecimal (cs-arch-binary).*

Negative numbers, floating point, Unicode.

- Two's complement
- Overflow
- Floating point, and why 0.1 + 0.2 isn't 0.3
- Unicode and UTF-8
- Detecting and correcting errors
- Practical: decode UTF-8

### The processor (cs-arch-processor)

*Needs Binary and hexadecimal (cs-arch-binary).*

Fetch, decode, execute, pipelines.

- Registers and instructions
- Fetch, decode, execute
- Pipelines
- Branch prediction
- Practical: write a small simulator

### Pointers (cs-arch-pointers)

*Needs Rust (cs-prog-rust), Binary and hexadecimal (cs-arch-binary).*

Memory as numbered bytes, and addresses in it.

- Memory as numbered bytes
- Addresses and references
- Arrays and slices
- What goes wrong without Rust's rules
- Practical: look at the memory of a program with a debugger

### Stack and heap (cs-arch-memory)

*Needs Pointers (cs-arch-pointers).*

Where a program keeps its data.

- Function calls and stack frames
- The heap
- Who frees memory: ownership, garbage collection, or the programmer
- Practical: write a small allocator

### Reading assembly (cs-arch-assembly)

*Needs The processor (cs-arch-processor), Pointers (cs-arch-pointers).*

What the compiler makes of a function.

- Registers and instructions of a real processor
- Decisions and loops
- Function calls
- Practical: step through a program

### Caches (cs-arch-caches)

*Needs The processor (cs-arch-processor), Stack and heap (cs-arch-memory).*

Why some programs are much faster than others.

- The memory hierarchy
- Cache lines, and how a cache finds data
- Why the order of loops matters
- Practical: measure your caches

### Making programs fast (cs-arch-performance)

*Needs Cost of an algorithm (cs-alg-cost), Caches (cs-arch-caches), Concurrency
(cs-os-concurrency).*

How to find out what makes a program slow, and what can be done about it.

- Latency and throughput, and how long common things take
- Measuring properly, and benchmarks that mislead
- Finding the slow part with a profiler
- Using several cores, and why that has limits
- Working on several values at once (SIMD)
- Practical: make a slow program ten times faster

### GPU computing (cs-arch-gpu)

*Needs Rust (cs-prog-rust), Caches (cs-arch-caches).*

Thousands of threads, and how to keep them fed with data.

- Why a GPU is fast, and at what
- Threads in groups
- Moving data to the GPU and back
- Shared memory
- Practical: speed up a program from another module

## Operating systems (cs-os)

### Files and processes (cs-os-processes)

*Needs The command line (cs-base-shell).*

What a process is, how one starts another.

- What a process is
- Fork and exec
- File descriptors, and what a pipe really is
- Permissions
- Signals
- Practical: write a small shell

### System calls (cs-os-syscalls)

*Needs Files and processes (cs-os-processes), Reading C (cs-prog-c).*

How a program asks the kernel for something.

- User mode and kernel mode
- Crossing into the kernel
- What the standard library does for us
- Practical: trace a program

### Virtual memory (cs-os-virtual-memory)

*Needs Pointers (cs-arch-pointers), Files and processes (cs-os-processes).*

Why each process has its own memory.

- Translating addresses
- Page tables
- The TLB
- What it makes possible: sharing, swapping, protection
- Practical: explore the memory of a process

### Concurrency (cs-os-concurrency)

*Needs Rust (cs-prog-rust), Files and processes (cs-os-processes).*

Threads, locks, channels, and what goes wrong.

- Threads
- Data races, and how Rust prevents them
- Locks and deadlocks
- Channels
- Practical: a program that uses all cores

### Scheduling (cs-os-scheduling)

*Needs Files and processes (cs-os-processes), The processor (cs-arch-processor).*

How hundreds of programs share a few processor cores.

- Switching between processes
- Interrupts and timers
- Who is next: common strategies, and what is fair
- Priorities, and what goes wrong with them
- Practical: simulate a scheduler, and compare strategies

### File systems (cs-os-files)

*Needs Files and processes (cs-os-processes), Rust (cs-prog-rust), Binary and
hexadecimal (cs-arch-binary).*

How a disk full of numbered blocks turns into files and folders.

- Disks, blocks and drivers
- Where a file is stored: inodes and folders
- What happens when the power fails
- Files that aren't on a disk, such as those in `/proc`
- Practical: read the files from a disk image

### From source to program (cs-os-building)

*Needs Rust (cs-prog-rust).*

Compiling, linking, build tools.

- The stages of a build
- Object files and symbols
- Static linking
- What a build tool does
- Practical: build a program by hand

### Dynamic linking (cs-os-linking)

*Needs From source to program (cs-os-building), Virtual memory
(cs-os-virtual-memory).*

How programs share libraries.

- Shared libraries
- Relocations and the GOT
- How a program starts
- Practical: replace a function of a running program

### Isolation (cs-os-isolation)

*Needs Files and processes (cs-os-processes).*

How the kernel gives a program a system of its own, and limits what it can do
there.

- Users and permissions, and what they don't protect
- Namespaces: what a process can see
- Control groups: what it may use
- Capabilities, and filters for system calls
- How this differs from a virtual machine
- Practical: build a container by hand

## Networks (cs-net)

### How networks work (cs-net-basics)

*Needs Binary and hexadecimal (cs-arch-binary), The command line
(cs-base-shell).*

Packets, addresses, TCP, names.

- Packets and layers
- Addresses and routing
- TCP and UDP
- Names and DNS
- Practical: watch your own traffic

### Network programming (cs-net-programming)

*Needs How networks work (cs-net-basics), Rust (cs-prog-rust).*

Write programs that talk to each other, in a language that you design.

- Sockets: a connection as a program sees it
- Client and server
- Designing a protocol: where does a message end?
- Turning data into bytes, and back
- Slow, broken and hostile connections
- Practical: a chat for several people

### Distributed systems (cs-net-distributed)

*Needs Network programming (cs-net-programming), Concurrency
(cs-os-concurrency).*

What changes when parts can fail.

- What can fail, and how you notice
- Time and order
- Copies of data
- Consensus
- Practical: a key-value store on several computers

## Web (cs-web)

### Web pages (cs-web-pages)

*Needs The command line (cs-base-shell).*

Write a page that anyone can open in a browser, and see each change at once.

- HTML: what the parts of a page mean
- CSS: how it looks, and which rule wins
- Layout, from large screens to phones
- Images, fonts and colours
- Pages that everyone can use
- Practical: a page about something you like

### How the web works (cs-web-http)

*Needs How networks work (cs-net-basics), Rust (cs-prog-rust).*

What happens between a click on a link and the new page.

- HTTP requests and responses
- What a server does
- Cookies and logging in
- What a browser does with a page
- Caches, and why a site is fast far away too
- Practical: write a web server

### JavaScript (cs-web-javascript)

*Needs Web pages (cs-web-pages), Introduction to programming (cs-prog-intro).*

The language that every browser speaks, and how it brings a page to life.

- What is different from Rust
- Reading and changing a page
- Events, and code that waits
- Loading data without a new page
- TypeScript, and why large projects want types
- Practical: a small game in the browser

### Web applications (cs-web-apps)

*Needs JavaScript (cs-web-javascript), How the web works (cs-web-http),
Databases (cs-db-basics).*

Programs that run in the browser and on a server at the same time.

- Pages made on the server, in the browser, or both
- An interface between the two (API)
- Forms, and why the server checks everything again
- Accounts and sessions
- What frameworks do for you
- Rust in the browser, with WebAssembly
- Practical: an app with accounts

## Databases (cs-db)

### Databases (cs-db-basics)

*Needs Introduction to programming (cs-prog-intro).*

Tables, SQL, indexes, transactions.

- Tables and relations
- SQL
- Designing tables, and normal forms
- Indexes, and why they are fast
- Transactions
- Databases without tables
- Practical: a program that stores its data in SQLite

### How databases work (cs-db-internals)

*Needs Databases (cs-db-basics), Lists, trees and hash tables
(cs-alg-structures).*

What happens between a query and the disk, and why nothing is lost when the
power fails.

- Tables as pages on a disk
- B-trees, and what an index really is
- Surviving a crash with a log
- Several transactions at once
- How a query is planned
- Practical: build a small database

## Linux and cloud (cs-ops)

`cs-os` explains how an operating system works, and this is about running one.

### Linux administration (cs-ops-linux)

*Needs Files and processes (cs-os-processes).*

Look after a Linux system, and find out what is wrong when it misbehaves.

- Users, groups and permissions
- Installing and updating software
- Services, and starting them with systemd
- Reading logs
- Working on another computer with SSH
- Disks, and what to do when one is full
- Practical: set up a server in a virtual machine

### Containers (cs-ops-containers)

*Needs Isolation (cs-os-isolation).*

Pack a program with everything it needs, so that it runs the same everywhere.

- What a container is made of
- Images and their layers
- Writing a Containerfile
- Networks and storage
- Several containers that belong together
- Practical: pack a program of your own with Podman

### Running a service (cs-ops-services)

*Needs Linux administration (cs-ops-linux), Containers (cs-ops-containers), How
the web works (cs-web-http).*

Put a program online, and keep it running while you sleep.

- Renting a server, and what to do first
- Domains and certificates
- Updating without an interruption
- Logs and measurements, and noticing that something is wrong
- Backups, and trying to restore them
- Practical: put a program online

### Cloud computing (cs-ops-cloud)

*Needs Running a service (cs-ops-services).*

Other people's computers: what you can rent, what it costs, and how to describe
it in files.

- What providers rent out, from machines to single functions
- What it costs, and what ties you to one provider
- More readers, more servers: scaling and sharing the load
- Infrastructure as code
- What Kubernetes is for, and when you don't need it
- Practical: describe a whole setup in files, on your own computer

## Security (cs-sec)

### Cryptography basics (cs-sec-crypto)

*Needs Binary and hexadecimal (cs-arch-binary).*

Keys, hashes, encryption.

- Secrets and keys
- Hash functions
- Encrypting and authenticating
- Randomness
- Storing passwords
- Practical: encrypt a file with a good library

### Public-key cryptography (cs-sec-public-key)

*Needs Cryptography basics (cs-sec-crypto), Modular arithmetic
(math-modular-arithmetic).*

Agreeing on keys, signatures.

- Agreeing on a key
- RSA and elliptic curves
- Signatures
- Certificates and TLS
- Practical: inspect a secure connection

### Common vulnerabilities (cs-sec-vulnerabilities)

*Needs Stack and heap (cs-arch-memory), Reading C (cs-prog-c).*

Buffer overflows, untrusted input.

- Buffer overflows
- Injection
- How to think about attackers
- Practical: find and fix a vulnerability

### Network and web security (cs-sec-web)

*Needs How the web works (cs-web-http), Cryptography basics (cs-sec-crypto), Databases
(cs-db-basics).*

How websites and networks are attacked, and how to protect your own.

- Thinking through who could attack what
- SQL injection
- Attacks through the browser: cross-site scripting and forged requests
- Logging in: passwords, sessions, second factors
- Access rights, and how they are forgotten
- Overloading a server
- Listening to a network, and firewalls
- Practical: attack a small website made for that, then repair it

### Post-quantum cryptography (cs-sec-post-quantum)

*Needs Public-key cryptography (cs-sec-public-key), Matrices (math-matrices).*

What quantum computers would break, and what replaces it.

- What a quantum computer is good at, and what not
- Shor's and Grover's algorithms, only the idea
- Lattices, and learning with errors
- ML-KEM and ML-DSA
- Why to switch before there are quantum computers
- Practical: a toy version of a lattice scheme

## Software engineering (cs-swe)

### Version control (cs-swe-vcs)

*Needs The command line (cs-base-shell).*

Keep a history of your work, go back when something breaks, and keep a copy
elsewhere.

- Why keep a history, and what a commit is
- Seeing what changed, and going back
- Branches and merging, and resolving a conflict
- Local and remote copies
- Practical: create a GitHub account, make some commits and push them

Foundations lists it too, since beginners can take it right after the command line.

### Git in depth (cs-swe-git)

*Needs Version control (cs-swe-vcs).*

How Git works inside, so that you can clean up a history and get out of any
trouble.

- What Git stores: blobs, trees, commits and references
- The staging area
- Merge or rebase, and cleaning up a history
- Getting lost work back with the reflog
- Finding the commit that broke something with bisect
- Signing commits
- Practical: build a commit by hand, without `git commit`

### Code hosting (cs-swe-hosting)

*Needs Version control (cs-swe-vcs).*

Work on a project with people you have never met, on GitHub and services like it.

- What a hosting service adds to Git
- Issues, forks and pull requests
- Reviewing changes
- Checking every change automatically (CI)
- Releases, and protecting branches
- How GitLab and others differ
- Practical: contribute to a project

### Software testing (cs-swe-testing)

*Needs Rust (cs-prog-rust).*

How to know that a program works, and that it still does after the next change.

- What makes a good test, and testing code that is hard to test
- Unit tests and integration tests
- Tests first, or later
- Property testing: from examples to rules, and shrinking a failure
- Fuzzing: finding inputs that nobody thought of
- Coverage: what the tests never run, and why 100% proves little
- Mutation testing: would the tests notice a mistake?
- What tools find without running the program
- Practical: test an existing program, and find a bug nobody thought of

### Debugging (cs-swe-debugging)

*Needs Rust (cs-prog-rust).*

A method for finding mistakes, instead of changing things until it works.

- Reading error messages and backtraces
- Reproducing a problem, and making it smaller
- Guessing, checking, and ruling things out
- Using a debugger
- Logging
- Practical: find the mistakes in a broken program

### Software architecture (cs-swe-architecture)

*Needs Rust (cs-prog-rust).*

Dividing a program into parts.

- Modules and interfaces
- Dependencies
- Changing a design later
- When to break the rules
- Design patterns, and when they get in the way
- Practical: restructure a program

### Building software together (cs-swe-teams)

*Needs Code hosting (cs-swe-hosting), Software testing (cs-swe-testing),
Software architecture (cs-swe-architecture).*

How several people work on one program without getting in each other's way.

- Finding out what is needed
- Dividing up the work
- Giving and taking a good review
- Refactoring, and dealing with old code
- Writing documentation
- Practical: plan and build a small project, best with others

### Software licensing (cs-swe-licensing)

*Needs Introduction to programming (cs-prog-intro).*

What you may do with other people's code, and what others may do with yours.

- Copyright: why code without a licence isn't free to use
- Permissive licences, such as MIT and Apache
- Copyleft: the GPL and its relatives, and what they ask in return
- Which licences go together, and which don't
- Licences for texts, pictures and data
- Choosing one for your own project
- Practical: find the licences of everything that a program uses

### Designing for people (cs-swe-design)

*Needs Programs with an interface (cs-prog-interfaces).*

Programs are often hard to use because nobody watched someone use them.

- Finding out what people need
- Sketches and prototypes
- Watching people try it
- Accessibility: programs that everyone can use
- Practical: test an app with somebody, and improve it

### Programming with AI (cs-swe-ai)

*Needs Software testing (cs-swe-testing), Debugging (cs-swe-debugging),
Software architecture (cs-swe-architecture).*

AI can write code quickly, but someone still has to know whether it is right. This
comes late, so that readers can judge that themselves.

- What these tools are good at, and what not
- Describing a task well
- Reading and checking code that you didn't write
- Tests as a safety net
- Licences, secrets and private data
- Learning with AI, without letting it do the thinking
- Practical: build a feature with AI, and find what it got wrong

## Visual computing (cs-vc)

### Images and colour (cs-vc-images)

*Needs Rust (cs-prog-rust), Binary and hexadecimal (cs-arch-binary).*

Pixels, colour, image files.

- Pixels
- Colour and light
- Why brightness isn't linear
- Compression
- Practical: write an image file

### Ray tracing (cs-vc-ray-tracing)

*Needs Images and colour (cs-vc-images), Vectors (math-vectors).*

Following light through a scene.

- Rays and spheres
- Light and shadow
- Reflection
- Practical: write a ray tracer

### Rasterisation (cs-vc-rasterisation)

*Needs Images and colour (cs-vc-images), Matrices (math-matrices).*

Drawing triangles.

- From 3D to the screen
- Filling triangles
- Depth
- Practical: write a small renderer

### Shaders (cs-vc-shaders)

*Needs Rasterisation (cs-vc-rasterisation).*

Drawing with the GPU. Today called "Programming the GPU".

- The stages of drawing on a GPU
- Vertex and fragment shaders
- Textures and light
- Practical: an animated scene

## Artificial intelligence (cs-ai)

### Search and games (cs-ai-search)

*Needs Graph algorithms (cs-alg-graphs).*

Finding a good move by looking ahead.

- Problems as states and moves
- Looking ahead with minimax
- Leaving out what can't matter
- Good guesses with heuristics
- Planning several steps to a goal
- Practical: a program that plays a game

### Learning from data (cs-ai-learning)

*Needs Python (cs-prog-python), Probability (math-probability), Statistics (math-statistics).*

Fitting a model, and noticing when it fools you.

- Fitting a line
- Training and test data
- Overfitting
- Sorting things into classes
- Bias in the data
- Learning from rewards
- Practical: predict something from real data

### Neural networks (cs-ai-neural-networks)

*Needs Learning from data (cs-ai-learning), Matrices (math-matrices),
Derivatives (math-derivatives).*

Building and training a small one from scratch.

- One neuron
- Layers
- Learning by following the slope
- Backpropagation
- Practical: recognise handwritten digits without a library

### Language models (cs-ai-language-models)

*Needs Neural networks (cs-ai-neural-networks).*

How a machine predicts text.

- Text as numbers
- Predicting the next word
- Attention
- What they can't do, and why they make things up
- Practical: train a tiny one

## From other subjects

- **Mathematics:** Logic and proofs, Boolean algebra, Modular arithmetic, Graphs,
  Vectors, Matrices and Derivatives are there. Four are missing: Sets,
  functions and proofs (math-sets), Counting (math-counting), Probability
  (math-probability) and Statistics (math-statistics). We only add what a
  computer science module uses, and plan the rest with the subject.
- **Electrical engineering:** Digital logic is there, as Logic gates (up to an
  adder) and Circuits that remember (up to registers). The next step would be a
  module that builds a small processor from them. Embedded programming would be
  the existing module Microcontrollers, with Rust instead of C.

## Courses

What readers can do in the end, and the modules in the order in which to learn
them. A course can build on another, and then doesn't repeat its modules.

### Learn to program

Use Linux from the command line, and write programs that solve your own problems.

1. Introduction to computer science (cs-base-intro)
2. Setting up Linux (cs-base-linux)
3. The command line (cs-base-shell)
4. Introduction to programming (cs-prog-intro)
5. Rust (cs-prog-rust)
6. Debugging (cs-swe-debugging)

Optional: Version control (cs-swe-vcs), Bash scripting (cs-prog-bash), Python
(cs-prog-python), Computer science and society (cs-base-society).

### How computers work

*Builds on Learn to program.*

Explain what happens between a line of code and the processor.

1. Binary and hexadecimal (cs-arch-binary)
2. Numbers and text (cs-arch-numbers)
3. The processor (cs-arch-processor)
4. Pointers (cs-arch-pointers)
5. Stack and heap (cs-arch-memory)
6. Reading assembly (cs-arch-assembly)
7. Caches (cs-arch-caches)
8. From source to program (cs-os-building)

Optional: Reading C (cs-prog-c).

### Operating systems

*Builds on How computers work.*

Explain how one computer runs hundreds of programs at once, and keeps them apart.

1. Files and processes (cs-os-processes)
2. Reading C (cs-prog-c)
3. System calls (cs-os-syscalls)
4. Virtual memory (cs-os-virtual-memory)
5. Scheduling (cs-os-scheduling)
6. File systems (cs-os-files)
7. Concurrency (cs-os-concurrency)
8. Isolation (cs-os-isolation)

Optional: Dynamic linking (cs-os-linking).

### Algorithms

*Builds on Learn to program.*

Choose data structures and algorithms, and say why they are fast enough.

1. Cost of an algorithm (cs-alg-cost)
2. Lists, trees and hash tables (cs-alg-structures)
3. Sorting and searching (cs-alg-sorting)
4. Designing algorithms (cs-alg-design)
5. Graphs (math-graphs)
6. Graph algorithms (cs-alg-graphs)

Optional: Automata and languages (cs-alg-automata), Limits of computers
(cs-alg-limits), Functional programming (cs-prog-functional), Search and games
(cs-ai-search).

### Networked programs

*Builds on Learn to program.*

Build a program that talks to others over a network and stores data.

1. Binary and hexadecimal (cs-arch-binary)
2. How networks work (cs-net-basics)
3. Network programming (cs-net-programming)
4. How the web works (cs-web-http)
5. Databases (cs-db-basics)
6. Files and processes (cs-os-processes)
7. Concurrency (cs-os-concurrency)
8. Asynchronous programming (cs-prog-async)
9. Distributed systems (cs-net-distributed)

Optional: Cryptography basics (cs-sec-crypto), Network and web security
(cs-sec-web).

### Build for the web

*Builds on Learn to program.*

Build a web application, from the first page to accounts and a database.

1. Web pages (cs-web-pages)
2. JavaScript (cs-web-javascript)
3. Binary and hexadecimal (cs-arch-binary)
4. How networks work (cs-net-basics)
5. How the web works (cs-web-http)
6. Databases (cs-db-basics)
7. Web applications (cs-web-apps)

Optional: Cryptography basics (cs-sec-crypto), Network and web security
(cs-sec-web).

### Run software in the cloud

*Builds on Networked programs.*

Put programs online, and keep them running for many people.

1. Linux administration (cs-ops-linux)
2. Isolation (cs-os-isolation)
3. Containers (cs-ops-containers)
4. Running a service (cs-ops-services)
5. Cloud computing (cs-ops-cloud)

Optional: Version control (cs-swe-vcs), Code hosting (cs-swe-hosting).

### Reliable software

*Builds on Learn to program.*

Write software that keeps working while several people change it.

1. Version control (cs-swe-vcs)
2. Software testing (cs-swe-testing)
3. Code hosting (cs-swe-hosting)
4. Software architecture (cs-swe-architecture)
5. Building software together (cs-swe-teams)

Optional: Git in depth (cs-swe-git), Software licensing (cs-swe-licensing),
Programming with AI (cs-swe-ai), Programs with an interface
(cs-prog-interfaces), Designing for people (cs-swe-design), Python
(cs-prog-python), Object-oriented programming (cs-prog-objects).

### Security foundations

*Builds on How computers work.*

Explain how systems are attacked, and protect your own.

1. Cryptography basics (cs-sec-crypto)
2. Modular arithmetic (math-modular-arithmetic)
3. Public-key cryptography (cs-sec-public-key)
4. Reading C (cs-prog-c)
5. Common vulnerabilities (cs-sec-vulnerabilities)
6. How networks work (cs-net-basics)
7. Databases (cs-db-basics)
8. How the web works (cs-web-http)
9. Network and web security (cs-sec-web)

Optional: Vectors (math-vectors), Matrices (math-matrices), Post-quantum
cryptography (cs-sec-post-quantum).

### Computer graphics from scratch

*Builds on Learn to program.*

Draw a 3D world from nothing.

1. Binary and hexadecimal (cs-arch-binary)
2. Images and colour (cs-vc-images)
3. Vectors (math-vectors)
4. Ray tracing (cs-vc-ray-tracing)
5. Matrices (math-matrices)
6. Rasterisation (cs-vc-rasterisation)

Optional: Shaders (cs-vc-shaders).

### Machine learning from scratch

*Builds on Learn to program.*

Explain how a machine learns, and train a small model.

1. Python (cs-prog-python)
2. Probability (math-probability)
3. Statistics (math-statistics)
4. Learning from data (cs-ai-learning)
5. Vectors (math-vectors)
6. Matrices (math-matrices)
7. Derivatives (math-derivatives)
8. Neural networks (cs-ai-neural-networks)
9. Language models (cs-ai-language-models)

### Build a compiler

*Builds on How computers work.*

Build a compiler for a small language of your own.

1. Cost of an algorithm (cs-alg-cost)
2. Lists, trees and hash tables (cs-alg-structures)
3. Building an interpreter (cs-prog-interpreter)
4. Building a compiler (cs-prog-compiler)

Optional: Automata and languages (cs-alg-automata).

### Fast programs

*Builds on How computers work.*

Find out why a program is slow, and use all of the hardware.

1. Cost of an algorithm (cs-alg-cost)
2. Files and processes (cs-os-processes)
3. Concurrency (cs-os-concurrency)
4. Making programs fast (cs-arch-performance)
5. GPU computing (cs-arch-gpu)

### From transistors to programs

Build up a computer from its smallest parts. In electrical engineering, planned
with that subject.

## Comparing with others

Which subjects they cover, never their content.

- [x] TU Darmstadt, B.Sc. Informatik, module handbook of 2022. All that the
  compulsory modules and core electives teach, and the titles of the free electives.
  - Possible later, as optional modules: proving programs correct, simulation and
    robotics, computer vision, distributed ledgers, and hardware description
    languages (electrical engineering).
  - Left out: formal proof calculi, the theory of semantics and scientific
    writing, because they prepare for research.
- [x] CS2023, the guidelines of ACM, IEEE and AAAI. All that they expect of every
  graduate, and the titles of the rest.
  - Possible later, as optional modules: mobile apps and games.
  - Left out: logic programming, forensics and quantum hardware.
- [ ] Open courses and textbooks, to be chosen
