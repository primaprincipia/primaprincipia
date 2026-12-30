---
title: Connecting programs
minutes: 20
introduces: [standard-streams, redirection, pipe]
license: CC BY-SA 4.0
license_url: https://creativecommons.org/licenses/by-sa/4.0/
---

::: figure files
caption: Sending output to a file, and adding to it.

```console
$ cat app.log
08:01 info started
08:02 error no network
08:05 info saved
08:07 error disk full
08:09 error no network
08:12 info stopped
$ grep error app.log > errors.txt
$ cat errors.txt
08:02 error no network
08:07 error disk full
08:09 error no network
$ echo "Checked on Monday" >> errors.txt
$ tail -n 2 errors.txt
08:09 error no network
Checked on Monday
```
:::

::: figure streams
caption: The three standard streams of a program, and what they are connected to.
widget: streams
:::

::: figure errors
caption: Error messages take a different way out than results.

```console
$ cat app.log missing.log > copy.txt
cat: missing.log: No such file or directory
$ tail -n 1 copy.txt
08:12 info stopped
$ cat app.log missing.log > copy.txt 2> problems.txt
$ cat problems.txt
cat: missing.log: No such file or directory
```
:::

::: figure pipeline
caption: Three programs running at the same time, connected by two pipes. Choose what grep looks for.
widget: pipeline
:::

::: figure build
caption: Counting how often each error occurred, one program at a time.

```console
$ grep error app.log
08:02 error no network
08:07 error disk full
08:09 error no network
$ grep error app.log | cut -d ' ' -f 3-
no network
disk full
no network
$ grep error app.log | cut -d ' ' -f 3- | sort
disk full
no network
no network
$ grep error app.log | cut -d ' ' -f 3- | sort | uniq -c
      1 disk full
      2 no network
$ grep error app.log | cut -d ' ' -f 3- | sort | uniq -c | sort -rn
      2 no network
      1 disk full
```
:::

::: figure filters
caption: Programs that are often used in pipelines.

| Program | What it does with its input |
|---|---|
| `grep word` | Keeps the lines that contain `word` |
| `head -n 5` | Keeps the first five lines |
| `tail -n 5` | Keeps the last five lines |
| `cut -d ' ' -f 2` | Keeps the second field of each line |
| `sort` | Puts the lines in order |
| `uniq` | Merges equal lines that follow each other |
| `wc -l` | Counts the lines |
| `tr a-z A-Z` | Replaces characters, here with capitals |
| `tee copy.txt` | Passes everything on, and saves a copy |
:::

::: show files step=0-1

Most command-line programs are small. `cat` prints files, `grep` finds lines, `sort` puts them in order. None of them does much alone. What makes the shell powerful is that you can connect them, and solve a problem that none of their authors had in mind.

As an example, we'll use a log file. `cat app.log` prints it: each line has a time, a level, and a message. Real logs have thousands of lines, and nobody wants to read them all. By the end of this lesson, we'll have a single command that says which errors occurred, and how often.

::: show streams step=0

## Three streams

A program usually doesn't know that it is running in a terminal. It reads from one place and writes to another, and the system decides what those places are. Every program starts with three such connections, called **standard streams**:

- **Standard input**, where it reads from. Normally your keyboard.
- **Standard output**, where its results go. Normally your screen.
- **Standard error**, where its error messages go. Normally also your screen.

Programs refer to them by number: 0, 1 and 2. Those numbers will be useful in a moment.

If you run `grep error` without naming a file, nothing seems to happen. The program isn't stuck. It is reading standard input, so it is waiting for you to type. Each line you enter that contains "error" is printed again. Press Ctrl+D on an empty line to say that there is no more input, and it ends.

::: show streams step=1

## Redirecting input and output

The shell can connect these streams to something else before it starts the program. This is called **redirection**. With `< app.log`, standard input comes from a file instead of the keyboard.

You could also write `grep error app.log`, and get the same lines. There is a difference, though. Here, `app.log` is an argument, and `grep` opens the file itself. With `<`, the shell opens it, and `grep` only sees a stream of text without knowing where it comes from.

::: show streams step=2

With `> errors.txt`, standard output goes to a file. The shell creates the file if it doesn't exist. Again, `grep` doesn't notice. It writes its results to standard output, as always.

Only the output has moved. Error messages still appear on the screen.

::: show files step=1-3

That is why the second command here prints nothing. Its output went to `errors.txt`, as `cat` then shows.

Be careful with `>`: if the file already exists, its contents are replaced, without a warning. The shell empties the file *before* the program starts. So `sort names.txt > names.txt` doesn't sort the file. By the time `sort` reads it, there is nothing left in it.

::: show files step=3-5

To keep what is there, use `>>`. It adds to the end of the file. `echo` prints its arguments, which makes it a simple way to add a line.

::: show errors step=0-2

## Errors have their own way out

Why are there two streams for output, if both end up on the screen? This example shows the reason. `cat` can join several files, but one of these doesn't exist.

The results are redirected to `copy.txt`, but the error message still reaches you. If there were only one stream, the message would have ended up in the middle of the copy, where you might not notice it, and where another program could mistake it for data.

::: show streams step=3

You can redirect errors separately, with the number of the stream: `2>` means "send stream 2 to this file". A plain `>` is short for `1>`. Now nothing goes to the screen at all.

::: show errors step=2-4

This is the example from before, with the error message in a file of its own.

If you don't want to see the messages at all, send them to `/dev/null`, a special file that discards everything written to it: `2> /dev/null`. Do that only when you know which errors to expect.

::: show streams step=4

Sometimes you do want everything in one file, for example to keep a full record of what a program printed. `2>&1` means "send stream 2 to wherever stream 1 is going now".

The word *now* matters, because the shell handles redirections from left to right. In `> all.txt 2>&1`, stream 1 goes to the file first, and stream 2 follows it. In `2>&1 > all.txt`, stream 2 is connected to the screen, where stream 1 still goes at that point. Only then is stream 1 moved to the file, and the errors stay on the screen.

::: show pipeline step=0

## Pipes

Suppose we want to know how many errors there are. We could save them to a file, and then count the lines in that file with `wc -l`. But then we have a file that we didn't need, and have to clean up.

A **pipe** skips the file. `|` connects the standard output of one program to the standard input of the next. `cat app.log | grep error | wc -l` is a pipeline of three programs. Each of them just reads its input and writes its output, and none of them knows about the others.

(`cat` isn't really needed here, because `grep` can open the file itself. It is here to make the first step visible.)

::: show pipeline step=0-3

The shell starts all three programs at the same time. As soon as `cat` has written something, `grep` can work on it, while `cat` continues with the rest.

The first line doesn't contain "error", so `grep` doesn't pass it on. The second one does, and moves on to `wc`.

::: show pipeline step=3-9

`wc -l` only counts. It can't print the result yet, because another line could always follow. When `cat` has written everything, it ends, and its end of the pipe is closed. `grep` then finds that there is no more input, finishes, and closes the next pipe. Now `wc` knows that it has seen everything, and prints the number.

The figure moves one line at a time to make this easier to follow. In practice, programs often collect their output and pass on many lines at once.

::: show pipeline step=9

## What happens in between

A pipe isn't a file on the disk. It is a small buffer in memory, managed by the operating system. On Linux, it normally holds 64 KiB.

This small size is an advantage. If the buffer is full, the program writing to it has to wait. If it is empty, the program reading from it waits. The programs adjust to each other's speed, and a pipeline can process a file far larger than your computer's memory.

It also works in the other direction. `yes` is a program that prints "y" forever, but `yes | head -n 3` ends right away. `head` stops after three lines and closes the pipe. When `yes` next tries to write to it, the system ends it, because nobody is left to read.

Note that `|` only connects standard output. Error messages don't go through the pipe. They still appear on your screen, whichever program in the pipeline they come from.

::: show build step=0-2

## Building a pipeline

Back to our question: which errors occurred, and how often? The best way to write a pipeline is one program at a time, checking the output after each.

We start with the lines that contain errors. The time and level are in the way, so `cut` removes them. It splits each line into fields. `-d ' '` says that they are separated by spaces, and `-f 3-` keeps the third field and everything after it.

::: show build step=2-4

`uniq -c` merges equal lines and counts them. But it only compares each line with the one before it, and the two "no network" lines aren't next to each other. That is why we need `sort` first. It puts equal lines together.

Unlike `grep`, `sort` can't pass anything on until it has read all of its input, because the line that belongs first might come last.

::: show build step=4-5

Finally, we sort again, this time by the counts: `-n` compares numbers instead of text, and `-r` reverses the order, so that the most frequent error comes first.

You can use `sort | uniq -c | sort -rn` whenever you want to know how often things occur: visitors on a website, words in a book, or the commands you use most.

::: show filters

## Small programs, combined

This works because all of these programs follow the same convention: read text from standard input, and write text to standard output, line by line. A program that does so is called a **filter**. Any filter can be connected to any other, including ones that you write yourself, in any language.

These are worth remembering. To find out more about one of them, read its manual, for example with `man sort`.

::: quiz
You run `grep error app.log > result.txt`, and nothing appears on the screen. What does that tell you?
- [ ] No line contains "error".
- [x] There was no error message. Any lines found are in `result.txt`.
- [ ] The command failed.
hint: Which of the streams still goes to the screen?
why: Standard output goes to the file, so only standard error could still appear on the screen. To see if anything was found, look at the file.
see: Redirecting input and output
:::

::: quiz
What is in `names.txt` after running `sort names.txt > names.txt`?
- [ ] The sorted names.
- [ ] The names in their original order.
- [x] Nothing.
hint: The shell sets up redirections before it starts the program.
why: The shell empties the file to prepare it for the output, and only then starts `sort`, which finds nothing to read.
see: Redirecting input and output
card: shell-redirect-empties
:::

::: quiz
Which command saves both the results and the error messages of `cat a.txt b.txt` in `all.txt`?
- [ ] `cat a.txt b.txt 2>&1 > all.txt`
- [x] `cat a.txt b.txt > all.txt 2>&1`
- [ ] `cat a.txt b.txt > all.txt`
hint: Redirections are handled from left to right.
why: Standard output goes to the file first. `2>&1` then sends the errors to the same place.
see: Errors have their own way out
card: shell-redirect-order
:::

::: quiz
A file has the lines `red`, `blue`, `red`, `red`, in this order. How many lines does `uniq` print if you run it on the file without sorting it first?
answer: 3
hint: `uniq` only compares each line with the one before it.
why: Only the last two lines are equal and next to each other, so the result is `red`, `blue`, `red`.
see: Building a pipeline
:::

::: quiz
Why can `grep error big.log | wc -l` process a file that is larger than your computer's memory?
- [ ] The first program saves its results to a temporary file on the disk.
- [ ] The shell splits the file into parts, and runs the programs once for each.
- [x] Both programs run at the same time, and only a small part of the data is in the pipe at any moment.
hint: What happens when the pipe is full?
why: When the pipe is full, `grep` waits until `wc` has read some of it. Neither of them needs to keep the whole file in memory.
see: What happens in between
card: shell-pipe-buffer
:::

::: card
Which number does standard error have?
answer: 2
why: Standard input is 0, standard output is 1, and standard error is 2. That is why `2>` redirects error messages.
see: Three streams
card: shell-stderr-number
:::

::: card
`notes.txt` already has some text. What does `echo hello >> notes.txt` do?
- [ ] It replaces the text with "hello".
- [x] It adds a line at the end.
- [ ] It adds a line at the beginning.
why: `>>` adds to the end of a file, while `>` replaces what is in it.
see: Redirecting input and output
card: shell-append
:::

::: card
What does `b` receive in `a | b`?
- [ ] The error messages of `a`.
- [x] The standard output of `a`.
- [ ] Both the standard output and the error messages of `a`.
why: A pipe only connects standard output. Error messages still go to the screen.
see: What happens in between
card: shell-pipe-stream
:::

::: card
Why does `sort` usually come before `uniq`?
- [ ] `uniq` ends with an error if the lines aren't in order.
- [x] `uniq` only merges equal lines that follow each other.
- [ ] The result is the same without it, but it takes longer.
why: `sort` puts equal lines next to each other, so that `uniq` can find them.
see: Building a pipeline
card: shell-sort-before-uniq
:::

::: card
Which program counts lines if you give it the option `-l`?
answer: wc
why: `wc` is short for "word count". With `-l`, it only counts lines.
see: Pipes
card: shell-wc
:::
