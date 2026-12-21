#!/usr/bin/env python3
"""Rewrite Lean files until the shape linter (`Style/Shape.lean` in the `style` package) has nothing left it can fix.

Usage: shape.py [-j N] FILE...

Each pass elaborates a file with `lake env lean --json`, turns every `shape:` warning into an edit and applies the
edits. Edits change whitespace only, except `one name per binder`, which writes one binder per name. A file that
gains an error is restored. What is left (the tactic budget, mostly) is printed for a person.

Edits, by the warning's own words:
  - `X alone on its line at column C`: a line break before X, indented C, and one after it, indented C + 2.
  - `... at column C`: a line break before X, indented C.
  - `align ... at column C`: spaces before X, so it starts at C.
  - `a long claim starts its line` and `the relation of a long claim starts its line`: a line break before it.
  - the keyword, attributes, `by`, `variable` and `[` alone: a line break after them.
A node moved to a new column carries its own continuation lines with it. A pass skips edits inside a node another
edit moves, and the next pass, which sees the new columns, makes them.
"""

import argparse
import json
import os
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

PASSES = 16
SPACE = " \t\n"


def lint(path):
    """The shape findings and the errors in `path`: ((line, column), (line, column), message) each."""
    run = subprocess.run(["lake", "env", "lean", "--json", path], capture_output=True, text=True)
    shapes, errors = [], []
    for line in run.stdout.splitlines():
        try:
            message = json.loads(line)
        except json.JSONDecodeError:
            continue
        text = message["data"].split("\n")[0]
        start = message["pos"]
        stop = message.get("endPos") or start
        place = ((start["line"], start["column"]), (stop["line"], stop["column"]), text)
        if message["severity"] == "error":
            errors.append(place)
        elif text.startswith("shape:"):
            shapes.append(place)
    return shapes, errors


class Source:
    """A file's text, with offsets by (line, column) and the whitespace around a position."""

    def __init__(self, text):
        self.text = text
        self.starts = [0]
        for i, c in enumerate(text):
            if c == "\n":
                self.starts.append(i + 1)

    def offset(self, place):
        line, column = place
        return self.starts[line - 1] + column

    def column(self, at):
        return at - self.text.rfind("\n", 0, at) - 1

    def before(self, at):
        """The whitespace run ending at `at`."""
        start = at
        while start > 0 and self.text[start - 1] in SPACE:
            start -= 1
        return (start, at)

    def after(self, at):
        """The whitespace run starting at `at`."""
        stop = at
        while stop < len(self.text) and self.text[stop] in SPACE:
            stop += 1
        return (at, stop)

    def leads(self, at):
        """Whether only spaces and focusing dots stand before `at` on its line."""
        line = self.text[self.text.rfind("\n", 0, at) + 1 : at]
        return line.strip(" ·") == ""

    def closing(self, at):
        """The bracket that closes the one at `at`."""
        depth = 0
        for i in range(at, len(self.text)):
            c = self.text[i]
            if c in "([{⟨":
                depth += 1
            elif c in ")]}⟩":
                depth -= 1
                if depth == 0:
                    return i
        return None

    def line(self, at):
        """The text of the line holding `at`, before and after it."""
        start = self.text.rfind("\n", 0, at) + 1
        stop = self.text.find("\n", at)
        return self.text[start:at], self.text[at : len(self.text) if stop < 0 else stop]


def plan(source, findings):
    """Edits for one pass: line breaks and moves first; alignment, binder splits and blank lines once none is left."""
    leads, trails, aligns, splits, blanks, brackets, entries, glue = [], [], [], [], [], [], [], []
    for start, stop, message in findings:
        p, t = source.offset(start), source.offset(stop)
        target = re.search(r"at column (\d+)", message)
        target = int(target.group(1)) if target else None
        if "alone on its line at column" in message:
            leads.append((p, t, target))
            trails.append((t, target + 2))
        elif "keyword alone on its line" in message or "`variable` alone" in message:
            trails.append((t, 2))
        elif "attributes alone" in message:
            trails.append((t, 0))
        elif "`by` alone" in message:
            trails.append((p + 2, source.column(p)))
        elif "`[` ends its line" in message:
            brackets.append((p, target))
        elif "list entry" in message or "`]` starts" in message:
            entries.append((p, t, target))
        elif message.startswith("shape: align"):
            aligns.append((p, target))
        elif "one name per binder" in message:
            splits.append((p, t))
        elif "no blank lines" in message:
            blanks.append((p, t))
        elif target is not None:
            leads.append((p, t, target))
            if "relation of a long claim" in message:
                glue.append(t)
    moved = [(p, t) for p, t, _ in leads]

    def inside(at):
        return any(p < at < t for p, t in moved)

    leads = [(p, t, c) for p, t, c in leads if not inside(p)]
    trails = [(t, c) for t, c in trails if not inside(t)]
    if leads or trails:
        return lines(source, leads, trails, glue)
    if brackets or entries:
        return lists(source, brackets, entries)
    if aligns:
        return align(source, aligns)
    if splits:
        return split(source, splits)
    if blanks:
        return squeeze(source, blanks)
    return []


def tactic_list(source, p, close):
    """Whether the list at `p` is a tactic's (`rw [..]`, after a word) with more than three entries."""
    depth, commas = 0, 0
    for c in source.text[p + 1 : close]:
        depth += c in "([{⟨"
        depth -= c in ")]}⟩"
        commas += c == "," and depth == 0
    return commas >= 3 and source.text[:p].rstrip()[-1:].isalnum()


def join(source, p):
    """The edits that put the list opening at `p` on one line, when it fits in 120 columns and holds no `by`."""
    close = source.closing(p)
    if close is None or re.search(r"\bby\s*\n", source.text[p:close]):
        return None
    if tactic_list(source, p, close):
        return None
    edits = []
    for gap in whitespace(source, p + 1, close):
        if "\n" in source.text[gap[0] : gap[1]]:
            edge = gap[0] == p + 1 or gap[1] == close
            edits.append((gap, "" if edge else " "))
    flat = apply(source.text[p : close + 1], [((a - p, b - p), new) for (a, b), new in edits])
    before, _ = source.line(p)
    _, after = source.line(close + 1)
    if len(before) + len(flat) + len(after) > 120:
        return None
    return (p, close + 1, edits)


def lists(source, brackets, entries):
    """Lists across lines, once nothing around them moves: onto one line when it fits, else one entry per line."""
    joins, trails = [], []
    for p, target in brackets:
        joined = join(source, p)
        if joined:
            joins.append(joined)
        else:
            trails.append((p + 1, target))

    def joined(at):
        return any(p < at < t for p, t, _ in joins)

    leads = [(p, t, c) for p, t, c in entries if not joined(p)]
    return lines(source, leads, trails) + [edit for _, _, edits in joins for edit in edits]


def indented(gap, indent, source):
    breaks = max(1, source.text[gap[0] : gap[1]].count("\n"))
    return "\n" * breaks + " " * indent


def lines(source, leads, trails, glue=()):
    """Line breaks before leads and after trails; a moved node's own lines move with it. A glued node's right
    side stays on its line."""
    gaps = {}
    for t in glue:
        gap = source.after(t)
        if "\n" in source.text[gap[0] : gap[1]]:
            gaps[gap] = " "
    for t, indent in trails:
        gap = source.after(t)
        if gap[1] < len(source.text):
            gaps[gap] = indented(gap, indent, source)
    shifts = []
    for p, t, target in leads:
        gap = source.before(p)
        if gap[0] > 1 and source.text[gap[0] - 1] == ";" and source.text[gap[0] - 2] not in ";<>":
            start = gap[0] - 1
            while start > 0 and source.text[start - 1] in " \t":
                start -= 1
            gap = (start, gap[1])
        gaps[gap] = indented(gap, target, source)
        inner = [g for g in whitespace(source, p, t) if "\n" in source.text[g[0] : g[1]] and g not in gaps]
        if not inner:
            continue
        if source.leads(p):
            delta = target - source.column(p)
        else:
            least = min(source.column(g[1]) for g in inner)
            delta = target - least + (0 if source.text.startswith("by", p) else 2)
        shifts.append((inner, delta))
    for inner, delta in shifts:
        for gap in inner:
            if gap in gaps:
                continue
            text = source.text[gap[0] : gap[1]]
            head, _, tail = text.rpartition("\n")
            gaps[gap] = head + "\n" + " " * max(0, len(tail) + delta)
    return list(gaps.items())


def whitespace(source, p, t):
    """The whitespace runs strictly inside [p, t)."""
    runs = []
    for match in re.finditer(r"[ \t\n]+", source.text[p:t]):
        runs.append((p + match.start(), p + match.end()))
    return runs


def align(source, aligns):
    edits, seen = [], set()
    for p, target in aligns:
        line = source.text.rfind("\n", 0, p)
        gap = source.before(p)
        if line in seen or "\n" in source.text[gap[0] : gap[1]]:
            continue
        seen.add(line)
        width = gap[1] - gap[0] + target - source.column(p)
        edits.append((gap, " " * max(1, width)))
    return edits


def split(source, splits):
    edits = []
    for p, t in splits:
        binder = source.text[p:t]
        match = re.fullmatch(r"([(\[{⦃]+)\s*([^:]+?)\s*(:.*)", binder, re.S)
        if not match:
            continue
        opening, names, rest = match.groups()
        pieces = [opening + name + " " + rest for name in names.split()]
        edits.append(((p, t), ("\n" + " " * source.column(p)).join(pieces)))
    return edits


def squeeze(source, blanks):
    edits = []
    for p, t in blanks:
        for gap in whitespace(source, p, t):
            text = source.text[gap[0] : gap[1]]
            if text.count("\n") > 1:
                edits.append((gap, "\n" + text.rpartition("\n")[2]))
    return edits


def apply(text, edits):
    """Replace each range; of two that overlap, the wider wins."""
    kept = []
    for (start, stop), new in sorted(edits, key=lambda e: (e[0][0], -e[0][1])):
        if kept and start < kept[-1][0][1]:
            continue
        kept.append(((start, stop), new))
    for (start, stop), new in reversed(kept):
        text = text[:start] + new + text[stop:]
    return text


def fix(path):
    """Fix `path` in place; return what is left, or why it was restored."""
    original = open(path).read()
    findings, errors = lint(path)
    before = len(errors)
    text = original
    for _ in range(PASSES):
        edits = plan(Source(text), findings)
        if not edits:
            break
        text = apply(text, edits)
        open(path, "w").write(text)
        findings, errors = lint(path)
        if len(errors) > before:
            if os.environ.get("SHAPE_KEEP"):
                open(path + ".broken", "w").write(text)
            open(path, "w").write(original)
            line = errors[0]
            return f"{path}: restored, the edit broke it at {line[0][0]}:{line[0][1]}: {line[2]}"
    left = [f"{path}:{s[0]}:{s[1]}: {m}" for s, _, m in findings]
    return "\n".join(left)


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("-j", type=int, default=8)
    parser.add_argument("files", nargs="+")
    args = parser.parse_args()
    with ThreadPoolExecutor(args.j) as pool:
        for report in pool.map(fix, args.files):
            if report:
                print(report, flush=True)


if __name__ == "__main__":
    sys.exit(main())
