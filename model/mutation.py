#!/usr/bin/env python3
"""mutation.py: change the model in one place at a time and see whether an example notices.

A change no example notices means one of three things: the examples of that rule
are too thin, the code decides something the text does not say, or the change
makes no difference at all. Each survivor is listed with its line in its note.

    python model/mutation.py [--vault DIR] [--only NOTE] [--jobs N] [--part K/N] [--least S]

--part K/N runs every N-th of the changes, in the order they are made, starting with
the K-th; the N parts together make each change of the whole run once.

Each changed model runs in its own process with a time limit, because a changed
loop may never end: TIMES times as long as the unchanged model took to load and run
all examples at the start of the same run, and at least --least seconds, LEAST if it
is not given (ADR-0101). A change that runs into it counts as noticed, and the report
says how many did. Standard library only; nothing is written to disk.

First the unchanged model runs once and notes, for each line of a note, the first
example of each chapter that reaches it (ADR-0081). A change then runs the examples
from the first example of the chapter where they first reach the statement around
it: the examples before run none of the changed code, and all after it run, as one
of them may notice the change through what an earlier one left behind. A chapter is
a start only if the unchanged model, run from it without the examples before, passes
every example and reaches each line first in the same examples as the run of all;
otherwise the change runs from an earlier chapter that does. All examples run where
loading reaches the statement, and a change never starts after an example that
fails unchanged. Once an example notices the change, the ones after it do not run.
That the unchanged model goes the same way from a chapter does not show that a
changed one would; ADR-0081 accepts that gap.
"""
import sys

sys.dont_write_bytecode = True

import ast                                   # noqa: E402
import json                                  # noqa: E402
import subprocess                            # noqa: E402
import time                                  # noqa: E402
from concurrent.futures import ThreadPoolExecutor    # noqa: E402
from pathlib import Path                     # noqa: E402

sys.path.insert(0, str(Path(__file__).resolve().parent))
import spec as tool                          # noqa: E402

COMPARE = {ast.Lt: ast.GtE, ast.GtE: ast.Lt, ast.Gt: ast.LtE, ast.LtE: ast.Gt, ast.Eq: ast.NotEq, ast.NotEq: ast.Eq,
           ast.In: ast.NotIn, ast.NotIn: ast.In, ast.Is: ast.IsNot, ast.IsNot: ast.Is}
ARITH = {ast.Add: ast.Sub, ast.Sub: ast.Add, ast.Mult: ast.Add}
PASS = ('ok', 'no expectation')
TIMES = 4                                    # a change may run this many times as long as the unchanged model (ADR-0101)
LEAST = 30                                   # and at least this many seconds


def variants(node):
    """What can be changed at this node: (description, function that changes it in place or returns a new node)."""
    if isinstance(node, ast.Compare) and len(node.ops) == 1 and type(node.ops[0]) in COMPARE:
        def flip(n):
            n.ops = [COMPARE[type(n.ops[0])]()]
        yield 'comparison flipped', flip
    if isinstance(node, ast.BoolOp):
        def swap(n):
            n.op = ast.Or() if isinstance(n.op, ast.And) else ast.And()
        yield 'and/or swapped', swap
    if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.Not):
        yield 'not removed', lambda n: n.operand
    if isinstance(node, (ast.If, ast.While, ast.IfExp)) and not isinstance(node.test, (ast.Compare, ast.UnaryOp, ast.BoolOp)):
        def negate(n):
            n.test = ast.UnaryOp(ast.Not(), n.test)
        yield 'condition negated', negate
    if isinstance(node, ast.Constant) and isinstance(node.value, bool):
        def toggle(n):
            n.value = not n.value
        yield 'true/false swapped', toggle
    elif isinstance(node, ast.Constant) and isinstance(node.value, int):
        def bump(n):
            n.value += 1
        yield 'number raised by one', bump
    if isinstance(node, ast.BinOp) and type(node.op) in ARITH:
        def other(n):
            n.op = ARITH[type(n.op)]()
        yield 'arithmetic sign swapped', other
    if isinstance(node, ast.Expr) and isinstance(node.value, (ast.Call, ast.Yield)):
        yield 'statement dropped', lambda n: ast.Pass()
    if isinstance(node, (ast.Assign, ast.AugAssign)):
        targets = node.targets if isinstance(node, ast.Assign) else [node.target]
        if all(isinstance(t, (ast.Subscript, ast.Attribute)) for t in targets):
            yield 'assignment dropped', lambda n: ast.Pass()
    if isinstance(node, (ast.Continue, ast.Raise)):
        yield 'statement dropped', lambda n: ast.Pass()


class Change(ast.NodeTransformer):
    """Apply the wanted variant to the wanted node, counted in the order of the walk; note for each change the first
    and the last line of the statement around it, whose lines an example reaches before any changed code of it runs."""

    def __init__(self, wanted):
        self.wanted, self.count, self.done = wanted, 0, None
        self.spans, self.around = [], None

    def visit(self, node):
        if isinstance(node, (ast.FunctionDef, ast.ClassDef)):
            for d in node.decorator_list:                # decorators carry identifiers, not behaviour
                d._skip = True
        if getattr(node, '_skip', False):
            return node
        around = self.around
        if isinstance(node, ast.stmt):
            self.around = node
        try:
            for text, change in variants(node):
                self.spans.append((self.around.lineno, self.around.end_lineno))
                if self.count == self.wanted:
                    self.count += 1
                    self.done = (node.lineno, text)
                    result = change(node)
                    new = node if result is None else result
                    return ast.copy_location(new, node)
                self.count += 1
            return self.generic_visit(node)
        finally:
            self.around = around


def changed_tree(note, wanted):
    change = Change(wanted)
    tree = ast.fix_missing_locations(change.visit(tool.python_tree(note)))
    return tree, change.done


def spans(note):
    """For each change of the note, in the order they are counted: the lines of the statement around it."""
    change = Change(-1)
    change.visit(tool.python_tree(note))
    return change.spans


def traced(model, start=0):
    """Load the unchanged model and run its examples from the one with the number start on, in the order check runs
    them. Returns, for each line of a note that runs (as 'path:line'), the number of the first example of each chapter
    that reaches it, -1 first where loading reaches it; the number of the first example that does not pass (None if
    all do, 0 if loading reports a problem); and, for each example, the name of its chapter. Lines are noted with
    sys.monitoring where Python has it (3.12 and newer), else with a trace function (#242). The two do not mark quite
    the same lines in each chapter (a function written on one line, for one), nor do two versions of Python; a run
    compares only what one of them marked."""
    paths, firsts, now, begin, failing = {str(n.path) for n in model.notes.values()}, {}, [-1], [-1], None
    watch = getattr(sys, 'monitoring', None)

    def noted(path, number):
        if path in paths:
            seen = firsts.setdefault(f'{path}:{number}', [])
            if not seen or seen[-1] < begin[0]:
                seen.append(now[0])

    def line(code, number):
        noted(code.co_filename, number)
        return watch.DISABLE                             # once per place and chapter: each chapter starts them again

    def step(frame, event, arg):
        if event == 'line':
            noted(frame.f_code.co_filename, frame.f_lineno)
        return step

    def call(frame, event, arg):
        return step if frame.f_code.co_filename in paths else None

    if watch:
        watch.use_tool_id(watch.COVERAGE_ID, 'mutation')
    else:
        old = sys.gettrace()
    try:
        if watch:
            watch.register_callback(watch.COVERAGE_ID, watch.events.LINE, line)
            watch.set_events(watch.COVERAGE_ID, watch.events.LINE)
        else:
            sys.settrace(call)
        model.load()
        failing = 0 if model.problems else None
        examples = model.examples()
        chapters = [(note.home or note).name for note, _ in examples]
        for now[0] in range(start, len(examples)):
            if now[0] == start or chapters[now[0]] != chapters[now[0] - 1]:
                begin[0] = now[0]
                if watch:
                    watch.restart_events()
            note, b = examples[now[0]]
            if failing is None and model.run_example(note, b)[0] not in PASS:
                failing = now[0]
    finally:
        if watch:
            watch.set_events(watch.COVERAGE_ID, 0)
            watch.free_tool_id(watch.COVERAGE_ID)
        else:
            sys.settrace(old)
    return firsts, failing, chapters


def start_of(note, span, firsts, failing, total):
    """The first example that can notice a change in these lines: the first that reaches one of them, where all
    examples run in one process and an example after it may notice the change through what it left behind; the
    examples before it run none of the changed code. Every example where loading reaches one of the lines; never
    after an example that does not pass unchanged."""
    reach = min((firsts.get(f'{note.path}:{n}', [total])[0] for n in range(span[0], span[1] + 1)), default=total)
    return max(0, min(reach, total if failing is None else failing))


def from_chapter(vault, start):
    """Run the unchanged model from the example with the number start on, without the ones before it, and print where
    it goes as traced() gives it. Exit code 0 if every example from there passes, else 1."""
    firsts, failing, _ = traced(tool.Spec(vault), start)
    print(json.dumps(firsts))
    return 0 if failing is None else 1


def run_one(vault, name, wanted, start):
    """Exit code 0: nobody noticed. 1: the loading or an example from the one with the number start on noticed; the
    examples after the first that notices do not run."""
    model = tool.Spec(vault)
    target = model.notes[name]
    tree, done = changed_tree(target, wanted)
    original = tool.python_tree
    tool.python_tree = lambda note: tree if note is target else original(note)
    model.load()
    noticed = bool(model.problems) or any(model.run_example(n, b)[0] not in PASS for n, b in model.examples()[start:])
    print(f'{done[0]}\t{done[1]}')
    return 1 if noticed else 0


def main(argv):
    def option(name, default):
        return argv[argv.index(name) + 1] if name in argv else default

    vault = option('--vault', 'docs')
    if '--one' in argv:
        i = argv.index('--one')
        return run_one(vault, argv[i + 1], int(argv[i + 2]), int(argv[i + 3]))
    if '--from' in argv:
        return from_chapter(vault, int(option('--from', '0')))
    only = option('--only', None)
    try:
        part, parts = (int(x) for x in option('--part', '1/1').split('/'))
    except ValueError:
        part = parts = 0
    if not 1 <= part <= parts:
        print(f"--part {option('--part', '')}: give K/N with 1 <= K <= N, such as 2/4")
        return 2
    try:
        least = float(option('--least', str(LEAST)))
    except ValueError:
        least = -1
    if least <= 0:
        print(f"--least {option('--least', '')}: give a number of seconds above 0, such as 30")
        return 2
    model = tool.Spec(vault)
    began = time.monotonic()
    firsts, failing, chapters = traced(model)
    took = time.monotonic() - began                  # the unchanged model, loaded and run with all examples once
    limit = max(least, TIMES * took)
    total = len(chapters)
    notes = [n for n in model.loaded if any(b.lang == 'python' for b in n.blocks) and only in (None, n.name)]
    every = [(n, k, start_of(n, span, firsts, failing, total)) for n in notes for k, span in enumerate(spans(n))]
    begins = [i for i, chapter in enumerate(chapters) if i == 0 or chapter != chapters[i - 1]]

    def begin(start):                                # the first example of its chapter, or none at all
        return start if start == total else max(b for b in begins if b <= start)

    def passes(start):
        """Does the unchanged model, run from here without the examples before, pass every example and reach each line
        first in the same examples of each chapter as the run of all examples?"""
        if start == 0:
            return True
        cmd = [sys.executable, '-I', __file__, '--vault', vault, '--from', str(start)]
        try:
            out = subprocess.run(cmd, capture_output=True, text=True, timeout=limit)
        except subprocess.TimeoutExpired:
            return False
        if out.returncode != 0:
            return False
        expected = {key: kept for key, seen in firsts.items() if (kept := [i for i in seen if i < 0 or i >= start])}
        return json.loads(out.stdout) == expected

    def work(job):
        note, k, start = job
        cmd = [sys.executable, '-I', __file__, '--vault', vault, '--one', note.name, str(k), str(start)]
        try:
            out = subprocess.run(cmd, capture_output=True, text=True, timeout=limit)
            where = out.stdout.strip().split('\n')[-1] if out.stdout.strip() else '?\t?'
            return note, where, 'survived' if out.returncode == 0 else 'noticed'
        except subprocess.TimeoutExpired:
            return note, '?\tdoes not end', 'noticed'

    with ThreadPoolExecutor(int(option('--jobs', '8'))) as pool:
        points = sorted({begin(start) for _, _, start in every[part - 1::parts]} - {total})
        good = {b for b, ok in zip(points, pool.map(passes, points)) if ok} | {total}
        refused = len([b for b in points if b not in good])
        jobs = [(n, k, max(b for b in good | {0} if b <= begin(start))) for n, k, start in every[part - 1::parts]]
        results = list(pool.map(work, jobs))
    alive = [(note, where) for note, where, verdict in results if verdict == 'survived']
    endless = sum(1 for _, where, _ in results if where.endswith('\tdoes not end'))
    if parts > 1:
        print(f'Part {part} of {parts}: {len(jobs)} of the {len(every)} changes, numbers {part}, {part + parts}, {part + 2 * parts} and so on')
    print(f'Changes: {len(results)} in {len(notes)} notes, noticed: {len(results) - len(alive)}, survived: {len(alive)}')
    print(f'Examples run at most: {sum(total - start for _, _, start in jobs)} of {len(jobs) * total}; each change runs them from its chapter whose examples first reach it, until one notices')
    print(f'Chapters to start at: {len(points) - refused} of {len(points)}; the others go another way or fail without the examples before them')
    print(f'Time limit: {limit:.0f} s per change, {TIMES} times the {took:.0f} s the unchanged model took, at least {least:g}; '
          f'{endless} changes ran into it and count as noticed')
    for note, where in alive:
        line, text = where.split('\t')
        print(f'  SURVIVED {note.path.name}:{line} {text}')
    print('Result: ' + ('NOT ok' if alive else 'ok'))
    return 1 if alive else 0


if __name__ == '__main__':
    sys.stdout.reconfigure(encoding='utf-8', errors='replace')    # a Windows console may not be UTF-8
    sys.exit(main(sys.argv))
