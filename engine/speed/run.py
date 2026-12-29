#!/usr/bin/env python3
"""Has the engine become slower? Counts what it needs for the programs of `engine/benches/programs/` (ADR-0194).

    python engine/speed/run.py [--engine FUGATOR] [--history FILE] [--commit COMMIT] [--list FILE]

It runs each program under Valgrind, once for one tick and once for more of them, and counts the instructions of the
processor and the bytes of memory that the engine asks for: for the start with the first tick, and for each tick
behind it. Both hardly differ from one run to the next, so a night can be held against the nights before it.
`--history` names the file with those, which the run writes anew with this one at its end; `--list` gets the report
as Markdown.

A program is slower where one of its counts is more than a tenth above the least of the last run and of those of the
last thirty days. That fails nothing. What fails is a run that cannot count, or that does not tell a slower program
from one that is not: each run begins with that (`probe`). Standard library only.
"""
import argparse
import datetime
import json
import os
import re
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ENGINE = Path(__file__).resolve().parent.parent
PROGRAMS = ENGINE / "benches" / "programs"

TICKS = (10, 100, 1000)    # so many behind the first one: the fewest that need a quarter of what the start does
MORE = 1.10         # what is this many times the least of the nights before is slower
DAYS = 30           # so far back a night counts
LIMIT = 900         # seconds for one program under Valgrind
FORM = 1            # of the history; another one begins it anew

# The engine computes a raster on as many threads as there are processors, four at GitHub. Valgrind lets one of them run
# at a time.
COUNTS = {
    "instructions": (["--tool=cachegrind", "--cache-sim=no", "--cachegrind-out-file=/dev/null"],
                     r"I\s+refs:\s+([\d,]+)"),
    "bytes": (["--tool=memcheck", "--leak-check=no", "--undef-value-errors=no"],
              r"total heap usage: .* ([\d,]+) bytes allocated"),
}
PARTS = ("start", "tick")

PROBE = """(sum (for-each [x (range {many})]
  (let [n (mod (+ (prev n 0) x) 1000)] n)))
"""


class Broken(Exception):
    """The run cannot say anything about the engine."""


def count(engine, program, what, ticks):
    """What the engine needs for so many ticks of the program; None where it does not come to its end in time."""
    options, found = COUNTS[what]
    command = ["valgrind", *options, str(engine), "run", str(program), "--ticks", str(ticks)]
    try:
        ran = subprocess.run(command, capture_output=True, text=True, timeout=LIMIT)
    except subprocess.TimeoutExpired:
        return None
    number = re.search(found, ran.stderr)
    lines = [line for line in ran.stdout.splitlines() if line.startswith("tick ")]
    if ran.returncode or not number or len(lines) != ticks:
        raise Broken(f"{program.name}, {what}, {ticks} ticks: ended with {ran.returncode} after {len(lines)} ticks\n"
                     f"{ran.stdout[-500:]}\n{ran.stderr[-1500:]}")
    return int(number[1].replace(",", ""))


def many(start, tick):
    """How many ticks to count. What the start needs differs a little from run to run, as the order of a hash map does,
    and a few cheap ticks would drown in that."""
    return next((ticks for ticks in TICKS if 4 * ticks * tick >= start), TICKS[-1])


def of_one(engine, program):
    """`{part: {what: number or None}}`."""
    start = {what: count(engine, program, what, 1) for what in COUNTS}

    def tick(what, ticks):
        number = count(engine, program, what, 1 + ticks)
        return None if None in (number, start[what]) else max(0, number - start[what]) // ticks

    each = {"instructions": tick("instructions", TICKS[0])}
    ticks = TICKS[0] if None in each.values() else many(start["instructions"], each["instructions"])
    if ticks != TICKS[0]:
        each["instructions"] = tick("instructions", ticks)
    return {"start": start, "tick": {**each, "bytes": tick("bytes", ticks)}}


def measured(engine, programs):
    """For each program by its name what `of_one` says."""
    with ThreadPoolExecutor(os.cpu_count()) as pool:
        numbers = pool.map(lambda program: of_one(engine, program), programs)
        return {program.stem: number for program, number in zip(programs, numbers)}


def slower(now, before):
    """What needs clearly more than in the best of the nights before: `(name, part, what, now, least, commit)`."""
    out = []
    for name, parts in now.items():
        for part in PARTS:
            for what in COUNTS:
                known = [(night["programs"][name][part][what], night["commit"]) for night in before
                         if name in night["programs"]]
                known = [of for of in known if of[0] is not None]
                number = parts[part][what]
                if known and (number is None or number > min(known)[0] * MORE):
                    out.append((name, part, what, number, *min(known)))
    return out


def probe(engine):
    """Ends the run unless it finds a program for more elements slower, and the same program once more not."""
    with tempfile.TemporaryDirectory() as folder:
        files = {}
        for name, elements in (("same", 2000), ("again", 2000), ("more", 3000)):
            files[name] = Path(folder) / f"{name}.fuga"
            files[name].write_text(PROBE.format(many=elements))
        of = measured(engine, files.values())
    night = [{"commit": "probe", "programs": {"probe": of["same"]}}]
    found = slower({"probe": of["again"]}, night)
    if found:
        raise Broken(f"the same program counts as slower: {found}")
    found = {(part, what) for _, part, what, *_ in slower({"probe": of["more"]}, night)}
    if ("tick", "instructions") not in found or ("start", "bytes") not in found:
        raise Broken(f"a program for more elements does not count as slower: {of}")
    never = {part: dict.fromkeys(COUNTS) for part in PARTS}
    if len(slower({"probe": never}, night)) != len(PARTS) * len(COUNTS):
        raise Broken("a program that does not end does not count as slower")


def nights(file, today):
    """The nights of the last thirty days and the last one, however old it is; the oldest first."""
    if file is None or not file.exists():
        return []
    held = json.loads(file.read_text())
    if held.get("form") != FORM:
        return []
    since = (today - datetime.timedelta(days=DAYS)).isoformat()
    return [night for night in held["nights"][:-1] if night["date"] >= since] + held["nights"][-1:]


def shown(number):
    if number is None:
        return "no end"
    for size, name in ((10**9, "G"), (10**6, "M"), (10**3, "k")):
        if number >= size:
            return f"{number / size:.2f} {name}"
    return str(number)


def report(now, before, found):
    """As Markdown; its first line says how many programs are slower, its second how many are since the last night."""
    names = {name for name, *_ in found}
    last = before[-1:]
    known = {(name, part, what) for name, part, what, *_ in slower(last[0]["programs"], before[:-1])} if last else set()
    new = {name for name, part, what, *_ in found if (name, part, what) not in known}
    out = [f"Slower: {len(names)}", f"New since the last run: {len(new)}", ""]
    if found:
        out += ["| Program | Part | Counted | Now | Least | More | Least at |", "| --- |" + " --- |" * 6]
        for name, part, what, number, least, commit in found:
            more = "" if number is None else f"{100 * (number / least - 1):.0f} %" if least else "all"
            out.append(f"| {name} | {part} | {what} | {shown(number)} | {shown(least)} | {more} | {commit[:10]} |")
        out.append("")
    head = [f"{part}, {what}" for part in PARTS for what in COUNTS]
    out += [f"All programs, held against {len(before)} runs before:", "",
            "| Program | " + " | ".join(head) + " |", "| --- |" + " ---: |" * len(head)]
    for name, parts in now.items():
        out.append(f"| {name} | " + " | ".join(shown(parts[part][what]) for part in PARTS for what in COUNTS) + " |")
    return "\n".join(out) + "\n"


def main():
    args = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    args.add_argument("--engine", type=Path, default=ENGINE / "target" / "release" / "fugator")
    args.add_argument("--history", type=Path)
    args.add_argument("--commit", default="here")
    args.add_argument("--list", type=Path)
    args = args.parse_args()
    today = datetime.datetime.now(datetime.timezone.utc).date()
    try:
        probe(args.engine)
        now = measured(args.engine, sorted(PROGRAMS.glob("*.fuga")))
    except (Broken, FileNotFoundError) as why:
        print(f"The run says nothing about the engine: {why}", file=sys.stderr)
        return 1
    before = nights(args.history, today)
    text = report(now, before, slower(now, before))
    print(text)
    if args.list:
        args.list.write_text(text)
    if args.history:
        night = {"date": today.isoformat(), "commit": args.commit, "programs": now}
        args.history.write_text(json.dumps({"form": FORM, "nights": [*before, night]}, indent=1) + "\n")
    print("Result: complete")
    return 0


if __name__ == "__main__":
    sys.exit(main())
