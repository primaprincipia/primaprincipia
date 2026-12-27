"""Reads the lesson files, so that new lessons are checked without listing them."""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MODULES = ROOT / "content" / "modules"


def lessons():
    """All written lessons as (module, lesson, language)."""
    found = []
    for path in sorted(MODULES.glob("*/*.md")):
        name, _, language = path.stem.partition(".")
        if name != "module":
            found.append((path.parent.name, name, language or "en"))
    return found


def read(lesson):
    return (MODULES / f"{lesson}.md").read_text()


def code_blocks(text, language):
    return re.findall(rf"^```{language}\n(.*?)^```", text, re.S | re.M)


def commands(console):
    """The commands of a terminal figure, each with the output it shows."""
    return re.findall(r"^\$ (.*)\n((?:(?!\$ ).*\n)*)", console, re.M)


def normal(output):
    """Lines without padding, which differs between systems."""
    lines = (re.sub(r"\s+", " ", line).strip() for line in output.splitlines())
    return [line for line in lines if line]
