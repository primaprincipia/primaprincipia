"""Runs the code in the lessons for real, and compares it with what they show."""

import os
import re
import shutil
import subprocess

import pytest

from content import MODULES, code_blocks, commands, normal, read

PIPES = read("cs-base-shell/pipes")
SCRIPT = read("cs-base-shell/first-script")

# Statements that the text of the pipes lesson makes, or that its quiz asks for.
PIPES_CLAIMS = [
    (r"printf 'red\nblue\nred\nred\n' | uniq | wc -l", "3"),
    (r"printf 'b\na\n' > n; sort n > n; wc -c < n", "0"),
    ("yes | head -n 3 | wc -l", "3"),
    (
        "cat app.log no 2>&1 > all; wc -l < all",
        "cat: no: No such file or directory\n6",
    ),
    ("cat app.log no > all 2>&1; wc -l < all", "7"),
    ("cat app.log | grep error | wc -l", "3"),
    ("grep error < app.log > e 2> p; wc -l < e", "3"),
    ("echo hi | tr a-z A-Z | tee c; cat c", "HI\nHI"),
]

# What the exam of the shell module says.
EXAM_CLAIMS = [
    ("grep error app.log | wc -l > count.txt", ""),
    ("grep error app.log | wc -l > count.txt; cat count.txt", "3"),
    (
        r"printf '1\n2\n3\n' > n; echo Ada >> n; wc -l < n; echo Ben > n; wc -l < n",
        "4\n1",
    ),
    (
        "cat app.log missing.log | wc -l",
        "cat: missing.log: No such file or directory\n6",
    ),
    (r"printf 'b\na\nb\n' > v; uniq v | wc -l; uniq v | sort | wc -l", "3\n3"),
    (r"printf 'b\na\nb\n' > v; sort v | uniq", "a\nb"),
    (
        r"printf 'd\nc\nd\nb\nc\na\nd\nb\n' > w; "
        "sort w | uniq -c | sort -rn | head -n 1; sort w | uniq -c | head -n 1",
        "3 d\n1 a",
    ),
    ("echo '2024-11-03 anna login' | cut -d ' ' -f 1 | cut -d '-' -f 2", "11"),
    (
        "echo 'echo hi' > backup; chmod +x backup; ./backup; "
        "backup 2>&1 | grep -o 'command not found'",
        "hi\ncommand not found",
    ),
    ("echo 'echo ${2:-10}' > show; bash show 3", "10"),
    ("echo 'exit 1' > check; chmod +x check; ./check && echo fine", ""),
    (
        r"printf '08:01 info 0 errors\n08:02 error disk full\n08:03 warning many errors\n'"
        " > l; grep -c error l; grep -c ' error ' l",
        "3\n1",
    ),
    ("""echo 'echo $#' > report; bash report "old server.log" 3""", "2"),
]


@pytest.fixture
def app_log(tmp_path):
    log = re.search(r"\$ cat app\.log\n(.*?)\$ ", PIPES, re.S)[1]
    (tmp_path / "app.log").write_text(log)
    return tmp_path


def bash(command, folder):
    result = subprocess.run(
        ["bash", "-c", command],
        cwd=folder,
        env={**os.environ, "LC_ALL": "C.UTF-8"},
        stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
        timeout=10,
    )
    return normal(result.stdout)


def test_pipes_figures(app_log):
    figures = code_blocks(PIPES, "console")
    assert figures
    for figure in figures:
        for command, output in commands(figure):
            assert bash(command, app_log) == normal(output), command


@pytest.mark.parametrize("command, output", PIPES_CLAIMS + EXAM_CLAIMS)
def test_claims(app_log, command, output):
    assert bash(command, app_log) == normal(output)


class Session:
    """One Bash session that keeps its folder, like a reader's terminal."""

    END = "@@END\n"

    def __init__(self, home):
        self.process = subprocess.Popen(
            ["bash", "--norc"],
            cwd=home,
            env={
                "HOME": str(home),
                "PATH": f"{home}/.local/bin:/usr/bin:/bin",
                "LC_ALL": "C.UTF-8",
            },
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
        )

    def run(self, command):
        # Keep the exit code, because the lesson looks at `$?`.
        self.process.stdin.write(
            f"(exit $__status)\n{command}\n__status=$?; echo; echo @@END\n"
        )
        self.process.stdin.flush()
        lines = []
        while (line := self.process.stdout.readline()) != self.END:
            assert line, f"the shell ended during: {command}"
            lines.append(line)
        # Bash names the line of a script only when it reads from one.
        return normal(re.sub(r"line \d+: ", "", "".join(lines)))

    def close(self):
        self.process.stdin.close()
        self.process.wait(timeout=10)
        self.process.stdout.close()


@pytest.fixture
def session(tmp_path):
    (tmp_path / "Downloads").mkdir()
    log = MODULES["cs-base-shell"] / "files" / "server.log"
    shutil.copy(log, tmp_path / "Downloads")
    session = Session(tmp_path)
    yield session
    session.close()


def test_first_script(session, tmp_path):
    """Works through the practical lesson from top to bottom."""
    figures = {}
    for name, body in re.findall(r"^::: figure (\S+)\n(.*?)\n:::", SCRIPT, re.S | re.M):
        language, code = re.search(r"```(\w+)\n(.*?)```", body, re.S).groups()
        figures[name] = (language, code)

    done = {}
    for name, options in re.findall(r"^::: show (\S+)(.*)$", SCRIPT, re.M):
        language, code = figures[name]
        if language == "bash":
            # The reader saves this version of the script.
            (tmp_path / "scripts" / "top-errors").write_text(code)
        elif name != "goal":  # Shown first, but only works at the end.
            last = int(re.search(r"(\d+)$", options)[1])
            for command, output in commands(code)[done.get(name, 0) : last]:
                assert session.run(command) == normal(output), command
            done[name] = max(last, done.get(name, 0))
    assert done

    session.run("cd ~/scripts")
    [(command, output)] = commands(figures["goal"][1])
    assert session.run(command) == normal(output)

    # Statements in the text and the quiz.
    exercise = re.search(r"This works: `(.*?)`", SCRIPT)[1]
    for command, output in [
        ("./top-errors server.log 100 | wc -l", "8"),
        (
            "sed 's/ error / warning /' top-errors > w; bash w server.log 1",
            "22 slow response",
        ),
        (f"{exercise} | cut -c 1-20 | awk '{{print $2}}'", "14"),
        (
            r"""sed 's/\"$file\"/$file/' top-errors > u; """
            r"""bash u 'old server.log' 2>&1 | grep -c 'old: No such'""",
            "1",
        ),
    ]:
        assert session.run(command) == [output], command


def test_translation_listing(tmp_path):
    """The C code of the translation lesson compiles and gives the shown address."""
    listing = "\n".join(code_blocks(read("cs-os-virtual-memory/translation"), "c"))
    source = tmp_path / "translation.c"
    source.write_text(
        f"""
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
static uint32_t page_table[1u << 20];
_Noreturn void page_fault(uint32_t address) {{ printf("fault %x\\n", address); exit(1); }}
{listing}
int main(void) {{
    page_table[0x80001] = 0x00042003;
    printf("0x%08X\\n", translate(0x80001234, true));
}}
"""
    )
    program = tmp_path / "translation"
    subprocess.run(
        ["cc", "-Wall", "-Wextra", "-Werror", "-o", program, source], check=True
    )
    assert subprocess.check_output([program], text=True) == "0x00042234\n"
