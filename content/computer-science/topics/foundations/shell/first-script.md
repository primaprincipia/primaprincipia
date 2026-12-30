---
title: "Practical: a first script"
minutes: 20
introduces: [exit-status]
license: CC BY-SA 4.0
license_url: https://creativecommons.org/licenses/by-sa/4.0/
---

::: figure goal
caption: The finished tool.

```console
$ ./top-errors server.log 3
     31 no network
     24 disk full
     17 login failed
```
:::

::: figure setup
caption: Preparing a folder to work in.

```console
$ mkdir scripts
$ cd scripts
$ mv ~/Downloads/server.log .
$ wc -l server.log
400 server.log
$ head -n 4 server.log
00:02:11 info request served
00:04:37 warning slow response
00:05:20 info user logged in
00:07:45 error no network
```
:::

::: figure first
caption: top-errors, first version.

```bash
grep error server.log |
    cut -d ' ' -f 3- |
    sort |
    uniq -c |
    sort -rn
```
:::

::: figure run
caption: Running the first version.

```console
$ bash top-errors
     31 no network
     24 disk full
     19 backup finished, 0 errors
     17 login failed
     12 file not found
      9 connection timed out
      5 out of memory
      3 permission denied
      2 invalid certificate
```
:::

::: figure shebang
caption: top-errors, now saying which program runs it.

```bash
#!/usr/bin/env bash
# Show the most frequent errors in a log file.

grep error server.log |
    cut -d ' ' -f 3- |
    sort |
    uniq -c |
    sort -rn
```
:::

::: figure execute
caption: Making the script executable.

```console
$ ./top-errors
bash: ./top-errors: Permission denied
$ chmod +x top-errors
$ ./top-errors | head -n 2
     31 no network
     24 disk full
```
:::

::: figure mistake
caption: Finding out where the wrong line comes from.

```console
$ grep 'backup finished' server.log | head -n 2
04:33:41 info backup finished, 0 errors
05:07:34 info backup finished, 0 errors
```
:::

::: figure level
caption: top-errors, looking only for the level.

```bash
#!/usr/bin/env bash
# Show the most frequent errors in a log file.

grep ' error ' server.log |
    cut -d ' ' -f 3- |
    sort |
    uniq -c |
    sort -rn
```
:::

::: figure argument
caption: top-errors, for any file.

```bash
#!/usr/bin/env bash
# Show the most frequent errors in a log file.

file=$1

grep ' error ' "$file" |
    cut -d ' ' -f 3- |
    sort |
    uniq -c |
    sort -rn
```
:::

::: figure names
caption: The same script with two different files.

```console
$ ./top-errors server.log | head -n 1
     31 no network
$ cp server.log "old server.log"
$ ./top-errors "old server.log" | head -n 1
     31 no network
```
:::

::: figure count
caption: top-errors, with an optional number of lines.

```bash
#!/usr/bin/env bash
# Show the most frequent errors in a log file.

file=$1
count=${2:-5}

grep ' error ' "$file" |
    cut -d ' ' -f 3- |
    sort |
    uniq -c |
    sort -rn |
    head -n "$count"
```
:::

::: figure counts
caption: With and without the second argument.

```console
$ ./top-errors server.log 2
     31 no network
     24 disk full
$ ./top-errors server.log
     31 no network
     24 disk full
     17 login failed
     12 file not found
      9 connection timed out
```
:::

::: figure usage
caption: top-errors, complete.

```bash
#!/usr/bin/env bash
# Show the most frequent errors in a log file.

if [ $# -lt 1 ]; then
    echo "Usage: top-errors FILE [COUNT]" >&2
    exit 1
fi

file=$1
count=${2:-5}

grep ' error ' "$file" |
    cut -d ' ' -f 3- |
    sort |
    uniq -c |
    sort -rn |
    head -n "$count"
```
:::

::: figure help
caption: Running the script without arguments.

```console
$ ./top-errors
Usage: top-errors FILE [COUNT]
$ echo $?
1
```
:::

::: figure install
caption: Using the script from any folder.

```console
$ mkdir -p ~/.local/bin
$ cp top-errors ~/.local/bin
$ cd
$ top-errors scripts/server.log 1
     31 no network
```
:::

::: show goal step=1

In [the lesson about pipes](lesson:cs-base-shell/pipes), we built a command that counts the errors in a log file. It works, but it is long, and nobody wants to type it every day. In this lesson, you'll turn it into a small tool of your own.

This is a practical lesson, so do each step on your own computer. You need a terminal on Linux or macOS. On Windows, you can use the Windows Subsystem for Linux.

> Whenever you see a box like this one, it's your turn. Run the commands, and compare what you see with the figure. The spacing and the wording of error messages can differ a little.

::: show setup step=0-3

## Set up

You need some data to work with. This log file comes from a made-up server, and covers one day.

> Download [server.log](file:cs-base-shell/server.log). Then make a folder for this lesson, and move the file into it. If your browser saves downloads somewhere else, change the path in the third command.

::: show setup step=3-5

Always look at your data before you write a tool for it. There are 400 lines. Each has a time, a level and a message, separated by spaces, and there are three levels: `info`, `warning` and `error`.

::: show first

## From a command to a file

A **script** is a text file with commands in it. The shell runs them from top to bottom, as if you had typed them.

This is the pipeline from the last lesson, spread over several lines to make it easier to read. When a line ends with `|`, the shell knows that the command isn't finished, and continues with the next line. The spaces at the beginning of the lines are only there for the reader.

> Create a file named `top-errors` in your folder, with this text. Any text editor will do, but not a word processor. In the terminal, you can use `nano top-errors`: press Ctrl+O and Enter to save, and Ctrl+X to leave.

::: show run step=0-1

> Run the script with `bash top-errors`.

This starts a new shell, which reads its commands from the file instead of the keyboard. You should see nine lines. If you get an error message instead, compare your file with the previous figure, character by character. The shell is strict about spaces and quotes.

One of the nine lines looks odd. We'll come back to it soon.

::: show shebang lines=1-2

## Make it a command

You don't have to type `bash` to run `ls` or `grep`, and you don't have to for your own programs either. This takes two changes.

First, the file has to say which program should run it. That is what the first line is for. It starts with `#!`, often called a **shebang**, and here it says "find `bash`, and run this file with it".

The second line is a **comment**. It starts with `#`, and the shell ignores it, so you can use it to explain what the script does. In half a year, you will be glad that you did.

> Add these lines at the top of your file. The shebang only works on the very first line.

::: show execute step=0-3

Second, the system has to know that this file is a program. Files that you create are only data at first, and can't be run. `chmod +x` changes that, by giving the file the permission to be **executed**.

> Try to run the script before and after `chmod +x`.

Why `./top-errors`, and not just `top-errors`? If you type only a name, the shell looks for a program in a fixed list of folders, and yours isn't in that list. `./` means "in this folder". We'll get rid of it at the end.

::: show mistake step=0-1

## Find the mistake

Now for the odd line. According to our script, "backup finished, 0 errors" is among the most frequent errors. But that is good news, and not an error at all.

> Look for these lines in the log.

Their level is `info`. We asked `grep` for lines that contain "error", and these do, because "errors" contains "error". The script did exactly what we said, but not what we meant.

Mistakes like this one are easy to miss, because nothing fails. The result just isn't true. So always check if a result makes sense, especially when you see it for the first time.

::: show level lines=4-4

The level always has a space on both sides, so we can search for ` error ` with the spaces. The quotes tell the shell that the spaces belong to the text we are looking for.

> Change the line in your script, and run it again. There should be eight lines now.

This isn't perfect. A message that contains the separate word "error" would still be found, whatever its level. There are none in this log, so it is good enough for now.

::: show argument lines=4-6

## Work with any file

The script always reads `server.log`. To make it useful for other files, it should take the name as an argument, like `grep` and `cat` do.

Inside a script, `$1` is the first argument, `$2` the second, and so on. We store it in a **variable** called `file`, because a name says more than a number. There must be no spaces around the `=`. To use the variable, put a `$` in front of its name.

> Change your script like this.

::: show names step=0-3

> Run the script with `server.log`, and then with a copy that has a space in its name.

Both work, because of the quotes around `"$file"`. The shell replaces a variable with its value first, and then splits what it finds into words. Without the quotes, `old server.log` would become two words, and `grep` would look for two files, `old` and `server.log`.

Get into the habit of putting quotes around variables. It's the most common mistake in shell scripts, and you often only notice it when someone uses a file name that you didn't expect.

::: show count lines=5-12

## Choose how many

A long list isn't what we want either. `head` shortens it, and a second argument says to how many lines.

Most of the time, you don't want to think about that number. `${2:-5}` means "the second argument, or 5 if there is none". Values like this, that apply unless you say otherwise, are called **defaults**.

> Add both changes. Don't forget the `|` after `sort -rn`.

::: show counts step=0-2

> Run the script with a number, and without one.

This is the tool that we wanted. The rest of the lesson makes it pleasant to use.

::: show usage lines=4-7

## Help the person using it

What happens if you run `./top-errors` without a file name? `$1` is empty then, and `grep` complains that it can't find a file without a name. That is confusing, even if you wrote the script yourself.

It's better to check first. `$#` is the number of arguments, and `-lt` means "less than". So if there is less than one argument, the script says how to use it, and ends. The spaces inside the brackets are required.

Two details matter here. `>&2` sends the message to [standard error](concept:standard-streams), so that it doesn't end up in a file or another program with the results. And `exit 1` ends the script and reports that something went wrong.

> Add the check to your script.

::: show help step=0-2

Every program reports a number when it ends, its **exit status**. 0 means that it succeeded, and anything else means that it failed. `$?` is the status of the last command.

You rarely look at it yourself, but other programs do. With `a && b`, for example, the shell runs `b` only if `a` succeeded.

> Run the script without arguments, and look at its exit status.

::: show install step=0-4

## Use it everywhere

One thing is left: getting rid of `./`. The folders in which the shell looks for programs are in a variable called `PATH`. By convention, `~/.local/bin` is the place for your own programs.

> Copy the script there, and run it from your home folder.

If the shell can't find it, the folder isn't in your `PATH` yet. Add this line to the file `~/.bashrc`, or `~/.zshrc` on macOS, and open a new terminal: `export PATH="$HOME/.local/bin:$PATH"`

::: show usage

## What you have built

These are only 17 lines, but they have what good command-line tools have: arguments, sensible defaults, a helpful message, and an exit status. Because the script writes plain text to standard output, you can also use it in a [pipeline](concept:pipe), like any other program.

The way we got here matters just as much. We started with a command that worked, made one small change at a time, and ran it after each. When something breaks, you then know which change caused it.

For the questions below, you'll need your script and the log file.

::: quiz
How many different errors are there in `server.log`? Use your script to find out.
answer: 8
hint: By default, the script shows only five. Ask for more than there could be.
why: `./top-errors server.log 100` prints eight lines. If you got nine, your script still counts the message about backups.
see: Choose how many
:::

::: quiz
Make a copy of your script that shows warnings instead of errors. How often does the most frequent warning occur?
answer: 22
hint: Only one line has to change. The level in the log is called `warning`.
why: "slow response" occurs 22 times. If you want to go further, you could make the level another argument, instead of having two scripts.
see: Find the mistake
:::

::: quiz
In which hour did the most errors occur? Answer with the first two digits of the time.
answer: 14
hint: The hour is the first field if you split the lines at each `:`, with `cut -d : -f 1`.
why: This works: `grep ' error ' server.log | cut -d : -f 1 | sort | uniq -c | sort -rn | head -n 1`. It's the same pipeline, with a different field.
see: From a command to a file
:::

::: quiz
A Bash script contains `rm $file`, without quotes. What happens if `file` is `my notes.txt`?
- [ ] It deletes `my notes.txt`.
- [x] It tries to delete two files, `my` and `notes.txt`.
- [ ] The shell reports an error, because the name contains a space.
hint: What does the shell do after it has replaced the variable with its value?
why: The value is split at the space. If there happens to be a file called `notes.txt`, it is gone. With `rm "$file"`, the name stays in one piece.
see: Work with any file
card: shell-quote-variables
:::

::: quiz
Someone runs `top-errors > result.txt`, and forgets the name of the log file. Why is it good that the usage message goes to standard error?
- [ ] Standard error is faster than standard output.
- [x] They see the message on the screen, and it isn't mistaken for a result.
- [ ] The script would not end otherwise.
hint: Where does standard output go in this command?
why: `>` only redirects standard output. A message sent there would end up in `result.txt`, and the person would see nothing.
see: Help the person using it
card: shell-usage-stderr
:::

::: card
What is the first line of a script for, such as `#!/usr/bin/env bash`?
- [ ] It gives the file the permission to be executed.
- [x] It says which program should run the file.
- [ ] It is only a comment for the reader.
why: This line is called a shebang. The permission is a separate step, with `chmod +x`.
see: Make it a command
card: shell-shebang
:::

::: card
Which command allows you to run the file `tool` as `./tool`?
- [x] `chmod +x tool`
- [ ] `bash tool`
- [ ] `echo tool`
why: New files are only data at first. `chmod +x` gives them the permission to be executed.
see: Make it a command
card: shell-chmod
:::

::: card
What does `$#` contain in a script?
- [ ] The last argument.
- [x] The number of arguments.
- [ ] The exit status of the last command.
why: `$1` is the first argument, `$#` is how many there are, and `$?` is the exit status of the last command.
see: Help the person using it
card: shell-argument-count
:::

::: card
Which exit status means that a program succeeded?
answer: 0
why: Anything else means that it failed, and the number can say why.
see: Help the person using it
card: shell-exit-success
:::

::: card
What does `a && b` do?
- [ ] It runs `a` and `b` at the same time.
- [x] It runs `b` only if `a` succeeded.
- [ ] It sends the output of `a` to `b`.
why: `&&` looks at the exit status of `a`. It takes a pipe, `|`, to pass on the output.
see: Help the person using it
card: shell-and
:::

::: card
Which variable lists the folders in which the shell looks for programs?
- [ ] `HOME`
- [x] `PATH`
- [ ] `SHELL`
why: If a program isn't in one of these folders, you have to say where it is, as in `./tool`.
see: Use it everywhere
card: shell-path
:::
