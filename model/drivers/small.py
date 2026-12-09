"""small.py: every program of the model's forms up to a size, each one checked and run.

Not a rule and not part of the specification: a driver. It looks for programs
  * on which the checker itself fails,
  * which the checker lets through and the model cannot run,
  * on which a guarantee about a single tick fails (the functions registered with @guarantee(…, 'tick')),
  * whose verdict or values depend on the names of the bindings,
  * whose verdict or values change when they are wrapped in a let that binds an unused name.

It also counts how the small world divides into the three verdicts, and at which
open question the third verdict stops.
"""
import itertools
import re

SIZE = 6            # nodes per program; 6 gives about 70 000 programs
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


def programs(patterns, size, cache):
    """All programs of exactly this size. A pattern counts one; each {} counts what fills it."""
    if size not in cache:
        out = []
        for pattern in patterns:
            pieces = pattern.split('{}')
            if len(pieces) == 1:
                out += [pattern] if size == 1 else []
                continue
            for sizes in compositions(size - 1, len(pieces) - 1):
                for fill in itertools.product(*(programs(patterns, n, cache) for n in sizes)):
                    out.append(''.join(a + b for a, b in zip(pieces, fill + ('',))))
        cache[size] = out
    return cache[size]


def all_programs(api):
    """Every program up to SIZE, each once: (prev x e) arises from two patterns and would count twice.

    The patterns come from the chapters (their blocks marked small), so a new form needs no change here."""
    seen, cache = set(), {}
    for size in range(1, SIZE + 1):
        for text in programs(api.SMALL, size, cache):
            if text not in seen:
                seen.add(text)
                yield text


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


def verdicts(api):
    """Every program with its verdict; `risk` compares these between two states of the model."""
    for text in all_programs(api):
        try:
            yield text, verdict(api, text)
        except Exception as e:                           # noqa: BLE001
            yield text, ('crash', f'{type(e).__name__}: {e}')


def run(api):
    counts = {'error': 0, 'determined': 0}
    questions, found = {}, []

    total = 0
    for text in all_programs(api):
        total += 1
        try:
            kind, detail = verdict(api, text)
        except Exception as e:                       # noqa: BLE001
            found.append(f'{type(e).__name__} at {text}: {e}')
            continue
        if kind == 'open':
            questions[detail] = questions.get(detail, 0) + 1
            continue
        counts[kind] += 1
        for name, other in (('renamed', renamed(text)), ('wrapped', f'(let [z 1] {text})')):
            try:
                if verdict(api, other) != (kind, detail):
                    found.append(f'{name} differs: {text} gives {detail}, {other} gives {verdict(api, other)[1]}')
            except Exception as e:                   # noqa: BLE001
                found.append(f'{type(e).__name__} at {other}: {e}')
        if kind == 'determined':
            trees, cells = api.read(text), {}
            for _ in range(TICKS):
                for ident, (about, holds) in api.GUARANTEES.items():
                    if about == 'tick' and not holds(trees, cells):
                        found.append(f'{ident} does not hold: {text} with the cells {cells}')
                cells = api.tick(trees, cells)[1]
    yield 'ok', (f'{total} programs up to {SIZE} nodes, {TICKS} ticks each: {counts["error"]} with an error, '
                 f'{counts["determined"]} determined, {sum(questions.values())} not determined')
    yield 'ok', 'not determined because of: ' + ', '.join(f'{q} {n}' for q, n in sorted(questions.items(), key=lambda kv: -kv[1]))
    for text in found[:12]:
        yield 'FOUND', text
    if len(found) > 12:
        yield 'FOUND', f'and {len(found) - 12} more'
