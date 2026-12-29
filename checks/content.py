"""Reads the lesson files, so that new lessons are checked without listing them."""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CONTENT = ROOT / "content"


def modules():
    """The folder of each module, by id."""
    found = {}
    for path in sorted(CONTENT.glob("*/topics/*/*/module.md")):
        found[re.search(r"^id: (.+)$", path.read_text(), re.M)[1]] = path.parent
    return found


MODULES = modules()


def lessons():
    """All written lessons as (module/lesson, language)."""
    found = []
    for module, folder in MODULES.items():
        for path in sorted(folder.glob("*.md")):
            name, _, language = path.stem.partition(".")
            if name not in ("module", "exam"):
                found.append((f"{module}/{name}", language or "en"))
    return found


def read(lesson):
    module, name = lesson.split("/")
    return (MODULES[module] / f"{name}.md").read_text()


def code_blocks(text, language):
    return re.findall(rf"^```{language}\n(.*?)^```", text, re.S | re.M)


def commands(console):
    """The commands of a terminal figure, each with the output it shows."""
    return re.findall(r"^\$ (.*)\n((?:(?!\$ ).*\n)*)", console, re.M)


def normal(output):
    """Lines without padding, which differs between systems."""
    lines = (re.sub(r"\s+", " ", line).strip() for line in output.splitlines())
    return [line for line in lines if line]
