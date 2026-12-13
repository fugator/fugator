"""small.py: every program of the model's forms up to a size, each one checked and run.

Not a rule and not part of the specification: a driver. It looks for programs
  * on which the checker itself fails,
  * which the checker lets through and the model cannot run,
  * on which a guarantee about a single tick fails (the functions registered with @guarantee(…, 'tick')),
  * on which a guarantee about whole programs fails (the functions registered with @guarantee(…, 'program')):
    each program with an error or values hands it its expression and a function that judges the program
    with another expression in that place, in the shape chapter 80-guarantees names,
  * whose verdict or values depend on the names of the bindings,
  * whose verdict or values change when their expression is wrapped in a let that binds an unused name.

A program is an expression, or a definition on the top level and after it an expression that uses
what the definition brings: a block marked `small top` gives the definition in its first line and,
in the lines after it, the patterns only that expression uses.

It also counts how the small world divides into the three verdicts, and at which
open question the third verdict stops.
"""
import functools
import itertools
import re

SIZE = 6            # nodes per program
TICKS = 4


def compositions(total, parts):
    """Every way to write a number as an ordered sum of this many positive numbers."""
    if parts == 1:
        if total >= 1:
            yield (total,)
        return
    for first in range(1, total - parts + 2):
        for rest in compositions(total - first, parts - 1):
            yield (first,) + rest


def shaped(pattern, size, fill):
    """The pattern with every {} filled, exactly this size: the pattern counts one, each {} what fills it."""
    pieces = pattern.split('{}')
    if len(pieces) == 1:
        if size == 1:
            yield pattern
        return
    for sizes in compositions(size - 1, len(pieces) - 1):
        for parts in itertools.product(*(fill(n) for n in sizes)):
            yield ''.join(a + b for a, b in zip(pieces, parts + ('',)))


def programs(patterns, size, cache):
    """All expressions of exactly this size."""
    if size not in cache:
        cache[size] = [text for pattern in patterns for text in shaped(pattern, size, lambda n: programs(patterns, n, cache))]
    return cache[size]


def all_programs(api):
    """Every program up to SIZE, each once, as (definition, expression); the definition is '' where there is none.

    Each once: (prev x e) arises from two patterns and would count twice. The patterns come from the chapters
    (their blocks marked small), so a new form needs no change here. The expression after a definition uses one
    of the patterns the definition brings, at least once; else the definition would stand there for nothing."""
    seen, cache = set(), {}
    for size in range(1, SIZE + 1):
        for text in programs(api.SMALL, size, cache):
            if text not in seen:
                seen.add(text)
                yield '', text
    for definition, *after in api.SMALL_TOP:
        using = {}
        for size in range(1, SIZE + 1):
            for first in range(1, size):
                plain = set(programs(api.SMALL, size - first, cache))
                for head in shaped(definition, first, lambda n: programs(api.SMALL, n, cache)):
                    for text in programs(api.SMALL + after, size - first, using):
                        if text not in plain and (head, text) not in seen:
                            seen.add((head, text))
                            yield head, text


def joined(definition, expression):
    """The program as text: the definition first, on the same line."""
    return f'{definition} {expression}' if definition else expression


def renamed(text):
    """The same program with the names x and y renamed to p and q; a word that only contains x or y keeps its name."""
    return re.sub(r'[^\s()\[\]{}]+', lambda word: {'x': 'p', 'y': 'q'}.get(word.group(), word.group()), text)


def verdict(api, text):
    """('error', codes) or ('determined', (codes, values)) or ('open', question)."""
    findings, undetermined = api.check_text(text)
    codes = tuple(f.code for f in findings)
    if any(api.is_error(f) for f in findings):
        return 'error', codes
    if undetermined:
        return 'open', undetermined[0].split(':')[0]
    try:
        return 'determined', (codes, tuple(api.run_program(api.read(text), TICKS)))
    except api.Unspecified as stop:
        return 'open', stop.question


def judged(api, text):
    """What a guarantee about whole programs is told of a program (chapter 80-guarantees): the codes of its findings,
    or None where the checker stops, and its values, or None where it has an error or the model stops running it."""
    findings, undetermined = api.check_text(text)
    if undetermined:
        return None, None
    codes = tuple(f.code for f in findings)
    if any(api.is_error(f) for f in findings):
        return codes, None
    try:
        return codes, tuple(api.run_program(api.read(text), TICKS))
    except api.Unspecified:
        return codes, None


def judging(api, definition):
    """What judges the program with this or another expression after the definition, each one once."""
    return functools.cache(lambda expression: judged(api, joined(definition, expression)))


def verdicts(api):
    """Every program with its verdict; `risk` compares these between two states of the model."""
    for definition, expression in all_programs(api):
        text = joined(definition, expression)
        try:
            yield text, verdict(api, text)
        except Exception as e:                           # noqa: BLE001
            yield text, ('crash', f'{type(e).__name__}: {e}')




# ---- PROBE ONLY (issue #169): run the programs over several processes where fork exists; not for merging ----------
import os as _os
import time as _time
import multiprocessing as _mp


def _cases_of(api):
    """The counters of check (spec.cases), reached through the wrappers it put around the guarantees."""
    for _, wrapper in api.GUARANTEES.values():
        for cell in wrapper.__closure__ or ():
            obj = cell.cell_contents
            if isinstance(getattr(obj, 'cases', None), dict):
                return obj.cases
    return {}


def _examine(api, items):
    counts = {'error': 0, 'determined': 0}
    questions, found = {}, []
    total = defined = 0
    for index, (definition, expression) in items:
        text = joined(definition, expression)
        total += 1
        defined += bool(definition)
        try:
            kind, detail = verdict(api, text)
        except Exception as e:                       # noqa: BLE001
            found.append((index, f'{type(e).__name__} at {text}: {e}'))
            continue
        if kind == 'open':
            questions[detail] = questions.get(detail, 0) + 1
            continue
        counts[kind] += 1
        for name, other in (('renamed', renamed(text)), ('wrapped', joined(definition, f'(let [z 1] {expression})'))):
            try:
                if verdict(api, other) != (kind, detail):
                    found.append((index, f'{name} differs: {text} gives {detail}, {other} gives {verdict(api, other)[1]}'))
            except Exception as e:                   # noqa: BLE001
                found.append((index, f'{type(e).__name__} at {other}: {e}'))
        judge = judging(api, definition)
        for ident, (about, holds) in api.GUARANTEES.items():
            try:
                if about == 'program' and not holds(expression, judge):
                    found.append((index, f'{ident} does not hold: {text}'))
            except Exception as e:                   # noqa: BLE001
                found.append((index, f'{type(e).__name__} in {ident} at {text}: {e}'))
        if kind == 'determined':
            trees, cells = api.read(text), {}
            for _ in range(TICKS):
                for ident, (about, holds) in api.GUARANTEES.items():
                    if about == 'tick' and not holds(trees, cells):
                        found.append((index, f'{ident} does not hold: {text} with the cells {cells}'))
                cells = api.tick(trees, cells)[1]
    return counts, questions, found, total, defined


_SHARED = {}


def _part(k):
    api, items, n = _SHARED['api'], _SHARED['items'], _SHARED['n']
    before = {i: list(v) for i, v in _cases_of(api).items()}
    result = _examine(api, items[k::n])
    after = _cases_of(api)
    return result, {i: [a - b for a, b in zip(after[i], before.get(i, [0, 0, 0]))] for i in after}


def _spread(api, items, n):
    """Forked processes inherit the model; nothing but the results is pickled."""
    _SHARED.update(api=api, items=items, n=n)
    ctx = _mp.get_context('fork')
    pipes, procs = [], []
    for k in range(n):
        here, there = ctx.Pipe(duplex=False)
        proc = ctx.Process(target=lambda k=k, there=there: (there.send(_part(k)), there.close()))
        proc.start()
        pipes.append(here)
        procs.append(proc)
    out = [here.recv() for here in pipes]
    for proc in procs:
        proc.join()
    return out


def run(api):
    items = list(enumerate(all_programs(api)))
    fork = 'fork' in _mp.get_all_start_methods()
    n = (_os.cpu_count() or 1) if fork else 1
    if fork and SIZE >= 6:                            # how much several processes bring on this machine, on a sample
        sample = items[:40000]
        t = _time.perf_counter(); _spread(api, sample, 1); one = _time.perf_counter() - t
        t = _time.perf_counter(); _spread(api, sample, n); many = _time.perf_counter() - t
        yield 'ok', f'PROBE {len(sample)} programs: 1 process {one:.1f} s, {n} processes {many:.1f} s (cpu_count {_os.cpu_count()})'
    t = _time.perf_counter()
    parts = _spread(api, items, n) if n > 1 else [(_examine(api, items), {})]
    counts = {'error': 0, 'determined': 0}
    questions, found = {}, []
    total = defined = 0
    cases = _cases_of(api)
    for (c, q, f, tot, d), delta in parts:
        for key in counts:
            counts[key] += c[key]
        for key, v in q.items():
            questions[key] = questions.get(key, 0) + v
        found += f
        total += tot
        defined += d
        for ident, v in delta.items():
            cases[ident] = [a + b for a, b in zip(cases.get(ident, [0, 0, 0]), v)]
    found = [text for _, text in sorted(found, key=lambda x: x[0])]
    if n > 1:
        yield 'ok', f'PROBE all programs with {n} processes: {_time.perf_counter() - t:.1f} s'
    yield 'ok', (f'{total} programs up to {SIZE} nodes, {defined} of them a definition and an expression that uses it, '
                 f'{TICKS} ticks each: {counts["error"]} with an error, {counts["determined"]} determined, '
                 f'{sum(questions.values())} not determined')
    yield 'ok', 'not determined because of: ' + ', '.join(f'{q} {n}' for q, n in sorted(questions.items(), key=lambda kv: -kv[1]))
    for text in found[:12]:
        yield 'FOUND', text
    if len(found) > 12:
        yield 'FOUND', f'and {len(found) - 12} more'
