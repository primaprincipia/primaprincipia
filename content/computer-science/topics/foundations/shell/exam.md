---
title: Exam
minutes: 15
license: CC BY-SA 4.0
license_url: https://creativecommons.org/licenses/by-sa/4.0/
---

::: quiz
What appears on the screen when you run `grep error app.log | wc -l > count.txt`?
- [ ] The number of lines with errors.
- [ ] The lines with errors.
- [x] Nothing.
why: The pipe takes the lines from `grep` to `wc`, and `>` sends the number from `wc` to the file.
see: pipes
:::

::: quiz
`names.txt` has three lines. You run `echo Ada >> names.txt`, and then `echo Ben > names.txt`. How many lines does the file have now?
answer: 1
why: `>>` adds a fourth line, but then `>` replaces everything with a single one.
see: pipes
:::

::: quiz
`a.log` has six lines, and `missing.log` doesn't exist. What do you see when you run `cat a.log missing.log | wc -l`?
- [x] An error message, and the number 6.
- [ ] Only the number 7, because the error message is counted too.
- [ ] Only an error message, because the pipeline stops there.
why: The pipe only carries standard output, so the message goes straight to the screen. `wc` counts the lines that `cat` could read.
see: pipes
:::

::: quiz
`visitors.txt` has one name per line. Some names occur several times, in different places. Which command prints each name exactly once?
- [ ] `uniq visitors.txt`
- [ ] `uniq visitors.txt | sort`
- [x] `sort visitors.txt | uniq`
why: `uniq` only merges equal lines that follow each other, so they have to be sorted first.
see: pipes
:::

::: quiz
Which command prints the three most frequent lines of `words.txt`?
- [ ] `uniq -c words.txt | sort -rn | head -n 3`
- [x] `sort words.txt | uniq -c | sort -rn | head -n 3`
- [ ] `sort words.txt | uniq -c | head -n 3 | sort -rn`
why: First equal lines have to be next to each other, then they are counted, and the counts are sorted. Only then are the first three the most frequent ones.
see: pipes
:::

::: quiz
`sort big.log | head -n 1` takes a while, although it prints only one line. Why?
- [ ] `head` reads all lines before it prints the first one.
- [x] `sort` has to read all lines before it knows which one comes first.
- [ ] The programs run one after the other, and the first one saves its output to the disk.
why: The line that belongs first might be the last one in the file, so `sort` can't pass anything on before it has seen all of them.
see: pipes
:::

::: quiz
What does this command print? `echo "2024-11-03 anna login" | cut -d ' ' -f 1 | cut -d '-' -f 2`
answer: 11
why: The first `cut` keeps the date, and the second one splits that at each `-` and keeps the month.
see: pipes
:::

::: quiz
You wrote a script called `backup`. It runs with `./backup`, but `backup` alone leads to the message "command not found". Why?
- [ ] The first line of the script is missing.
- [ ] The file doesn't have the permission to be executed.
- [x] Its folder isn't one of those in `PATH`.
why: If you type only a name, the shell looks in the folders listed in `PATH`. With `./`, you say where the file is, so it doesn't have to look.
see: first-script
:::

::: quiz
A script contains the line `count=${2:-10}`. You run it with a single argument, `./show 3`. What is the value of `count`?
answer: 10
why: `3` is the first argument. There is no second one, so the default applies.
see: first-script
:::

::: quiz
The script `check` ends with `exit 1`. What happens when you run `./check && echo fine`?
- [ ] `echo` prints "fine" once the script has ended.
- [x] `echo` doesn't run.
- [ ] Both run at the same time.
why: Any exit status other than 0 means that something failed, and `&&` only continues after a success.
see: first-script
:::

::: quiz
A log has these three lines: `08:01 info 0 errors`, `08:02 error disk full` and `08:03 warning many errors`. How many of them does `grep error` find, but `grep ' error '` doesn't?
answer: 2
why: "errors" contains "error", but not with a space on both sides. Only the second line has that.
see: first-script
:::

::: quiz
You run `./report "old server.log" 3`. What is the value of `$#` in the script?
answer: 2
why: `$#` is the number of arguments. The quotes keep the name of the file in one piece.
see: first-script
:::
