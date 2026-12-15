#!/usr/bin/env python3
"""mutation.py: change the model in one place at a time and see whether an example notices.

A change no example notices means one of three things: the examples of that rule
are too thin, the code decides something the text does not say, or the change
makes no difference at all. Each survivor is listed with its line in its note.

    python model/mutation.py [--vault DIR] [--only NOTE] [--jobs N] [--part K/N]

--part K/N runs every N-th of the changes, in the order they are made, starting with
the K-th; the N parts together make each change of the whole run once.

Each changed model runs in its own process with a time limit, because a changed
loop may never end. Its examples run in the order check runs them, all of them in
one process, as one may notice the change through what an earlier one left behind;
once one notices it, the ones after it do not run. Standard library only; nothing
is written to disk.
"""
import sys

sys.dont_write_bytecode = True

import ast                                   # noqa: E402
import subprocess                            # noqa: E402
from concurrent.futures import ThreadPoolExecutor    # noqa: E402
from pathlib import Path                     # noqa: E402

sys.path.insert(0, str(Path(__file__).resolve().parent))
import spec as tool                          # noqa: E402

COMPARE = {ast.Lt: ast.GtE, ast.GtE: ast.Lt, ast.Gt: ast.LtE, ast.LtE: ast.Gt, ast.Eq: ast.NotEq, ast.NotEq: ast.Eq,
           ast.In: ast.NotIn, ast.NotIn: ast.In, ast.Is: ast.IsNot, ast.IsNot: ast.Is}
ARITH = {ast.Add: ast.Sub, ast.Sub: ast.Add, ast.Mult: ast.Add}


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
    """Apply the wanted variant to the wanted node, counted in the order of the walk."""

    def __init__(self, wanted):
        self.wanted, self.count, self.done = wanted, 0, None

    def visit(self, node):
        if isinstance(node, (ast.FunctionDef, ast.ClassDef)):
            for d in node.decorator_list:                # decorators carry identifiers, not behaviour
                d._skip = True
        if getattr(node, '_skip', False):
            return node
        for text, change in variants(node):
            if self.count == self.wanted:
                self.count += 1
                self.done = (node.lineno, text)
                result = change(node)
                new = node if result is None else result
                return ast.copy_location(new, node)
            self.count += 1
        return self.generic_visit(node)


def changed_tree(note, wanted):
    change = Change(wanted)
    tree = ast.fix_missing_locations(change.visit(tool.python_tree(note)))
    return tree, change.done


def count_sites(note):
    change = Change(-1)
    change.visit(tool.python_tree(note))
    return change.count


def run_one(vault, name, wanted):
    """Exit code 0: nobody noticed. 1: the loading or an example noticed; the examples after the first that notices
    do not run."""
    model = tool.Spec(vault)
    target = model.notes[name]
    tree, done = changed_tree(target, wanted)
    original = tool.python_tree
    tool.python_tree = lambda note: tree if note is target else original(note)
    model.load()
    noticed = bool(model.problems) or any(model.run_example(n, b)[0] not in ('ok', 'no expectation') for n, b in model.examples())
    print(f'{done[0]}\t{done[1]}')
    return 1 if noticed else 0


def main(argv):
    def option(name, default):
        return argv[argv.index(name) + 1] if name in argv else default

    vault = option('--vault', 'docs')
    if '--one' in argv:
        i = argv.index('--one')
        return run_one(vault, argv[i + 1], int(argv[i + 2]))
    only = option('--only', None)
    try:
        part, parts = (int(x) for x in option('--part', '1/1').split('/'))
    except ValueError:
        part = parts = 0
    if not 1 <= part <= parts:
        print(f"--part {option('--part', '')}: give K/N with 1 <= K <= N, such as 2/4")
        return 2
    model = tool.Spec(vault).load()
    notes = [n for n in model.loaded if any(b.lang == 'python' for b in n.blocks) and only in (None, n.name)]
    every = [(n, k) for n in notes for k in range(count_sites(n))]
    jobs = every[part - 1::parts]

    def work(job):
        note, k = job
        cmd = [sys.executable, '-I', __file__, '--vault', vault, '--one', note.name, str(k)]
        try:
            out = subprocess.run(cmd, capture_output=True, text=True, timeout=30)
            where = out.stdout.strip().split('\n')[-1] if out.stdout.strip() else '?\t?'
            return note, where, 'survived' if out.returncode == 0 else 'noticed'
        except subprocess.TimeoutExpired:
            return note, '?\tdoes not end', 'noticed'

    with ThreadPoolExecutor(int(option('--jobs', '8'))) as pool:
        results = list(pool.map(work, jobs))
    alive = [(note, where) for note, where, verdict in results if verdict == 'survived']
    if parts > 1:
        print(f'Part {part} of {parts}: {len(jobs)} of the {len(every)} changes, numbers {part}, {part + parts}, {part + 2 * parts} and so on')
    print(f'Changes: {len(results)} in {len(notes)} notes, noticed: {len(results) - len(alive)}, survived: {len(alive)}')
    for note, where in alive:
        line, text = where.split('\t')
        print(f'  SURVIVED {note.path.name}:{line} {text}')
    print('Result: ' + ('NOT ok' if alive else 'ok'))
    return 1 if alive else 0


if __name__ == '__main__':
    sys.stdout.reconfigure(encoding='utf-8', errors='replace')    # a Windows console may not be UTF-8
    sys.exit(main(sys.argv))
