#!/usr/bin/env python3
"""mutation.py: change the model in one place at a time and see whether an example notices.

A change no example notices means one of three things: the examples of that rule
are too thin, the code decides something the text does not say, or the change
makes no difference at all. Each survivor is listed with its line in its note.

    python model/mutation.py [--vault DIR] [--only NOTE] [--jobs N] [--part K/N] [--least S] [--base REF]

--base REF makes only the changes the branch can touch against the git ref or folder REF (ADR-0103): every
change in a note whose Python is not the same as at REF, every change at a line that an example reaches which
reaches code that is new or changed here or that changed or went since REF, and every change at a line that an
example reached at REF which changed or went since; where there is such an example, also every change at a
line loading reaches. A function or class on the top level counts as changed as a whole; where another
statement on the top level changed, so does each function or class it names, and each line that names what it
writes into. An example that is new can only notice more, so it touches nothing. All changes are made if a file under model/ changed or if
the examples both have run in another order. The report says which and why.

--part K/N runs every N-th of the changes, in the order they are made, starting with
the K-th; the N parts together make each change of the whole run once.

Most changes are noticed in a model that is loaded only once (ADR-0140). Where loading
does not reach the statement around the change, a fork of the process that loaded the
unchanged model takes the changed code into its functions and runs the examples that
reach the statement, those of the changed note first. If one of them, run on its own,
passes unchanged and not with the change, the change is noticed; so it is if they take
TIMES times as long as unchanged, and at least --least seconds. That proves nothing
about the changes left over: each of them runs as the next paragraphs say, and only
there a change survives. Where Python cannot fork, on Windows, all run that way.

Each changed model runs in its own process with a time limit, because a changed
loop may never end: TIMES times as long as the unchanged model took to load and run
all examples at the start of the same run, and at least --least seconds, LEAST if it
is not given (ADR-0101). A change that runs into it counts as noticed, and the report
says how many did. On Linux, as at GitHub, it may also take no more than MOST bytes of
memory, because a changed loop may grow without end and take the whole machine with
it: a change that wants more counts as noticed too, and the report says how many did
(ADR-0139). Standard library only; nothing is written to disk.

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
import difflib                               # noqa: E402
import functools                             # noqa: E402
import gc                                    # noqa: E402
import hashlib                               # noqa: E402
import inspect                               # noqa: E402
import json                                  # noqa: E402
import os                                    # noqa: E402
import select                                # noqa: E402
import signal                                # noqa: E402
import subprocess                            # noqa: E402
import tempfile                              # noqa: E402
import threading                             # noqa: E402
import time                                  # noqa: E402
import types                                 # noqa: E402
from concurrent.futures import ThreadPoolExecutor    # noqa: E402
from pathlib import Path                     # noqa: E402

if sys.platform.startswith('linux'):
    import resource                          # noqa: E402
else:                                        # Windows has none, and macOS takes no such limit
    resource = None

sys.path.insert(0, str(Path(__file__).resolve().parent))
import spec as tool                          # noqa: E402

COMPARE = {ast.Lt: ast.GtE, ast.GtE: ast.Lt, ast.Gt: ast.LtE, ast.LtE: ast.Gt, ast.Eq: ast.NotEq, ast.NotEq: ast.Eq,
           ast.In: ast.NotIn, ast.NotIn: ast.In, ast.Is: ast.IsNot, ast.IsNot: ast.Is}
ARITH = {ast.Add: ast.Sub, ast.Sub: ast.Add, ast.Mult: ast.Add}
PASS = ('ok', 'no expectation')
TIMES = 4                                    # a change may run this many times as long as the unchanged model (ADR-0101)
LEAST = 30                                   # and at least this many seconds
MOST = 10**9                                 # and take this many bytes of memory (ADR-0139)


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
    all do, 0 if loading reports a problem); for each example, the name of its chapter; for each line, the numbers of
    all examples that reach it; and, for each example, the seconds it took. Lines are noted with
    sys.monitoring where Python has it (3.12 and newer), else with a trace function (#242). The two do not mark quite
    the same lines in each chapter (a function written on one line, for one), nor do two versions of Python; a run
    compares only what one of them marked."""
    paths, firsts, now, begin, failing = {str(n.path) for n in model.notes.values()}, {}, [-1], [-1], None
    reach, seconds = {}, []
    watch = getattr(sys, 'monitoring', None)

    def noted(path, number):
        if path in paths:
            seen = firsts.setdefault(f'{path}:{number}', [])
            if not seen or seen[-1] < begin[0]:
                seen.append(now[0])
            seen = reach.setdefault(f'{path}:{number}', [])
            if not seen or seen[-1] < now[0]:
                seen.append(now[0])

    def line(code, number):
        noted(code.co_filename, number)
        return watch.DISABLE                             # once per place and example: each example starts them again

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
            began = time.monotonic()
            if failing is None and model.run_example(note, b)[0] not in PASS:
                failing = now[0]
            seconds.append(time.monotonic() - began)
    finally:
        if watch:
            watch.set_events(watch.COVERAGE_ID, 0)
            watch.free_tool_id(watch.COVERAGE_ID)
        else:
            sys.settrace(old)
    return firsts, failing, chapters, reach, seconds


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
    firsts, failing, *_ = traced(tool.Spec(vault), start)
    print(json.dumps(firsts))
    return 0 if failing is None else 1


def code_lines(note):
    """The lines of the python blocks of a note, in order: (line of the note, text)."""
    return [(b.line + k, text) for b in note.blocks if b.lang == 'python' for k, text in enumerate(b.text.split('\n'))]


def key(note, b):
    """An example as the same in two vaults: its note, its kind, its attributes and its text."""
    return hashlib.sha256('\0'.join((note.name, b.lang, b.attrs, b.text)).encode('utf-8')).hexdigest()[:16]


def reached(vault):
    """Load the unchanged model and run every example, and print as JSON: the lines of code of the notes, as
    'note:line'; those that loading reaches, as a number whose bit i stands for the i-th of them; for each example,
    its key and the lines of code it reaches, as such a number (ADR-0103). Exit code 0."""
    model = tool.Spec(vault)
    names = {str(n.path): n for n in model.notes.values()}
    code = [f'{n.name}:{line}' for n in model.notes.values() for line, _ in code_lines(n)]
    bit = {where: 1 << i for i, where in enumerate(code)}
    load, each, now = [0], [], [0]
    watch = getattr(sys, 'monitoring', None)

    def noted(path, number):
        note = names.get(path)
        if note is not None:
            now[0] |= bit.get(f'{note.name}:{number}', 0)

    def line(where, number):
        noted(where.co_filename, number)
        return watch.DISABLE                             # once per place and example: each example starts them again

    def step(frame, event, arg):
        if event == 'line':
            noted(frame.f_code.co_filename, frame.f_lineno)
        return step

    def call(frame, event, arg):
        return step if frame.f_code.co_filename in names else None

    if watch:
        watch.use_tool_id(watch.COVERAGE_ID, 'mutation')
        watch.register_callback(watch.COVERAGE_ID, watch.events.LINE, line)
        watch.set_events(watch.COVERAGE_ID, watch.events.LINE)
    else:
        old = sys.gettrace()
        sys.settrace(call)
    keys = []
    try:
        model.load()
        load[0] = now[0]
        for note, b in model.examples():
            keys.append(key(note, b))
            now[0] = 0
            if watch:
                watch.restart_events()
            model.run_example(note, b)
            each.append(now[0])
    finally:
        if watch:
            watch.set_events(watch.COVERAGE_ID, 0)
            watch.free_tool_id(watch.COVERAGE_ID)
        else:
            sys.settrace(old)
    print(json.dumps({'code': code, 'load': f'{load[0]:x}', 'keys': keys, 'each': [f'{m:x}' for m in each]}))
    return 0


def statements(note):
    """The statements on the top level of the note's code: (the statement, its lines as (note, line), decorators included)."""
    lines = [n for n, _ in code_lines(note)]
    out = []
    for node in tool.python_tree(note).body:
        first = min([node.lineno] + [d.lineno for d in getattr(node, 'decorator_list', [])])
        out.append((node, {(note.name, n) for n in lines if first <= n <= node.end_lineno}))
    return out


def base_names(target):
    """The names an assignment to this target writes into: x for x, x.a, x[k] and each of a tuple."""
    while isinstance(target, (ast.Attribute, ast.Subscript, ast.Starred)):
        target = target.value
    if isinstance(target, (ast.Tuple, ast.List)):
        return set().union(*[base_names(e) for e in target.elts])
    return {target.id} if isinstance(target, ast.Name) else set()


def bound(node):
    """The names a statement on the top level binds there: a function or class, what it imports, and each name of its
    targets, also in a tuple."""
    if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
        return {node.name}
    if isinstance(node, (ast.Import, ast.ImportFrom)):
        return {(a.asname or a.name).split('.')[0] for a in node.names}
    targets = node.targets if isinstance(node, ast.Assign) else [node.target] if isinstance(node, (ast.AugAssign, ast.AnnAssign, ast.For)) else []
    return set().union(*[base_names(target) for target in targets])


def written(node):
    """The names a statement writes into: what it assigns to, and x where it calls a method of x."""
    out = set()
    for x in ast.walk(node):
        if isinstance(x, ast.Assign):
            out |= set().union(*[base_names(target) for target in x.targets])
        elif isinstance(x, (ast.AugAssign, ast.AnnAssign)):
            out |= base_names(x.target)
        elif isinstance(x, ast.Call) and isinstance(x.func, ast.Attribute):
            out |= base_names(x.func.value)
    return out


def widened(notes, lines):
    """These lines of the code of these notes, widened to what may now go otherwise: a function or class on the top
    level that one of them is in, as a whole, and for a class each line that names it; where another statement on the
    top level is among them, each function or class it names, as a whole, and each line that names a name on the top
    level it writes into."""
    tops = [(note, node, span) for note in notes for node, span in statements(note)]
    defined = {}                                         # a name may stand in more than one note: all of them
    for _, node, span in tops:
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
            defined.setdefault(node.name, set()).update(span)
    names = set().union(*[bound(node) for _, node, _ in tops])
    out, writes = set(lines), set()
    for note, node, span in tops:
        if not span & lines:
            continue
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
            out |= span
            if isinstance(node, ast.ClassDef):           # what is made from it need not run a line of it
                writes.add(node.name)
            continue
        for x in ast.walk(node):
            if isinstance(x, ast.Name) and x.id in defined:
                out |= defined[x.id]
        writes |= written(node) & names
    out |= {(note.name, x.lineno) for note in notes for x in ast.walk(tool.python_tree(note))
            if isinstance(x, ast.Name) and x.id in writes}
    return out


def touched(vault, base):
    """Which changes the branch can touch against base (ADR-0103): the names of the notes whose Python changed, the
    lines ('note:line') at which every change is touched, and why all changes are made (None if not), with a summary."""
    root = Path(vault).resolve().parent
    files, name = tool.base_tree(base, root)
    if any(rel.startswith('model/') for rel in files) and \
            {rel: content for rel, content in files.items() if rel.startswith('model/')} != \
            {p.relative_to(root).as_posix(): p.read_bytes().replace(b'\r\n', b'\n')
             for p in (root / 'model').rglob('*') if p.is_file() and '__pycache__' not in p.parts}:
        return None, None, 'a file under model/ is not the same as at the base', name
    with tempfile.TemporaryDirectory(prefix='fugator-mutation-base-') as tmp:
        for rel, content in files.items():
            if rel.startswith('docs/'):
                (Path(tmp) / rel).parent.mkdir(parents=True, exist_ok=True)
                (Path(tmp) / rel).write_bytes(content)
        (Path(tmp) / 'docs').mkdir(exist_ok=True)
        runs = []
        for where in (vault, str(Path(tmp) / 'docs')):
            out = subprocess.run([sys.executable, '-I', __file__, '--vault', where, '--reached'], capture_output=True, text=True)
            if out.returncode != 0:
                return None, None, f'the unchanged model of {where} does not run: {out.stderr.strip()[-300:]}', name
            run = json.loads(out.stdout)
            runs.append((run['code'], int(run['load'], 16), run['keys'], [int(m, 16) for m in run['each']]))
        old = tool.Spec(Path(tmp) / 'docs')
        old_notes = dict(old.notes)
    new = tool.Spec(vault)
    old_code = {n.name: code_lines(n) for n in old_notes.values()}
    new_code = {n.name: code_lines(n) for n in new.notes.values()}
    changed, removed, mapped, notes = set(), set(), {}, set()   # new or changed lines here; changed or gone at the base
    for note in sorted(set(new_code) | set(old_code)):
        a, b = old_code.get(note, []), new_code.get(note, [])
        if [text for _, text in a] != [text for _, text in b] and b:
            notes.add(note)
        matcher = difflib.SequenceMatcher(None, [text for _, text in a], [text for _, text in b], autojunk=False)
        for tag, i1, i2, j1, j2 in matcher.get_opcodes():
            if tag == 'equal':
                mapped.update({f'{note}:{a[i][0]}': f'{note}:{b[j][0]}' for i, j in zip(range(i1, i2), range(j1, j2))})
            else:
                changed |= {(note, b[j][0]) for j in range(j1, j2)}
                removed |= {(note, a[i][0]) for i in range(i1, i2)}
    changed = widened(list(new.notes.values()), changed)
    removed = widened(list(old_notes.values()), removed)
    (code, load, mine, each), (old_code_lines, _, theirs, old_each) = runs

    def mask(lines, order):                               # these lines as a number whose bit i stands for order[i]
        return sum(1 << i for i, where in enumerate(order) if where in lines)

    def lines_of(m, order):
        return {where for i, where in enumerate(order) if m >> i & 1}

    new_mask = mask({f'{n}:{line}' for n, line in changed}, code)
    old_mask = mask({f'{n}:{line}' for n, line in removed}, old_code_lines)
    def counted(keys):                                    # each key with the number of the same key before it
        seen, out = {}, []
        for k in keys:
            out.append((k, seen.get(k, 0)))
            seen[k] = seen.get(k, 0) + 1
        return out

    mine, theirs = counted(mine), counted(theirs)
    both = set(mine) & set(theirs)
    if [k for k in mine if k in both] != [k for k in theirs if k in both]:
        return None, None, 'the examples both have run in another order than at the base', name
    at = {k: j for j, k in enumerate(theirs)}
    hit = [i for i, k in enumerate(mine) if k in both and (each[i] & new_mask or old_each[at[k]] & old_mask)]
    gone = [j for j, k in enumerate(theirs) if k not in both]     # also the example as it was before it changed
    here, there = 0, 0
    for i in hit:
        here |= each[i]
    for j in gone + [at[mine[i]] for i in hit]:
        there |= old_each[j]
    lines = lines_of(here, code) | {mapped[where] for where in lines_of(there, old_code_lines) if where in mapped}
    if hit or gone:
        lines |= lines_of(load, code)                     # what loading does, every example sees
    why = (f'in {len(notes)} notes whose Python changed, at the lines that {len(hit)} examples reach which reach changed '
           f'code, and at those that {len(gone)} examples reached which changed or went')
    return notes, lines, None, (name, why)


def limited():
    """This process may take at most MOST bytes of memory from now on, on Linux; returns what lifts that again."""
    if not resource:
        return lambda: None
    most = resource.getrlimit(resource.RLIMIT_AS)[1]     # a smaller limit set from outside holds
    resource.setrlimit(resource.RLIMIT_AS, (MOST if most == resource.RLIM_INFINITY else min(MOST, most), most))
    return lambda: resource.setrlimit(resource.RLIMIT_AS, (most, most))


def noticed(model, examples):
    """The place in this list of the first example that does not pass and its detail, None if all pass; MemoryError as
    the detail if one wants too much."""
    at = 0
    try:
        for at, (note, b) in enumerate(examples):
            verdict, detail = model.run_example(note, b)
            if verdict not in PASS:
                return at, detail
    except MemoryError:
        return at, 'MemoryError'
    return None


def told(why, done):
    return '?\twants too much memory' if 'MemoryError' in (why or '') else f'{done[0]}\t{done[1]}'


def run_one(vault, name, wanted, start):
    """Load the model with the change and run the examples from the one with the number start on. Returns whether the
    loading or an example noticed, and the line that says what changed; the examples after the first that notices do
    not run. A change that wants more than MOST bytes is noticed by that, whether the model or the tool meets the
    MemoryError, and its line says so."""
    lift = limited()
    model = tool.Spec(vault)
    target = model.notes[name]
    tree, done = changed_tree(target, wanted)
    original = tool.python_tree
    tool.python_tree = lambda note: tree if note is target else original(note)
    try:
        model.load()
        why = str(model.problems) if model.problems else (noticed(model, model.examples()[start:]) or [None])[-1]
    except MemoryError:
        why = 'MemoryError'
    lift()                                           # what the change took may still be there, and the line needs room
    return why is not None, told(why, done)


def codes(code):
    """This code and all code in it."""
    yield code
    for c in code.co_consts:
        if isinstance(c, types.CodeType):
            yield from codes(c)


def put_into(functions, note, tree):
    """Give each function of the loaded model that this note made the code it has in this tree of the note. Returns
    False if it is not clear which code that is; then the model is of no use any more."""
    new, places = set(), {}
    for c in codes(compile(tree, str(note.path), 'exec', dont_inherit=True)):
        new.add(c)
        places.setdefault((c.co_firstlineno, c.co_qualname), []).append(c)
    for f in functions.get(str(note.path), ()):
        old = f.__code__
        if old in new:
            continue
        fits = places.get((old.co_firstlineno, old.co_qualname), ())
        if len(fits) != 1 or fits[0].co_freevars != old.co_freevars or (fits[0].co_flags ^ old.co_flags) & inspect.CO_GENERATOR:
            return False
        f.__code__ = fits[0]
    return True


def serve(vault):
    """Load the unchanged model once and try the changes that come on standard input, one after another, each in a
    fork of this process: a line of JSON with the note, the number of the change, the examples to run and the seconds
    they may take. Loading must not reach the statement around the change: then the model loaded with it is the
    loaded model with the changed code in its functions. Answers each with a line: what changed, if one of the
    examples, run on its own, passes in the unchanged model and not in the changed one, or if the examples do not end;
    else a dash, which decides nothing yet."""
    model = tool.Spec(vault).load()
    examples, functions, caches = model.examples(), {}, []
    for o in gc.get_objects():
        if isinstance(o, types.FunctionType):
            functions.setdefault(o.__code__.co_filename, []).append(o)
        elif isinstance(o, functools._lru_cache_wrapper):
            caches.append(o)
    gc.freeze()                                          # what the forks share stays shared

    def tried(name, wanted, numbers):
        """The number of the example that notices the change and what changed; None if none does."""
        note = model.notes[name]
        tree, done = changed_tree(note, wanted)
        if not put_into(functions, note, tree):
            return None
        for cache in caches:                             # what the unchanged code worked out does not count
            cache.cache_clear()
        lift = limited()
        seen = noticed(model, [examples[i] for i in numbers])
        lift()
        return seen and (numbers[seen[0]], told(seen[1], done))

    def forked(limit, work, *job):
        """What work gives in a fork of this process, which it may change as it likes; None if the fork ends in another
        way, 'late' if it does not end within the limit."""
        out, into = os.pipe()
        pid = os.fork()
        if pid == 0:
            try:
                os.dup2(os.open(os.devnull, os.O_WRONLY), 1)       # what a changed model prints is no answer
                os.write(into, json.dumps(work(*job)).encode('utf-8'))
            finally:
                os._exit(0)
        os.close(into)
        ready = select.select([out], [], [], limit)[0]
        text = os.read(out, 65536) if ready else b'"late"'
        os.close(out)
        if not ready:
            os.kill(pid, signal.SIGKILL)
        os.waitpid(pid, 0)
        return json.loads(text) if text else None

    alone = {}                                           # by the number of an example: does it pass unchanged, on its own?
    for line in sys.stdin:
        name, wanted, numbers, limit = json.loads(line)
        seen = forked(limit, tried, name, wanted, numbers)
        if seen == 'late':
            print('?\tdoes not end', flush=True)
            continue
        if seen:                                         # it counts if that example alone tells the two models apart
            i = seen[0]
            if i not in alone:
                alone[i] = forked(limit, lambda: noticed(model, [examples[i]]) is None) is True
            seen = alone[i] and forked(limit, tried, name, wanted, [i])
        print(seen[1] if seen and seen != 'late' else '-', flush=True)
    return 0


def main(argv):
    def option(name, default):
        return argv[argv.index(name) + 1] if name in argv else default

    vault = option('--vault', 'docs')
    if '--one' in argv:
        i = argv.index('--one')
        seen, where = run_one(vault, argv[i + 1], int(argv[i + 2]), int(argv[i + 3]))
        print(where)
        return 1 if seen else 0
    if '--serve' in argv:
        return serve(vault)
    if '--from' in argv:
        return from_chapter(vault, int(option('--from', '0')))
    if '--reached' in argv:
        return reached(vault)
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
    firsts, failing, chapters, reach, seconds = traced(model)
    took = time.monotonic() - began                  # the unchanged model, loaded and run with all examples once
    limit = max(least, TIMES * took)
    total, homes = len(chapters), [note.name for note, _ in model.examples()]
    notes = [n for n in model.loaded if any(b.lang == 'python' for b in n.blocks) and only in (None, n.name)]
    every = [(n, k, start_of(n, span, firsts, failing, total)) for n in notes for k, span in enumerate(spans(n))]
    made = f'Changes made: all {len(every)}'
    if option('--base', None):
        names, lines, full, why = touched(vault, option('--base', None))
        if full:
            made = f'Base: {why}\n{made}; {full}'
        else:
            spanned = {(n.name, k): span for n in notes for k, span in enumerate(spans(n))}
            kept = [(n, k, s) for n, k, s in every if n.name in names or any(
                f'{n.name}:{line}' in lines for line in range(spanned[(n.name, k)][0], spanned[(n.name, k)][1] + 1))]
            made = f'Base: {why[0]}\nChanges made: {len(kept)} of {len(every)}, those the branch can touch (ADR-0103): {why[1]}'
            every = kept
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

    asked, good, asking = set(), {0, total}, threading.Lock()

    def begins_at(start):
        """The last chapter at or before this example that is a start (ADR-0081)."""
        with asking:
            for b in sorted({b for b in begins if b <= start} | ({total} if start == total else set()), reverse=True):
                if b not in asked | {0, total}:
                    asked.add(b)
                    if passes(b):
                        good.add(b)
                if b in good:
                    return b
        return 0

    servers, mine = [], threading.local()

    def quick(note, k, numbers):
        """What changed if one of these examples notices the change, None if none does; asks the server of this
        thread."""
        if not hasattr(mine, 'server'):
            mine.server = subprocess.Popen([sys.executable, '-I', __file__, '--vault', vault, '--serve'],
                                           stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, encoding='utf-8')
            servers.append(mine.server)
        most = max(least, TIMES * sum(seconds[i] for i in numbers))
        print(json.dumps([note.name, k, numbers, most]), file=mine.server.stdin, flush=True)
        answer = mine.server.stdout.readline().rstrip('\n')
        if not answer:
            raise RuntimeError('a server of mutation.py ended before its work')
        return None if answer == '-' else answer

    spans_of = {n.name: spans(n) for n in notes}

    def work(job):
        note, k, start = job
        lines = [f'{note.path}:{n}' for n in range(spans_of[note.name][k][0], spans_of[note.name][k][1] + 1)]
        numbers = sorted({i for line in lines for i in reach.get(line, ())}, key=lambda i: (homes[i] != note.name, i))
        if hasattr(os, 'fork') and failing is None and numbers and -1 not in numbers:
            where = quick(note, k, numbers)
            if where:
                return note, where, 'noticed', True
        cmd = [sys.executable, '-I', __file__, '--vault', vault, '--one', note.name, str(k), str(begins_at(start))]
        try:
            out = subprocess.run(cmd, capture_output=True, text=True, timeout=limit)
            verdict = 'survived' if out.returncode == 0 else 'noticed'
            where = out.stdout.strip().split('\n')[-1] if out.stdout.strip() else '?\t?'
        except subprocess.TimeoutExpired:
            verdict, where = 'noticed', '?\tdoes not end'
        return note, where, verdict, False

    jobs = every[part - 1::parts]
    with ThreadPoolExecutor(int(option('--jobs', '8'))) as pool:
        results = list(pool.map(work, jobs))
    for server in servers:
        server.communicate()                             # no more jobs: it ends
    alive = [(note, where) for note, where, verdict, _ in results if verdict == 'survived']
    endless = sum(1 for _, where, _, _ in results if where.endswith('\tdoes not end'))
    large = sum(1 for _, where, _, _ in results if where.endswith('\twants too much memory'))
    if parts > 1:
        print(f'Part {part} of {parts}: {len(jobs)} of the {len(every)} changes, numbers {part}, {part + parts}, {part + 2 * parts} and so on')
    print(made)
    print(f'Changes: {len(results)} in {len(notes)} notes, noticed: {len(results) - len(alive)}, survived: {len(alive)}')
    once = sum(1 for *_, quick in results if quick)
    print(f'Loaded anew: {len(results) - once} of {len(results)}; the others were noticed in the model loaded once, by an example that reaches them')
    print(f'Chapters to start at: {len(good & asked)} of {len(asked)} asked; the others go another way or fail without the examples before them')
    print(f'Time limit: {limit:.0f} s per change, {TIMES} times the {took:.0f} s the unchanged model took, at least {least:g}; '
          f'{endless} changes ran into it and count as noticed')
    print(f'Memory limit: {MOST // 10**6} MB per change; {large} changes wanted more and count as noticed' if resource else
          'Memory limit: none, only Linux has one')
    for note, where in alive:
        line, text = where.split('\t')
        print(f'  SURVIVED {note.path.name}:{line} {text}')
    print('Result: ' + ('NOT ok' if alive else 'ok'))
    return 1 if alive else 0


if __name__ == '__main__':
    sys.stdout.reconfigure(encoding='utf-8', errors='replace')    # a Windows console may not be UTF-8
    sys.exit(main(sys.argv))
