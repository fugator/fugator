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
writes into. An example that is new can only notice more, so it touches nothing. All changes are made if a file under model/ changed,
beside selftest.py and mcp_server.py, which mutation.py does not read (ADR-0185), or if the examples both have run in
another order. The report says which and why.

--part K/N runs every N-th of the changes, in the order they are made, starting with
the K-th; the N parts together make each change of the whole run once.

Most changes are noticed in a model that is loaded only once (ADR-0140). Where loading
does not reach the statement around the change, a fork of the process that loaded the
unchanged model takes the changed code into its functions and runs the examples that
reach the statement, those of the changed note first. If the first of them that does not
pass, run on its own, passes unchanged and not with the change, the change is noticed.
Where loading reaches the statement, the model is loaded with the change, and before all
examples run, those of the chapter do, those of the changed note first (ADR-0149), and then all
others, those first that have to do with the change and are quick (ADR-0206); one that does not
pass counts in the same way. That proves nothing about the changes left over,
those that take too long among them: each of them runs as the next paragraphs say, and
only there a change survives. So do all where Python cannot fork, on Windows, or where an
example fails unchanged.

Each changed model runs in its own process with a time limit, because a changed
loop may never end: TIMES times as long as the unchanged model took to load and run
all examples at the start of the same run, and at least --least seconds, LEAST if it
is not given (ADR-0101). Loading, and each example, may also compute only TIMES times as
long as the longest of them did unchanged, and at least as many seconds (ADR-0149), so
that an endless loop does not hold a core for the time of all examples; Windows has no
such timer. A change that runs into a limit counts as noticed, and the report
says for each limit how many did. On Linux, as at GitHub, it may also take no more than MOST bytes of
memory, because a changed loop may grow without end and take the whole machine with
it: a change that wants more counts as noticed too, and the report says how many did
(ADR-0139). Standard library only; nothing is written to disk.

First the unchanged model runs once and notes, for each line of a note, the examples
that reach it. A change that runs in its own process runs all examples from the first
on (ADR-0149), also those that reach none of the changed code, as an example may
notice the change through what an earlier one left behind. Once an example notices
the change, the ones after it do not run. From ADR-0081 to ADR-0149 it could start at
a later chapter, if the unchanged model went the same way from there: asking that took
longer than it saved.
"""
import sys

sys.dont_write_bytecode = True

import ast                                   # noqa: E402
import difflib                               # noqa: E402
import gc                                    # noqa: E402
import hashlib                               # noqa: E402
import inspect                               # noqa: E402
import json                                  # noqa: E402
import os                                    # noqa: E402
import re                                    # noqa: E402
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


def traced(model):
    """Load the unchanged model and run its examples in the order check runs them. Returns, for each line of a note
    that runs (as 'path:line'), the numbers of the examples that reach it, -1 first where loading reaches it; whether
    the model loads and every example passes; and, for each example, the seconds it took. Lines are noted with
    sys.monitoring where Python has it (3.12 and newer), else with a trace function (#242). The two do not mark quite
    the same lines (a function written on one line, for one), nor do two versions of Python."""
    paths, now, reach, seconds = {str(n.path) for n in model.notes.values()}, [-1], {}, []
    watch = getattr(sys, 'monitoring', None)

    def noted(path, number):
        if path in paths:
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
        sound = not model.problems
        for now[0], (note, b) in enumerate(model.examples()):
            if watch:
                watch.restart_events()
            else:
                sys.settrace(call)                       # Python takes it away where an example ends at the end of the stack
            began = time.monotonic()
            sound = sound and model.run_example(note, b)[0] in PASS
            seconds.append(time.monotonic() - began)
    finally:
        if watch:
            watch.set_events(watch.COVERAGE_ID, 0)
            watch.free_tool_id(watch.COVERAGE_ID)
        else:
            sys.settrace(old)
    return reach, sound, seconds


def related(model, reach, seconds):
    """What orders all examples for the lines of a statement: those first that most likely notice a change there, for the
    seconds they take (ADR-0206). An example has the more to do with it the fewer others reach a line that it reaches,
    or have a word that it has: a line of the statement or of a function named there, a word in quotes there. What stands
    in the whole statement on the top level around it counts a fifth, a line of a function that such a function names a
    tenth. The order is for the time it takes: whether an example that notices counts, main asks of it alone."""
    examples = model.examples()
    tops, bodies, calls, texts = {}, {}, {}, {}

    def on(note, first, last):                           # one list of examples for all lines that the same ones reach
        found = [reach.get(f'{note.path}:{n}', ()) for n in range(first, last + 1)]
        return {(len(s), s[-1]): s for s in found if s and s[-1] >= 0}

    def words(note, first, last):
        return set(re.findall(r'[^\W\d]\w*', '\n'.join(note.lines[first - 1:last])))

    def holding(text):                                   # the examples in which this text stands as a word
        if text not in texts:
            word = re.compile(rf'(?<![\w-]){re.escape(text)}(?![\w-])')
            texts[text] = [i for i, (_, b) in enumerate(examples) if word.search(b.text)]
        return texts[text]

    for note in model.loaded:
        tree = tool.python_tree(note)
        tops[note.name] = [(s.lineno, s.end_lineno) for s in tree.body]
        for d in ast.walk(tree):
            if isinstance(d, (ast.FunctionDef, ast.ClassDef)):
                bodies.setdefault(d.name, {}).update(on(note, d.body[0].lineno, d.end_lineno))
                calls.setdefault(d.name, set()).update(words(note, d.body[0].lineno, d.end_lineno))

    def order(note, first, last):
        score = dict.fromkeys(range(len(examples)), 1e-4)

        def count(lists, weight):
            for s in lists:
                for i in s:
                    if i >= 0:
                        score[i] += weight / len(s)

        around = [t for t in tops[note.name] if t[0] <= first <= t[1] and t != (first, last)]
        for (a, b), weight in [((first, last), 1), *((t, 0.2) for t in around)]:
            count(on(note, a, b).values(), weight)
            for w in words(note, a, b) & bodies.keys():
                count(bodies[w].values(), weight)
                for v in calls[w] & bodies.keys():
                    count(bodies[v].values(), weight / 10)
            count(filter(None, map(holding, set(re.findall(r"'([^'\n]+)'", '\n'.join(note.lines[a - 1:b]))))), weight)
        return sorted(score, key=lambda i: -score[i] / (seconds[i] + 0.002))

    return order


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
            else:
                sys.settrace(call)                       # Python takes it away where an example ends at the end of the stack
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
    before = {rel: content for rel, content in files.items() if rel.startswith('model/') and rel not in tool.UNREAD}
    if before and before != tool.tool_files(root):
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


def allow(each):
    """From now on this process may compute for so many seconds; then SIGPROF ends it. 0 lifts that. Not on Windows,
    which has no such timer."""
    if hasattr(signal, 'setitimer'):
        signal.setitimer(signal.ITIMER_PROF, each)


def noticed(model, examples, each):
    """The place in this list of the first example that does not pass and its detail, None if all pass; MemoryError as
    the detail if one wants too much. An example that computes longer than the seconds each ends this process."""
    at = 0
    try:
        for at, (note, b) in enumerate(examples):
            allow(each)
            verdict, detail = model.run_example(note, b)
            if verdict not in PASS:
                return at, detail
    except MemoryError:
        return at, 'MemoryError'
    finally:
        allow(0)
    return None


def told(why, done):
    return '?\twants too much memory' if 'MemoryError' in (why or '') else f'{done[0]}\t{done[1]}'


def forked(limit, work, *job):
    """What work gives in a fork of this process, which it may change as it likes; None if the fork ends in another
    way or not within the limit."""
    out, into = os.pipe()
    pid = os.fork()
    if pid == 0:
        try:
            os.dup2(os.open(os.devnull, os.O_WRONLY), 1)           # what a changed model prints is no answer
            os.write(into, json.dumps(work(*job)).encode('utf-8'))
        finally:
            os._exit(0)
    os.close(into)
    ready = select.select([out], [], [], limit)[0]
    with open(out, 'rb') as answer:                      # all of it: a pipe takes 64 KB at a time, a detail may be longer
        text = answer.read() if ready else b''
    if not ready:
        os.kill(pid, signal.SIGKILL)
    os.waitpid(pid, 0)
    return json.loads(text) if text else None


def home(note):
    """The name of the chapter of this note, its own if it is one."""
    return (note.home or note).name


def run_one(vault, name, wanted, each, first):
    """Load the model with the change and run the examples from the first on. Returns the exit code of this process, 1
    if the loading or an example noticed and 0 if none did, and the line that says what changed; the examples after
    the first that notices do not run. A change that wants more than MOST bytes is noticed by that, whether the model
    or the tool meets the MemoryError, and its line says so. If loading or one example computes longer than the seconds
    each, SIGPROF ends the process, which notices the change too (ADR-0149).
    With the seconds first, the examples whose numbers come on standard input run before that, in their order there and
    in a fork that may take so long. If the first of them that does not pass does not pass on its own either, that is
    all: the exit code is 2, and the number of that example comes first in the line."""
    near = json.loads(sys.stdin.read()) if first is not None else []
    lift = limited()
    model = tool.Spec(vault)
    target = model.notes[name]
    tree, done = changed_tree(target, wanted)
    original = tool.python_tree
    tool.python_tree = lambda note: tree if note is target else original(note)
    alone = None
    try:
        allow(each)
        model.load()
        allow(0)
        why = str(model.problems) if model.problems else None
        if why is None:
            examples = model.examples()
            if near:
                seen = forked(first, noticed, model, [examples[i] for i in near], each)
                if seen:
                    alone = forked(first, noticed, model, [examples[near[seen[0]]]], each) and near[seen[0]]
            if alone is None:
                why = (noticed(model, examples, each) or [None])[-1]
            else:
                why = seen[1]
    except MemoryError:
        why = 'MemoryError'
    lift()                                           # what the change took may still be there, and the line needs room
    line = told(why, done)
    return (0, line) if why is None else (1, line) if alone is None else (2, f'{alone}\t{line}')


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


def serve(vault, each):
    """Load the unchanged model once and try the changes that come on standard input, one after another, each in a
    fork of this process: a line of JSON with the note, the number of the change, the examples to run and the seconds
    they may take, none of them more than each. Without a note it only asks whether the first of the examples passes unchanged on its own, and the
    answer is yes or a dash. Loading must not reach the statement around the change: then the model loaded with it is the
    loaded model with the changed code in its functions, and what loading put into a cache is the same. Answers each
    with a line: what changed, if the first of the examples that does not pass with the change does so on its own too,
    and passes on its own unchanged; else a dash, which decides nothing yet."""
    model = tool.Spec(vault).load()
    examples, functions = model.examples(), {}
    for o in gc.get_objects():
        if isinstance(o, types.FunctionType):
            functions.setdefault(o.__code__.co_filename, []).append(o)
    gc.freeze()                                          # what the forks share stays shared

    def tried(name, wanted, numbers):
        """The number of the example that notices the change and what changed; None if none does."""
        note = model.notes[name]
        tree, done = changed_tree(note, wanted)
        if not put_into(functions, note, tree):
            return None
        lift = limited()
        seen = noticed(model, [examples[i] for i in numbers], each)
        lift()
        return seen and (numbers[seen[0]], told(seen[1], done))

    known = {}                                           # by the number of an example: does it pass unchanged, on its own?

    def alone(i, limit):
        if i not in known:
            known[i] = forked(limit, lambda: noticed(model, [examples[i]], each) is None) is True
        return known[i]

    for line in sys.stdin:
        name, wanted, numbers, limit = json.loads(line)
        if name is None:
            print('yes' if alone(numbers[0], limit) else '-', flush=True)
            continue
        seen = forked(limit, tried, name, wanted, numbers)
        if seen:                                         # it counts if that example alone tells the two models apart
            seen = alone(seen[0], limit) and forked(limit, tried, name, wanted, [seen[0]])
        print(seen[1] if seen else '-', flush=True)
    return 0


def main(argv):
    def option(name, default):
        return argv[argv.index(name) + 1] if name in argv else default

    vault = option('--vault', 'docs')
    if '--one' in argv:
        i = argv.index('--one')
        code, line = run_one(vault, argv[i + 1], int(argv[i + 2]), float(argv[i + 3]), float(argv[i + 4]) if len(argv) > i + 4 else None)
        print(line)
        return code
    if '--serve' in argv:
        return serve(vault, float(option('--serve', '')))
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
    reach, sound, seconds = traced(model)
    took = time.monotonic() - began                  # the unchanged model, loaded and run with all examples once
    limit = max(least, TIMES * took)
    each = max(least, TIMES * max(seconds, default=0), TIMES * (took - sum(seconds)))       # one example, or loading
    owners = [note for note, _ in model.examples()]
    order = related(model, reach, seconds)
    notes = [n for n in model.loaded if any(b.lang == 'python' for b in n.blocks) and only in (None, n.name)]
    every = [(n, k, span) for n in notes for k, span in enumerate(spans(n))]
    made = f'Changes made: all {len(every)}'
    if option('--base', None):
        names, lines, full, why = touched(vault, option('--base', None))
        if full:
            made = f'Base: {why}\n{made}; {full}'
        else:
            kept = [(n, k, (first, last)) for n, k, (first, last) in every if n.name in names or any(
                f'{n.name}:{line}' in lines for line in range(first, last + 1))]
            made = f'Base: {why[0]}\nChanges made: {len(kept)} of {len(every)}, those the branch can touch (ADR-0103): {why[1]}'
            every = kept
    servers, mine = [], threading.local()

    def within(numbers):                                 # the seconds these examples may take with a change
        return max(least, TIMES * sum(seconds[i] for i in numbers))

    def asked(name, k, numbers):
        """The answer of the server of this thread, None if it is a dash: what changed if one of these examples notices
        the change, or yes if the one example passes unchanged on its own."""
        if not hasattr(mine, 'server'):
            mine.server = subprocess.Popen([sys.executable, '-I', __file__, '--vault', vault, '--serve', str(each)],
                                           stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, encoding='utf-8')
            servers.append(mine.server)
        print(json.dumps([name, k, numbers, within(numbers)]), file=mine.server.stdin, flush=True)
        answer = mine.server.stdout.readline().rstrip('\n')
        if not answer:
            raise RuntimeError('a server of mutation.py ended before its work')
        return None if answer == '-' else answer

    def work(job):
        note, k, (first, last) = job
        numbers = {i for n in range(first, last + 1) for i in reach.get(f'{note.path}:{n}', ())}
        forks = hasattr(os, 'fork') and sound
        if forks and numbers and -1 not in numbers:
            where = asked(note.name, k, sorted(numbers, key=lambda i: (owners[i].name != note.name, seconds[i])))
            if where:
                return note, where, 'noticed', 'loaded once'
        cmd = [sys.executable, '-I', __file__, '--vault', vault, '--one', note.name, str(k), str(each)]
        try:
            if forks and -1 in numbers:
                chapter = sorted((i for i, owner in enumerate(owners) if home(owner) == home(note)),
                                 key=lambda i: (owners[i].name != note.name, seconds[i]))
                near = chapter + [i for i in order(note, first, last) if home(owners[i]) != home(note)]
                most = within(near)
                out = subprocess.run([*cmd, str(most)], input=json.dumps(near), capture_output=True, text=True,
                                     timeout=most + limit)
                if out.returncode == 2:
                    i, _, where = out.stdout.strip().split('\n')[-1].partition('\t')
                    if asked(None, None, [int(i)]):
                        others = near.index(int(i)) - len(chapter)         # as many of the others ran before it
                        return note, where, 'noticed', 'chapter' if others < 0 else others
                    out = subprocess.run(cmd, capture_output=True, text=True, timeout=limit)
            else:
                out = subprocess.run(cmd, capture_output=True, text=True, timeout=limit)
            verdict = 'survived' if out.returncode == 0 else 'noticed'
            ended = hasattr(signal, 'SIGPROF') and out.returncode == -signal.SIGPROF
            where = '?\tcomputes too long' if ended else out.stdout.strip().split('\n')[-1] if out.stdout.strip() else '?\t?'
        except subprocess.TimeoutExpired:
            verdict, where = 'noticed', '?\tdoes not end'
        return note, where, verdict, 'all'

    jobs = every[part - 1::parts]
    with ThreadPoolExecutor(int(option('--jobs', '8'))) as pool:
        results = list(pool.map(work, jobs))
    for server in servers:
        server.communicate()                             # no more jobs: it ends
    alive = [(note, where) for note, where, verdict, _ in results if verdict == 'survived']
    endless = sum(1 for _, where, _, _ in results if where.endswith('\tdoes not end'))
    long = sum(1 for _, where, _, _ in results if where.endswith('\tcomputes too long'))
    large = sum(1 for _, where, _, _ in results if where.endswith('\twants too much memory'))
    if parts > 1:
        print(f'Part {part} of {parts}: {len(jobs)} of the {len(every)} changes, numbers {part}, {part + parts}, {part + 2 * parts} and so on')
    print(made)
    print(f'Changes: {len(results)} in {len(notes)} notes, noticed: {len(results) - len(alive)}, survived: {len(alive)}')
    way = [how for *_, how in results]
    print(f"Loaded anew: {len(way) - way.count('loaded once')} of {len(way)}, {way.count('chapter')} of these noticed by an example of "
          'their chapter; all not loaded anew were noticed in the model loaded once, by an example that reaches them')
    others = [how for how in way if isinstance(how, int)]
    if others:
        print(f'Noticed by an example of another chapter: {len(others)}, after at most {max(others)} others')
    print(f'Noticed by a limit: computing {long}, time {endless}, memory {large}')
    print(f'Computing limit: {each:.0f} s for loading and for each example, {TIMES} times the longest of them with the unchanged '
          f'model and at least {least:g}' if hasattr(signal, 'setitimer') else 'Computing limit: none, Windows has no such timer')
    print(f'Time limit: {limit:.0f} s per change, {TIMES} times the {took:.0f} s the unchanged model took and at least {least:g}')
    print(f'Memory limit: {MOST // 10**6} MB per change' if resource else 'Memory limit: none, only Linux has one')
    for note, where in alive:
        line, text = where.split('\t')
        print(f'  SURVIVED {note.path.name}:{line} {text}')
    print('Result: ' + ('NOT ok' if alive else 'ok'))
    return 1 if alive else 0


if __name__ == '__main__':
    sys.stdout.reconfigure(encoding='utf-8', errors='replace')    # a Windows console may not be UTF-8
    sys.exit(main(sys.argv))
