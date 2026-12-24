"""small.py: every program of the model's forms up to a size, each one checked and run.

Not a rule and not part of the specification: a driver. It looks for programs
  * on which the checker itself fails,
  * which the checker lets through and the model cannot run,
  * on which a guarantee about a single tick fails (the functions registered with @guarantee(…, 'tick')),
  * on which a guarantee about whole programs fails (the functions registered with @guarantee(…, 'program')):
    each program with an error or values hands it its expression and a function that judges the program
    with another expression in that place, in the shape chapter 80-guarantees names,
  * whose verdict or values depend on the names of the bindings,
  * whose verdict or values change when their expression is wrapped in a let that binds an unused name;
    two values are the same only where Python says so and the model shows them alike (show_value),
  * patterns from which it builds no program,
  * and programs it listed that got no verdict, or more verdicts than programs, as when the result
    of a share goes missing (ADR-0065).

A program is an expression, or a definition on the top level and after it an expression that uses
what the definition brings: a block marked `small top` gives the definition in its first line and,
in the lines after it, the patterns only that expression uses. A program has at most SIZE nodes; where
a block names a number N (`small 5`, `small top 4`), its patterns stand only in programs of at most N
nodes, and in the copies of the self-test of at most NUMBERED (ADR-0061).

It also counts how the small world divides into the three verdicts, and at which
open question the third verdict stops. In `check` and in `risk` the programs are split over
the cores, each share in a process of its own (api.spread); what it reports does not depend
on how many, unless it crashes (run).
"""
import functools
import itertools
import re

SIZE = 6            # nodes per program
NUMBERED = SIZE     # nodes per program at most where a pattern of a block with a number stands; the self-test names fewer
TICKS = 4
CALLS = 5           # so many calls of an operator that calls itself compute inside each other here, in place of the 1000 of the
                    # specification (PURE-59): small programs reach the limit by calling without end, and 1000 calls take seconds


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


def allows(number, size):
    """Whether a block with this number (None: it names none) lets its patterns stand in a program of this size."""
    return number is None or size <= min(number, NUMBERED)


def allowed(api, size):
    """The patterns a program of this size may hold, in the order of the chapters."""
    return tuple(pattern for pattern, number in api.SMALL if allows(number, size))


def all_programs(api):
    """Every program up to SIZE, each once, as (definition, expression); the definition is '' where there is none.

    Each once: (prev x e) arises from two patterns and would count twice. The patterns come from the chapters
    (their blocks marked small), so a new form needs no change here. The expression after a definition uses one
    of the patterns the definition brings, at least once; else the definition would stand there for nothing.
    Every part of a program of a size holds only patterns that a program of that size may hold."""
    seen, caches = set(), {}
    for size in range(1, SIZE + 1):
        patterns = allowed(api, size)
        for text in programs(patterns, size, caches.setdefault(patterns, {})):
            if text not in seen:
                seen.add(text)
                yield '', text
    for number, definition, *after in api.SMALL_TOP:
        usings = {}
        for size in range(1, SIZE + 1):
            if not allows(number, size):
                continue
            patterns = allowed(api, size)
            cache, using = caches.setdefault(patterns, {}), usings.setdefault(patterns, {})
            for first in range(1, size):
                plain = set(programs(patterns, size - first, cache))
                for head in shaped(definition, first, lambda n: programs(patterns, n, cache)):
                    for text in programs(patterns + tuple(after), size - first, using):
                        if text not in plain and (head, text) not in seen:
                            seen.add((head, text))
                            yield head, text


def needs(pattern):
    """The fewest nodes a program with this pattern has: one for the pattern, one for each {}."""
    return 1 + pattern.count('{}')


def without_program(api):
    """The patterns from which no program arises, each with the nodes it needs and those its block allows: the number
    of its block, or SIZE where the block names none. A pattern after a definition needs the definition's nodes too."""
    out = [(pattern, needs(pattern), SIZE if number is None else number) for pattern, number in api.SMALL]
    for number, definition, *after in api.SMALL_TOP:
        out += [(pattern, needs(definition) + needs(pattern), SIZE if number is None else number) for pattern in after]
    return [(pattern, need, limit) for pattern, need, limit in out if need > limit]


def joined(definition, expression):
    """The program as text: the definition first, on the same line; in a block with lines ;; ===, at the start of each
    version (ADR-0076)."""
    if not definition:
        return expression
    lines = expression.split('\n')
    return '\n'.join(f'{definition} {line}' if n == 0 or lines[n - 1].startswith(';; ===') else line for n, line in enumerate(lines))


def renamed(text):
    """The same program with the names x and y renamed to p and q; a word that only contains x or y keeps its name."""
    return re.sub(r'[^\s()\[\]{}]+', lambda word: {'x': 'p', 'y': 'q'}.get(word.group(), word.group()), text)


def outcome(api, text):
    """What the checker and the model say to a program, worked out once for verdict and judged (#242): the codes of
    its findings, whether one is an error, the questions the checker stops at, and, where it has neither, what running
    it gives: ('values', its values) or ('stop', the question the model stops at); None where it does not run."""
    findings, undetermined = api.check_text(text)
    codes = tuple(f.code for f in findings)
    error = any(api.is_error(f) for f in findings)
    if error or undetermined:
        return codes, error, undetermined, None
    session = getattr(api, 'run_session', None)          # a block with lines ;; === holds runs and versions (ADR-0076)
    try:
        if session and '\n;; ===' in text:
            return codes, error, undetermined, ('values', tuple(v for v, _ in session(text, TICKS)))
        return codes, error, undetermined, ('values', tuple(api.run_program(api.read(text), TICKS)))
    except api.Unspecified as stop:
        return codes, error, undetermined, ('stop', stop.question)


def verdict(api, text, known=None):
    """('error', codes) or ('determined', (codes, values)) or ('open', question); each value as the pair of what the
    model shows of it and the value itself, so that two verdicts are the same only where both are. known: the
    outcome of the program, where it is worked out already."""
    codes, error, undetermined, ran = known or outcome(api, text)
    if error:
        return 'error', codes
    if undetermined:
        return 'open', undetermined[0].split(':')[0]
    if ran[0] == 'stop':
        return 'open', ran[1]
    try:
        return 'determined', (codes, tuple((api.show_value(v), v) for v in ran[1]))
    except api.Unspecified as stop:
        return 'open', stop.question


def shown(kind, detail):
    """What a verdict says, each value as the model shows it."""
    return (kind, (detail[0], tuple(text for text, _ in detail[1]))) if kind == 'determined' else (kind, detail)


def judged(api, text, known=None):
    """What a guarantee about whole programs is told of a program (chapter 80-guarantees): the codes of its findings,
    or None where the checker stops, and its values, or None where it has an error or the model stops running it.
    known: the outcome of the program, where it is worked out already."""
    codes, error, undetermined, ran = known or outcome(api, text)
    if undetermined:
        return None, None
    if error or ran[0] == 'stop':
        return codes, None
    return codes, ran[1]


def judging(api, definition, known=()):
    """What judges the program with this or another expression after the definition, each one once; known: an
    expression whose outcome is worked out already, with that outcome, so that it is not worked out again."""
    known = dict([known]) if known else {}
    return functools.cache(lambda expression: judged(api, joined(definition, expression), known.get(expression)))


def shallow(part):
    """A function that works on a share of the programs, under the limit CALLS."""
    @functools.wraps(part)
    def work(api, programs):
        depth = getattr(api, 'DEPTH', [CALLS])           # the copies of the self-test have no operators
        before, depth[0] = depth[0], CALLS
        try:
            return part(api, programs)
        finally:
            depth[0] = before
    return work


@shallow
def judge(api, programs):
    """Each of these programs, given as (definition, expression), with its verdict."""
    out = []
    for definition, expression in programs:
        text = joined(definition, expression)
        try:
            out.append((text, shown(*verdict(api, text))))
        except Exception as e:                           # noqa: BLE001
            out.append((text, ('crash', f'{type(e).__name__}: {e}')))
    return out


def verdicts(api):
    """Every program with its verdict, in the order of all_programs, the programs split over the cores (api.spread);
    `risk` compares these between two states of the model."""
    shares = api.spread(judge, list(all_programs(api)))
    for row in itertools.zip_longest(*shares):
        yield from (pair for pair in row if pair is not None)


@shallow
def examine(api, programs):
    """What run reports of these programs, each given as (its place among all programs, definition, expression): how
    many have an error and how many are determined, at which question the others stop, and what was found, with the
    place of its program; a program whose verdict raised counts as raised."""
    counts = {'error': 0, 'determined': 0, 'raised': 0}
    questions, found = {}, []
    for index, definition, expression in programs:
        text = joined(definition, expression)
        try:
            known = outcome(api, text)
            kind, detail = verdict(api, text, known)
        except Exception as e:                       # noqa: BLE001
            found.append((index, f'{type(e).__name__} at {text}: {e}'))
            counts['raised'] += 1
            continue
        if kind == 'open':
            questions[detail] = questions.get(detail, 0) + 1
            continue
        counts[kind] += 1
        for name, other in (('renamed', renamed(text)), ('wrapped', joined(definition, f'(let [z 1] {expression})'))):
            try:
                there = verdict(api, other)
                if there != (kind, detail):
                    told = shown(kind, detail)[1], shown(*there)[1]
                    told = told if told[0] != told[1] else (detail, there[1])     # alike as shown: show the values themselves
                    found.append((index, f'{name} differs: {text} gives {told[0]}, {other} gives {told[1]}'))
            except Exception as e:                   # noqa: BLE001
                found.append((index, f'{type(e).__name__} at {other}: {e}'))
        judge = judging(api, definition, (expression, known))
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
    return counts, questions, found


def run(api):
    """Every program examined, the programs split over the cores (api.spread); what it prints does not depend on how
    many there are: what was found in the order of the programs, the questions by count and then by name. Only when
    it crashes does it: each share stops at its own crash, so how many cases the guarantees saw before can differ."""
    programs = [(index, definition, expression) for index, (definition, expression) in enumerate(all_programs(api))]
    counts = {'error': 0, 'determined': 0, 'raised': 0}
    questions, found = {}, []
    for part_counts, part_questions, part_found in api.spread(examine, programs):
        for kind, n in part_counts.items():
            counts[kind] += n
        for question, n in part_questions.items():
            questions[question] = questions.get(question, 0) + n
        found += part_found
    found = [text for _, text in sorted(found, key=lambda place: place[0])]
    defined = sum(1 for _, definition, _ in programs if definition)
    numbered = sorted({number for _, number in api.SMALL if number} | {number for number, *_ in api.SMALL_TOP if number})
    tiers = ''.join(f', with a pattern of a block numbered {n} up to {min(n, NUMBERED, SIZE)}' for n in numbered)
    yield 'ok', (f'{len(programs)} programs up to {SIZE} nodes{tiers}, {defined} of them a definition and an expression that uses it, '
                 f'{TICKS} ticks each: {counts["error"]} with an error, {counts["determined"]} determined, '
                 f'{sum(questions.values())} not determined')
    yield 'ok', 'not determined because of: ' + ', '.join(f'{q} {n}' for q, n in sorted(questions.items(),
                                                                                    key=lambda kv: (-kv[1], api.by_number(kv[0]))))
    for pattern, need, limit in without_program(api):
        yield 'FOUND', f'no program holds the pattern {pattern}: it needs {need} nodes, its block allows {limit}'
    judged = sum(counts.values()) + sum(questions.values())
    if judged != len(programs):
        yield 'FOUND', (f'the verdicts do not add up: of {len(programs)} programs, {counts["error"]} have an error, '
                        f'{counts["determined"]} are determined, {sum(questions.values())} not determined and {counts["raised"]} '
                        f'raised, {judged} in all')
    for text in found[:12]:
        yield 'FOUND', text
    if len(found) > 12:
        yield 'FOUND', f'and {len(found) - 12} more'
