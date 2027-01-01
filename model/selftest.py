#!/usr/bin/env python3
"""selftest.py: build one defect at a time into a copy of the repository and see whether check reports it;
then make one change at a time and see whether risk gives it the right class; last, give spec.py
the command lines it once read wrong, mutation.py a note whose changes it must tell apart, and
mcp_server.py the lines a client writes.

A check that never fails shows nothing. Every defect below is something `spec.py check` exists
to find. The self-test fails when check stays silent about one of them, when it complains about
the unchanged copy, when `spec.py risk` puts a change into the wrong class, when the answer to
one of those command lines lacks the line or the lines it must hold, or when a defect or a change
cannot be built because the copy lacks what it needs: a skipped case checks nothing. The command lines read
the vault of the repository itself, or a copy with what the case plants first, and the line an
answer must hold rests on no rule of Fuga: the rules may change, the reading of a command line and
what a report counts in what was planted must not.

    python model/selftest.py [--sources DIR] [--jobs N] [--only WORD] [--part K/N] [-v]

--part K/N makes every N-th of the cases, defects, changes and command lines in this order, starting with the
K-th; the N parts together make each case once (ADR-0102).

A copy with a defect computes only what the defect can touch (ADR-0185). Where its model code and examples are
those of the copy without the defect, or where a driver must find it, check runs there with --no-examples;
otherwise with --examples-in, for the notes the two copies have otherwise, with the notes of a chapter among them,
and for those of the fixture. One defect, a line no example reaches, needs every example. Whatever check is asked
about a copy with a defect, it is also asked, once for all cases that ask the same, about the copy without it:
that one must pass, and only a line it does not get counts as the report of the defect. Where a case runs one
driver alone, the copy without the defect does not pass either, for guarantees go without a case; there only the
line counts. A case of risk that compares verdicts, and a call of mutation.py, keeps in its copies the examples of
the notes in which they differ and of the fixture; two calls about the limits of a change keep also those of the
first FOLDERS chapters, for there the examples must take much longer than loading. The unchanged copy itself runs all
drivers in every part that has a defect, and risk runs with --no-verdicts where both of its copies read the same;
`spec.py unchanged` tells which (ADR-0102).

What every vault holds is taken from the vault, the first note that fits (the first rule with a
diagnostic, the first sealed decision, …), so the defects keep working while the specification
grows. What a vault holds only for a while, the self-test brings along as its FIXTURE: a proposal
with code, a rule that waits for a decision, an interpretation, an open question and a box the
code stops at, an example the checker leaves open at that question, an entry under errata and
the document of a topic package. It plants the fixture into every copy, so the unchanged copy
shows that check accepts it. What only the running model shows (its verdicts on the small
programs, the delivery between islands, a code a finding carries) still comes from the model; a
stop the small programs reach is planted by the case that removes it. In every copy the small
programs go up to SIZE nodes only, never more than model/drivers/small.py names, and those with a
pattern of a block with a number up to NUMBERED nodes, never more than that number; the blocks small stay
only in the first BLOCKS chapters that have one and in the first with a definition, and of the corpus only the
files a case needs (ADR-0185). That is enough for every case to show what it must, and a case that needs more
is reported as missed. `check` itself runs them all, as many nodes as small.py and the blocks name. The copies live in the temporary folder of the
system and are removed afterwards; nothing is written into the repository. Standard library only.
"""
import sys

sys.dont_write_bytecode = True

import json                                          # noqa: E402
import os                                            # noqa: E402
import re                                            # noqa: E402
import shutil                                        # noqa: E402
import stat                                          # noqa: E402
import subprocess                                    # noqa: E402
import tempfile                                      # noqa: E402
import threading                                     # noqa: E402
from concurrent.futures import Future, ThreadPoolExecutor    # noqa: E402
from pathlib import Path                             # noqa: E402

REPO = Path(__file__).resolve().parent.parent
HISTORY = ('brainstorming', 'research')              # never changed by a defect, copied once per worker
FENCE = '`' * 3
NO_REPORT = 3600                                     # seconds check has for one copy; it needs minutes
SIZE = 4                                             # nodes of the small programs in every copy (ADR-0045)
NUMBERED = 3                                         # nodes of those with a pattern of a block with a number (ADR-0061)
STEPS = 2                                            # steps of the sequences in every copy (ADR-0134)
LINES = 1                                            # lines of the automata in every copy (ADR-0145)
FOLDERS = 8                                          # chapters whose examples a copy keeps in which they must take long (ADR-0185)
BLOCKS = 5                                           # chapters whose blocks small every copy keeps (ADR-0185)


class NotApplicable(Exception):
    """The copy holds nothing this defect could be built into."""


# ---- the fixture: what a vault holds only for a while, planted into every copy ----------------------

FIXTURE = {
    'docs/decisions/ADR-9999.md': f'''---
type: decision
id: ADR-9999
title: "Ein Vorschlag, den nur der Selbsttest kennt"
status: proposed
date: 2026-12-09
area: tooling
errata:
  - "2026-12-11, ADR-9999 Ein Vorschlag, den nur der Selbsttest kennt: statt „in jede seiner Kopien“ lies „in jede Kopie“"
  - "2026-12-11, ADR-9999 Ein Vorschlag, den nur der Selbsttest kennt: statt „den nur der Selbsttest kennt“ lies „den nur er kennt“"
---
# ADR-9999 Ein Vorschlag, den nur der Selbsttest kennt

`model/selftest.py` legt diese Notiz in jede seiner Kopien des Vaults; im Repository steht sie nicht. Solange ein Vorschlag nicht entschieden ist, trägt er seinen Code selbst.

## Vorschlag

> Diese Regel legt nur der Selbsttest an.

{FENCE}python
PROPOSED = 1
{FENCE}
''',
    'docs/spec/99-selftest.md': '''---
type: chapter
title: "Selbsttest"
status: draft
needs:
  - "[[00-foundations]]"
  - "[[20-expressions]]"
---
# Selbsttest

`model/selftest.py` legt dieses Kapitel mit seinen Notizen in jede seiner Kopien des Vaults; im Repository steht es nicht. Es hält, was ein Vault nur eine Zeit lang hat: was auf eine Entscheidung wartet, und einen Teil, der dem Modell fehlt.

> [!missing] selftest
> Ein Teil, der nur im Selbsttest fehlt.

![[SELFTEST-01]]

![[SELFTEST-02]]

![[NR-98]]
''',
    'docs/spec/99-selftest/SELFTEST-01.md': f'''---
type: rule
id: SELFTEST-01
title: "Eine Regel, die wartet"
status: proposed
decisions:
  - "[[ADR-9999]]"
---
# SELFTEST-01 Eine Regel, die wartet

> Diese Regel legt nur der Selbsttest an.

{FENCE}fuga clean value=1
1
{FENCE}

## Modell

{FENCE}python
@rule('SELFTEST-01')
def selftest_rule(facts):
    return []
{FENCE}
''',
    'docs/spec/99-selftest/SELFTEST-02.md': f'''---
type: rule
id: SELFTEST-02
title: "Eine Auslegung, die wartet"
status: interpretation
source: "model/selftest.py"
---
# SELFTEST-02 Eine Auslegung, die wartet

> Diese Auslegung kennt nur der Selbsttest.

Der Code bleibt an der Frage NR-98 und am Kasten `selftest` stehen:

{FENCE}pycon
>>> stop_at_question()
Traceback (most recent call last):
    ...
Unspecified: NR-98: nur im Selbsttest
>>> stop_at_box()
Traceback (most recent call last):
    ...
NotModelled: selftest: nur im Selbsttest
{FENCE}

Ein Programm mit dem Kopf `selftest` lässt schon der Prüfer an der Frage NR-98 offen:

{FENCE}fuga clean open=NR-98
(selftest)
{FENCE}

## Modell

{FENCE}python
def stop_at_question():
    open_question('NR-98', 'nur im Selbsttest')


def stop_at_box():
    not_modelled('selftest', 'nur im Selbsttest')


@scanner('selftest')
def leave_open_at_question(node, scope, owner, facts):
    leave_open(facts, 'NR-98', 'nur im Selbsttest')
{FENCE}
''',
    'docs/brainstorming/packages/selftest.md': '''# Ein Paket, das nur der Selbsttest kennt

`model/selftest.py` legt dieses Dokument in jede seiner Kopien; im Repository steht es nicht.

Diesen Satz schlägt nur ein Paket des Selbsttests vor.
''',
    'docs/spec/99-selftest/NR-98.md': '''---
type: question
id: NR-98
title: "Eine Frage, die nur der Selbsttest stellt"
status: open
---
# NR-98 Eine Frage, die nur der Selbsttest stellt

> Was der Selbsttest fragt, beantwortet keine Entscheidung.
''',
}


# ---- helpers the defects use ----------------------------------------------------------------

def notes(root, kind=None, having=None):
    """Paths of the notes of a type the repository holds, optionally only those whose text matches a pattern; never the fixture."""
    out = []
    for path in sorted((root / 'docs').rglob('*.md')):
        parts = path.relative_to(root / 'docs').parts
        if any(p in HISTORY or p.startswith(('.', '_')) for p in parts) or path.relative_to(root).as_posix() in FIXTURE:
            continue
        text = path.read_text(encoding='utf-8')
        if kind and not re.search(rf'^type: {kind}\s*$', text, re.M):
            continue
        if having and not re.search(having, text, re.M):
            continue
        out.append(path)
    return out


def one(root, kind=None, having=None):
    found = notes(root, kind, having)
    if not found:
        raise NotApplicable(f'no {kind or "note"} with {having!r}' if having else f'no {kind}')
    return found[0]


def planted(root, name):
    """A note of the fixture."""
    return root / next(rel for rel in FIXTURE if Path(rel).stem == name)


def sub(path, pattern, repl, count=1):
    text = path.read_text(encoding='utf-8')
    new, done = re.subn(pattern, repl, text, count=count, flags=re.M)
    if not done:
        raise NotApplicable(f'{path.name} has no {pattern!r}')
    path.write_text(new, encoding='utf-8')


def small_world(root):
    """The small programs of the copy go up to SIZE nodes, or fewer where its small.py names fewer: then a
    small.py that names fewer nodes than a case needs still fails the self-test. Those with a pattern of a block
    with a number go up to NUMBERED nodes; small.py keeps them below the number of the block (ADR-0061). The
    sequences of its sequences.py have up to STEPS steps, or fewer where it names fewer, and the automata of its
    states.py up to LINES lines. The blocks small stay in the first BLOCKS chapters that have one and in the first with
    a definition, and of the corpus stays what few_files leaves (ADR-0185)."""
    sub(root / 'model' / 'drivers' / 'small.py', r'^SIZE = (\d+)', lambda m: f'SIZE = {min(SIZE, int(m.group(1)))}')
    sub(root / 'model' / 'drivers' / 'small.py', r'^NUMBERED = \w+', f'NUMBERED = {NUMBERED}')
    sub(root / 'model' / 'drivers' / 'sequences.py', r'^SIZE = (\d+)', lambda m: f'SIZE = {min(STEPS, int(m.group(1)))}')
    sub(root / 'model' / 'drivers' / 'states.py', r'^SIZE = (\d+)', lambda m: f'SIZE = {min(LINES, int(m.group(1)))}')


    kept, tops = 0, 0
    for chapter in notes(root, 'chapter', rf'^{FENCE}small'):
        top = re.search(rf'^{FENCE}small top', chapter.read_text(encoding='utf-8'), re.M) is not None
        if kept < BLOCKS or top and not tops:
            kept, tops = kept + 1, tops + top
        else:
            drop_blocks(chapter, r'small\b')
    few_files(root)


def few_files(root):
    """Leave of the corpus in the copy the files a case names: the first program, the last one and those before the
    thirteenth that no entry under expects names, the error cases, and the file that finds something in a module it uses,
    with every module it reaches. The entries of the others go with them (ADR-0185)."""
    home = root / 'docs' / 'brainstorming'
    texts = {path.relative_to(home).as_posix(): path.read_text(encoding='utf-8')
             for folder in ('korpus', 'probe') for path in (home / folder).rglob('*.fuga')}
    kept = {name for name in texts if name.startswith('korpus/fehler/')} | {PROGRAM, HINTED, LAST, *unnamed_programs(REPO)[:13]}
    todo, seen = [USED[1]], set()
    while todo:
        name = todo.pop()
        if name in texts and name not in seen:
            seen.add(name)
            uses = set(re.findall(r'[^\s()\[\]]+', ' '.join(re.findall(r'^\(use ([^\n]*)', texts[name], re.M))))
            todo += [other for other, text in texts.items() if uses & set(re.findall(r'^\(module ([^\s()]+)', text, re.M))]
    for name in texts.keys() - kept - seen:
        (home / name).unlink()
    for path in (root / 'docs' / 'decisions').glob('ADR-*.md'):
        text = path.read_text(encoding='utf-8')
        entries = re.search(r'^expects:\n((?:  - [^\n]*\n)+)', text, re.M)
        if entries:
            held = [line for line in entries.group(1).splitlines(True) if line.split('"')[1].split(' ')[0] in kept | seen]
            path.write_text(text.replace(entries.group(0), 'expects:\n' + ''.join(held) if held else ''), encoding='utf-8')


def append(path, text):
    path.write_text(path.read_text(encoding='utf-8').rstrip('\n') + '\n' + text + '\n', encoding='utf-8')


def drop_blocks(path, info):
    """Remove every fenced block whose first line matches the pattern."""
    sub(path, rf'^{FENCE}{info}[^\n]*\n(?:(?!{FENCE})[^\n]*\n)*{FENCE}\n?', '', count=0)


def chapter_of(root, note):
    for chapter in notes(root, 'chapter'):
        if re.search(rf'^!\[\[{re.escape(note.stem)}\]\]', chapter.read_text(encoding='utf-8'), re.M):
            return chapter
    raise NotApplicable(f'{note.stem} is embedded nowhere')


def after_def(path, decorator, body):
    """Insert lines as the first statements of the function under a decorator; {0} is its first parameter."""
    sub(path, rf'^(@{decorator}\([^\n]*\n(?:@[^\n]*\n)*def \w+\((\w+)[^\n]*:\n)', lambda m: m.group(1) + body.format(m.group(2)))


def programs(root):
    """The programs of the corpus under korpus/, as the corpus driver names and orders them."""
    home = root / 'docs' / 'brainstorming'
    return [path.relative_to(home).as_posix() for path in sorted((home / 'korpus').rglob('*.fuga'))
            if ';; ERWARTET:' not in path.read_text(encoding='utf-8')]


def unnamed_programs(root):
    """The programs of the corpus, as the corpus driver names and orders them, that no entry under expects names (ADR-0037)."""
    named = set()
    for path in (root / 'docs' / 'decisions').glob('ADR-*.md'):
        block = re.search(r'^expects:\n((?:  - [^\n]*\n)+)', path.read_text(encoding='utf-8'), re.M)
        named.update(re.findall(r'^  - "(\S+)', block.group(1), re.M) if block else ())
    return [name for name in programs(root) if name not in named]


def first_program(root):
    """The first program of the corpus that no entry under expects names."""
    for name in unnamed_programs(root):
        return name
    raise NotApplicable('no program in the corpus that no entry under expects names')


def first_hint(root):
    """The first file under korpus/ whose line ;; ERWARTET: names a hint, and that hint."""
    home = root / 'docs' / 'brainstorming'
    for path in sorted((home / 'korpus').rglob('*.fuga')):
        hint = re.search(r'^;; ERWARTET: \w+ (W-[A-Z]+-\d+)', path.read_text(encoding='utf-8'), re.M)
        if hint:
            return path.relative_to(home).as_posix(), hint.group(1)
    raise NotApplicable('no file of the corpus expects a hint')


def expecting(root):
    """What an entry under expects needs (ADR-0037): a decided decision, a rule with a diagnostic that names it, its code, a program."""
    for path in notes(root, 'rule', r'^diagnostic: E-'):
        text = path.read_text(encoding='utf-8')
        named = re.search(r'^decisions:\n((?:  - [^\n]*\n)+)', text, re.M)
        for name in re.findall(r'\[\[(ADR-\d+)\]\]', named.group(1) if named else ''):
            decision = root / 'docs' / 'decisions' / f'{name}.md'
            if decision.is_file() and re.search(r'^status: decided\s*$', decision.read_text(encoding='utf-8'), re.M):
                return name, path.stem, re.search(r'^diagnostic: (E-\S+)', text, re.M).group(1), first_program(root)
    raise NotApplicable('no rule with a diagnostic that names a decided decision')


try:
    DECISION, RULE, CODE, PROGRAM = expecting(REPO)
except NotApplicable:
    DECISION = RULE = CODE = PROGRAM = '?'
try:
    HINTED, HINT = first_hint(REPO)
except NotApplicable:
    HINTED = HINT = '?'
LAST = (unnamed_programs(REPO) or ['?'])[-1]    # the last program that no entry names: the defect's entry is its only one


def expect(root, *entries, decision=None):
    """Entries under expects of a decision, the one expecting() found in the repository unless named (a risk case's copy has no corpus)."""
    if DECISION == '?':
        raise NotApplicable('no rule with a diagnostic that names a decided decision')
    sub(root / 'docs' / 'decisions' / f'{decision or DECISION}.md', r'^(status: \w+\s*\n)',
        lambda m: m.group(1) + 'expects:\n' + ''.join(f'  - "{e}"\n' for e in entries))


def other_decided(root):
    """A decided decision other than the one expecting() found."""
    for path in sorted((root / 'docs' / 'decisions').glob('ADR-*.md')):
        if path.stem != DECISION and re.search(r'^status: decided\s*$', path.read_text(encoding='utf-8'), re.M):
            return path.stem
    raise NotApplicable('no second decided decision')


def report(root, *lines):
    """The first rule with code reports CODE in these lines of every program."""
    after_def(one(root, 'rule', r'^@rule\('), 'rule', ''.join(f"    yield Finding('{CODE}', {n}, 'selftest')\n" for n in lines))


# ---- the defects: (what is wrong, how to build it in, what check must say, which drivers run) ---------
# True runs all drivers, False none, the file name of a driver that driver alone. A defect of the corpus need not wait
# minutes for the small programs; without them the guarantees fail for want of a case, so for it only its line counts.

def unchanged(root):
    pass


def no_title(root):
    sub(one(root, 'rule'), r'^title:[^\n]*\n', '')


def id_differs(root):
    sub(one(root, 'rule'), r'^id: (\S+)', r'id: \g<1>9')


def question_named(root, name):
    """A question of this name beside the one of the fixture, open, with a wording; its id is its name."""
    chapter = planted(root, '99-selftest')
    (chapter.parent / chapter.stem / f'{name}.md').write_text(
        f'---\ntype: question\nid: {name}\ntitle: "Eine Frage mit anderer Nummer"\nstatus: open\n---\n'
        f'# {name} Eine Frage mit anderer Nummer\n\n> Was der Selbsttest fragt, beantwortet keine Entscheidung.\n', encoding='utf-8')
    sub(chapter, r'^!\[\[NR-98\]\]$', f'![[NR-98]]\n\n![[{name}]]')


def question_four_digits(root):
    # ADR-0095 sentence 2: two digits, or three without a leading zero
    question_named(root, 'NR-1000')


def question_leading_zero(root):
    # a second way to write NR-99
    question_named(root, 'NR-099')


def unknown_status(root):
    sub(one(root, 'rule'), r'^status: \w+', 'status: done')


def no_type(root):
    sub(one(root, 'term'), r'^type:[^\n]*\n', '')


def dead_link(root):
    append(one(root, 'page'), 'Siehe [[NO-SUCH-NOTE]].')


def name_twice(root):
    rule = one(root, 'rule')
    shutil.copy(rule, root / 'docs' / 'glossary' / rule.name)


def embedded_nowhere(root):
    rule = one(root, 'rule')
    sub(chapter_of(root, rule), rf'^!\[\[{re.escape(rule.stem)}\]\]\n', '')


def embedded_twice(root):
    rule = one(root, 'rule')
    home = chapter_of(root, rule)
    other = next((c for c in notes(root, 'chapter') if c != home), None)
    if other is None:
        raise NotApplicable('only one chapter')
    append(other, f'\n![[{rule.stem}]]')


def wrong_folder(root):
    rule = one(root, 'rule')
    other = next((d for d in sorted((root / 'docs' / 'spec').iterdir()) if d.is_dir() and d != rule.parent), None)
    if other is None:
        raise NotApplicable('only one chapter folder')
    shutil.move(str(rule), str(other / rule.name))


def needs_emptied(root):
    chapter = notes(root, 'chapter', r'^needs:\n  - ')[-1:]
    if not chapter:
        raise NotApplicable('no chapter that needs another')
    sub(chapter[0], r'^needs:\n(?:  - [^\n]*\n)+', 'needs: []\n')


def needs_nothing_real(root):
    sub(one(root, 'chapter', r'^needs:\n  - '), r'^needs:\n', 'needs:\n  - "[[99-nothing]]"\n')


def superseded_alone(root):
    sub(one(root, 'decision', r'^status: decided'), r'^status: decided', 'status: superseded')


def superseded_but_named(root):
    rule = one(root, 'rule', r'^decisions:[^\n]*\n?[^\n]*\[\[ADR-\d{4}\]\]')
    name = re.search(r'\[\[(ADR-\d{4})\]\]', rule.read_text(encoding='utf-8')).group(1)
    sub(root / 'docs' / 'decisions' / f'{name}.md', r'^status: \w+', 'status: superseded')


def code_in_decided(root):
    sub(planted(root, 'ADR-9999'), r'^status: \w+', 'status: decided')


def sealed_text_changed(root):
    append(one(root, 'decision', r'^seal:'), 'Nachtrag.')


def not_sealed(root):
    sub(one(root, 'decision', r'^seal:'), r'^seal:[^\n]*\n', '')


def sealed_too_early(root):
    sub(planted(root, 'ADR-9999'), r'^status: proposed\n', 'status: proposed\nseal: "sha256-0123456789abcdef"\n')


def value_wrong(root):
    sub(one(root, 'rule', rf'^{FENCE}fuga[^\n]*value='), rf'^({FENCE}fuga[^\n]*value=\S+)', r'\g<1>9')


def value_expected_to_lack(root):
    """An example whose first value= says that the program has none in that tick (ADR-0126), where it has one."""
    sub(one(root, 'rule', rf'^{FENCE}fuga clean value=1\b'), rf'^({FENCE}fuga clean value=)1\b', r'\g<1>_')


def hole_not_named(root):
    """An example with a hole that names no unfinished= (ADR-0126)."""
    append(planted(root, 'SELFTEST-02'), f'\n{FENCE}fuga clean value=1\n(let [a 1 b (+ a _)] a)\n{FENCE}')


def hole_named_too_often(root):
    """An example that names a hole where the program has none (ADR-0126)."""
    append(planted(root, 'SELFTEST-02'), f'\n{FENCE}fuga clean value=1 unfinished=1\n1\n{FENCE}')


def effects_wrong(root):
    sub(one(root, 'rule', rf'^{FENCE}fuga[^\n]*effects='), rf'^({FENCE}fuga[^\n]*effects=)\S+', r'\g<1>9->p')


def line_wrong(root):
    sub(one(root, 'rule', rf'^{FENCE}fuga[^\n]*finding=[\w-]+@\d'), rf'^({FENCE}fuga[^\n]*finding=[\w-]+@)(\d+)', lambda m: m.group(1) + str(int(m.group(2)) + 7))


def size_wrong(root):
    """An example whose value shows its size names another size (ADR-0062): check must pass the size to the model."""
    sub(one(root, 'rule', rf'^{FENCE}fuga[^\n]*value=\d+x\d+\[[^\n]*size=\d+x\d+'),
        rf'^({FENCE}fuga[^\n]*value=\d+x\d+\[[^\n]*size=\d+x)\d+', r'\g<1>9')


def size_not_bxh(root):
    sub(one(root, 'rule', rf'^{FENCE}fuga[^\n]*size=\d+x\d+'), rf'^({FENCE}fuga[^\n]*size=\d+)x(\d+)', r'\g<1>*\g<2>')


def size_dropped_at_output(root):
    """An example that writes main with output loses its size=: without it main has no reference size (ADR-0062), even with an output."""
    shown = rf'{FENCE}fuga clean value=\(\) effects=\S+->main'
    sub(one(root, 'rule', rf'^{shown} size=\d+x\d+'), rf'^({shown}) size=\d+x\d+', r'\g<1>')


def error_without_its_stop(root):
    """An example with an error and a stop, where the checker finds the error and does not stop (ADR-0110)."""
    append(planted(root, 'SELFTEST-02'), f'\n{FENCE}fuga finding=E-FORM-02@1 open=NR-98\n(if true)\n{FENCE}')


def stop_without_its_error(root):
    """An example that names only the stop of a program that has an error too (ADR-0110)."""
    append(planted(root, 'SELFTEST-02'), f'\n{FENCE}fuga open=NR-98\n(if (selftest))\n{FENCE}')


def unknown_attribute(root):
    sub(one(root, 'rule', rf'^{FENCE}fuga clean'), rf'^{FENCE}fuga clean', f'{FENCE}fuga cleann')


def no_trigger(root):
    rule = one(root, 'rule', r'^diagnostic: \S')
    code = re.search(r'^diagnostic: (\S+)', rule.read_text(encoding='utf-8'), re.M).group(1)
    drop_blocks(rule, rf'fuga[^\n]*finding=[^\n]*{re.escape(code)}')


def no_clean(root):
    drop_blocks(one(root, 'rule', r'^diagnostic: \S'), r'fuga[^\n]*\bclean\b')


def no_origin(root):
    rule = one(root, 'rule', r'^(source|decisions):')
    text = re.sub(r'^source:[^\n]*\n', '', rule.read_text(encoding='utf-8'), flags=re.M)
    rule.write_text(re.sub(r'^decisions:[^\n]*\n(?:  - [^\n]*\n)*', '', text, flags=re.M), encoding='utf-8')


def wording_changed(root):
    sub(one(root, 'rule', r'^status: (decided|proposed)'), r'^(> [^\n]*)', r'\g<1> Immer.')


def interpretation_as_decided(root):
    sub(planted(root, 'SELFTEST-02'), r'^status: interpretation', 'status: proposed')


def source_cites_nothing(root):
    sub(one(root, 'rule', r'^source: "?kern [\d.]+ Nr\. \d+'), r'^(source: "?kern [\d.]+ Nr\. )\d+', r'\g<1>999')


def wording_only_in_a_package(root):
    # ADR-0043 sentence 10: the documents of topic packages are no source of wording
    rule = planted(root, 'SELFTEST-01')
    sub(rule, r'^> [^\n]*', '> Diesen Satz schlägt nur ein Paket des Selbsttests vor.')
    sub(rule, r'^(status: \w+\n)', r'\g<1>source: "brainstorming/packages/selftest.md"\n')


def erratum_without_form(root):
    sub(planted(root, 'ADR-9999'), r'^(errata:\n  - )"[^\n]*', r'\g<1>"Tippfehler"')


def errata_in_one_line(root):
    sub(planted(root, 'ADR-9999'), r'^errata:\n  - ("[^\n]*)', r'errata: [\g<1>]')


def erratum_not_indented(root):
    sub(planted(root, 'ADR-9999'), r'^  - ("2026-12-11, ADR-9999)', r'- \g<1>')


def erratum_heading_missing(root):
    sub(planted(root, 'ADR-9999'), r'^(errata:\n  - "2026-12-11, )[^:\n]*', r'\g<1>Begründung')


def erratum_heading_twice(root):
    append(planted(root, 'ADR-9999'), '\n# ADR-9999 Ein Vorschlag, den nur der Selbsttest kennt\n\nNoch einmal.')


def erratum_text_missing(root):
    sub(planted(root, 'ADR-9999'), r'statt „in jede seiner Kopien“', 'statt „in alle seine Kopien“')


def erratum_text_twice(root):
    sub(planted(root, 'ADR-9999'), r'Solange ein Vorschlag', 'Auch in jede seiner Kopien. Solange ein Vorschlag')


def cover(path, *entries):
    """Entries under covers of a decision (ADR-0078 sentence 1)."""
    sub(path, r'^(status: \w+\s*\n)', lambda m: m.group(1) + 'covers:\n' + ''.join(f'  - "{e}"\n' for e in entries))


def covers_no_sentence(root):
    # ADR-0078 sentence 3: kern.md has no section 99; the entry stands at a proposal, which check reads too
    cover(planted(root, 'ADR-9999'), 'kern 99 Nr. 1 [[SELFTEST-01]]')


def covers_a_question(root):
    cover(planted(root, 'ADR-9999'), 'kern 2 Nr. 1 [[NR-98]]')


def covers_an_interpretation(root):
    cover(planted(root, 'ADR-9999'), 'kern 2 Nr. 1 [[SELFTEST-02]]')


def covers_a_decision(root):
    # a note that is proposed, but no rule, guarantee or assumption
    cover(planted(root, 'ADR-9999'), 'kern 2 Nr. 1 [[ADR-9999]]')


def covers_without_a_rule(root):
    cover(planted(root, 'ADR-9999'), 'kern 2 Nr. 1')


def covers_twice(root):
    cover(planted(root, 'ADR-9999'), 'kern 2 Nr. 1 [[SELFTEST-01]]', 'kern 2 Nr. 1 [[SELFTEST-01]]')


def put_outside(path, *entries):
    """Entries under outside of a decision (ADR-0106 W1)."""
    sub(path, r'^(status: \w+\s*\n)', lambda m: m.group(1) + 'outside:\n' + ''.join(f'  - "{e}"\n' for e in entries))


def outside_no_sentence(root):
    # ADR-0106 W3: kern.md has no section 99; the entry stands at a proposal, which check reads too
    put_outside(planted(root, 'ADR-9999'), 'kern 99 Nr. 1 [[SELFTEST-01]]')


def outside_a_question(root):
    put_outside(planted(root, 'ADR-9999'), 'kern 2 Nr. 1 [[NR-98]]')


def outside_without_a_rule(root):
    put_outside(planted(root, 'ADR-9999'), 'kern 2 Nr. 1')


def outside_twice(root):
    put_outside(planted(root, 'ADR-9999'), 'kern 2 Nr. 1 [[SELFTEST-01]]', 'kern 2 Nr. 1 [[SELFTEST-01]]')


def outside_and_covers(root):
    path = planted(root, 'ADR-9999')
    cover(path, 'kern 2 Nr. 1 [[SELFTEST-01]]')
    put_outside(path, 'kern 2 Nr. 1 [[SELFTEST-01]]')


def syntax_error(root):
    sub(one(root, 'rule', r'^def \w+\('), r'^def (\w+)\(', r'def \g<1>((')


def rule_raises(root):
    after_def(one(root, 'rule', r'^@rule\('), 'rule', "    raise KeyError('selftest')\n")


def line_unreached(root):
    after_def(one(root, 'rule', r'^@rule\('), 'rule', '    if {0} is None:\n        return\n')


def forbidden_import(root):
    sub(one(root, 'chapter', rf'^{FENCE}python'), rf'^{FENCE}python\n', f'{FENCE}python\nimport os\n')


def question_deleted(root):
    planted(root, 'NR-98').unlink()


def box_removed(root):
    sub(planted(root, '99-selftest'), r'^> \[!missing\][^\n]*\n(?:>[^\n]*\n)*', '')


def guarantee_without_function(root):
    sub(one(root, 'guarantee', r'^@guarantee\('), r'^@guarantee\([^\n]*\n', '')


def conventions_forget(root):
    sub(root / 'docs' / 'conventions.md', r'`dropped`', 'dropped', count=0)


def skill_without_file(root):
    (root / '.claude' / 'skills' / 'empty-skill').mkdir(parents=True)


def skill_not_listed(root):
    skills = root / '.claude' / 'skills'
    first = sorted(p for p in skills.iterdir() if p.is_dir())[0]
    shutil.copytree(first, skills / 'extra-skill')
    sub(skills / 'extra-skill' / 'SKILL.md', r'^name: \S+', 'name: extra-skill')


def skill_listed_only(root):
    skills = root / '.claude' / 'skills'
    shutil.rmtree(sorted(p for p in skills.iterdir() if p.is_dir())[0])


def skill_name_differs(root):
    skills = root / '.claude' / 'skills'
    sub(sorted(skills.glob('*/SKILL.md'))[0], r'^name: \S+', 'name: another-name')


def path_does_not_exist(root):
    append(root / 'AGENTS.md', 'See `docs/nowhere/file.md`.')


def engine_path_does_not_exist(root):
    append(root / 'AGENTS.md', 'See `engine/nowhere/file.rs`.')


def spike_path_does_not_exist(root):
    clear(root / 'spikes')                           # also while there is no spike: only the folder spikes/ itself is spared
    append(root / 'AGENTS.md', 'See `spikes/nowhere/src/main.rs`.')


def command_does_not_exist(root):
    append(root / 'AGENTS.md', 'Run `python model/spec.py frobnicate`.')


def folder_not_in_map(root):
    (root / 'docs' / 'misc').mkdir()


def folder_named_outside_map(root):
    (root / 'docs' / 'misc').mkdir()
    append(root / 'AGENTS.md', 'See `docs/misc/`.')


def folder_named_in_second_column(root):
    (root / 'docs' / 'misc').mkdir()
    sub(root / 'AGENTS.md', r'^(\| `docs/glossary/` \| )', r'\1`docs/misc/` holds the rest; ')


def map_row_missing(root):
    """The prose over the map and rule 30 still name `engine/`."""
    sub(root / 'AGENTS.md', r'^\| `engine/` \|[^\n]*\n', '')


def map_heading_renamed(root):
    sub(root / 'AGENTS.md', r'^## Where things belong$', '## Where things go')


def claude_md_own_text(root):
    append(root / 'CLAUDE.md', 'Always answer in French.')


def claude_md_missing(root):
    (root / 'CLAUDE.md').unlink()


def skills_copy_differs(root):
    shutil.copytree(root / '.claude' / 'skills', root / '.agents' / 'skills')
    append(sorted((root / '.agents' / 'skills').glob('*/SKILL.md'))[0], 'Edited only here.')


def role(root):
    return sorted((root / '.claude' / 'agents').glob('*.md'))[0]


def role_preloads_nothing(root):
    sub(role(root), r'^  - \S+', '  - no-such-skill')


def role_not_named(root):
    first = role(root)
    (first.parent / 'extra.md').write_text(first.read_text(encoding='utf-8').replace(f'name: {first.stem}', 'name: extra'), encoding='utf-8')


def role_unknown_model(root):
    sub(role(root), r'^model: \S+', 'model: strongest')


def settings_broken(root):
    append(root / '.claude' / 'settings.json', '}')


def foreign_skill(root):
    return sorted(p.parent for p in (root / '.claude' / 'skills').glob('obsidian-*/SKILL.md'))[0]


def foreign_skill_edited(root):
    append(foreign_skill(root) / 'SKILL.md', 'Edited here.')


def foreign_skill_grows(root):
    (foreign_skill(root) / 'NOTES.md').write_text('Added here.\n', encoding='utf-8')


def notice_forgets(root):
    sub(root / 'THIRD-PARTY.md', r'[0-9a-f]{40}', 'unknown')


def driver_skips_guarantees(root):
    sub(root / 'model' / 'drivers' / 'small.py', r"about == 'tick'", "about == 'tock'")


def guarantee_fails(root):
    after_def(one(root, 'guarantee', r'^@guarantee\('), 'guarantee', '    return False\n')


def driver_skips_program_guarantees(root):
    sub(root / 'model' / 'drivers' / 'small.py', r"about == 'program'", "about == 'programme'")


def program_guarantee_fails(root):
    after_def(one(root, 'guarantee', r"^@guarantee\('ZS-\d\d', 'program'\)"), 'guarantee', '    return False\n')


def program_guarantee_raises(root):
    after_def(one(root, 'guarantee', r"^@guarantee\('ZS-\d\d', 'program'\)"), 'guarantee', "    raise LookupError('planted')\n")


def small_program_without_end(root):
    after_def(one(root, 'guarantee', r"^@guarantee\('ZS-\d\d', 'program'\)"), 'guarantee',
              "    while {0} == '(+ 1 1)':\n        pass\n")


def program_guarantee_never_compares(root):
    after_def(one(root, 'guarantee', r"^@guarantee\('ZS-\d\d', 'program'\)"), 'guarantee', '    return None\n')


def tick_guarantee_answers_none(root):
    # only a guarantee about whole programs leaves a case uncompared; for any other, None is a violation
    after_def(one(root, 'guarantee', r"^@guarantee\('[A-Z]+-\d\d', 'tick'\)"), 'guarantee', '    return None\n')


def reading_guarantee_answers_none(root):
    after_def(one(root, 'guarantee', r"^@guarantee\('[A-Z]+-\d\d', 'reading'\)"), 'guarantee', '    return None\n')


def guarantee_fails_after_definition(root):
    # only where more than one form stands on the top level: among the small programs, a definition before its expression
    after_def(one(root, 'guarantee', r"^@guarantee\('[A-Z]+-\d\d', 'tick'\)"), 'guarantee', '    if len({0}) > 1:\n        return False\n')


def small_word_unknown(root):
    sub(one(root, 'chapter', rf'^{FENCE}small top\n'), rf'^{FENCE}small top\n', f'{FENCE}small top5\n')


def pattern_without_program(root):
    # a pattern with as many {} as the number of its block: it needs one node more than the block allows (ADR-0061)
    sub(one(root, 'chapter', rf'^{FENCE}small \d+\n'), rf'^({FENCE}small (\d+)\n)',
        lambda m: m.group(1) + '(selftest' + ' {}' * int(m.group(2)) + ')\n')


def floats_where_p_stands(root):
    # a program in which the name p stands gives its Int values as Floats. Python calls 1 and 1.0 equal and the model
    # shows them apart, so only a comparison that asks both sees that the renamed program differs (ADR-0061)
    sub(one(root, 'rule', r'^def run_program\('), r'^def run_program\((\w+), (\w+)\):\n',
        lambda m: (f'def run_program({m.group(1)}, {m.group(2)}):\n'
                   f'    return [float(v) if is_int(v) and "text=\'p\'" in repr({m.group(1)}) else v\n'
                   f'            for v in run_program_as_given({m.group(1)}, {m.group(2)})]\n\n\n'
                   f'def run_program_as_given({m.group(1)}, {m.group(2)}):\n'))


def small_without_space(root):
    # a block small 5 written without the space: spec.py reads it as a block of the language small5 (ADR-0066)
    sub(one(root, 'chapter', rf'^{FENCE}small \d+\n'), rf'^{FENCE}small (\d+)\n', lambda m: f'{FENCE}small{m.group(1)}\n')


def small_after_space(root):
    # a space before small: spec.py reads a block without a language whose words are small 5 (ADR-0066)
    sub(one(root, 'chapter', rf'^{FENCE}small \d+\n'), rf'^{FENCE}small (\d+)\n', lambda m: f'{FENCE} small {m.group(1)}\n')


def share_lost(root):
    # the result of the last share goes missing on its way back to run (ADR-0065)
    sub(root / 'model' / 'drivers' / 'small.py', r'api\.spread\(examine, programs\)', 'api.spread(examine, programs)[:-1]')


def stage_word_unknown(root):
    # a line ;; === with a word that is neither restart nor swap (ADR-0076)
    sub(one(root, 'rule', r'^;; === swap \d'), r'^;; === swap', ';; === swop')


def script_word_unknown(root):
    # a line ;; @ of a script whose word names nothing of the program (ADR-0091)
    sub(one(root, 'rule', r'^;; @ \d+ \w'), r'^;; @ (\d+) [^ ]+', r';; @ \1 nirgends')


def script_source_unknown(root):
    # a line ;; @ of a script with a source that its Bindings do not have (ADR-0170)
    sub(one(root, 'rule', r'^;; @ \d+ \w+ \(midi-cc'), r'^(;; @ \d+ \w+) \(midi-cc \d+\)', r'\1 (midi-cc 127)')


def versions_run_as_one(root):
    # small.py runs a block with versions as if it were one program (ADR-0076)
    sub(root / 'model' / 'drivers' / 'small.py', r"session = getattr\(api, 'run_session', None\)", 'session = None')


def error_everywhere(root):
    after_def(one(root, 'rule', r'^@rule\('), 'rule', "    yield Finding('E-SELFTEST-01', 1, 'selftest')\n")


def other_code(root):
    sub(one(root, 'rule', r"Finding\('E-KAUSAL-01'"), r"Finding\('E-KAUSAL-01'", "Finding('E-KAUSAL-09'")


def corpus_crashes(root):
    sub(one(root, 'chapter', r'^def scan\('), r'^(def scan\([^\n]*\n    """[^\n]*"""\n)',
        lambda m: m.group(1) + "    if is_call(node) and node.items[0].text == 'module':\n        raise KeyError('selftest')\n")


def module_head_dropped(root):
    """A block of an example whose second module has no (module …): no use can reach it, and check must say so (ADR-0075)."""
    sub(one(root, 'rule', r'^;; ---\n\(module '), r'^(;; ---\n)\(module [^\n]*\n', r'\g<1>')


def used_module_entry(root):
    """An entry under expects for a finding that stands in a file the named file reaches over use (ADR-0075): the
    expression at the top level of a module that is not the root module (MOD-25). Its file is one that no other entry
    of a decided decision names, so that the line of the driver for that file names this entry alone."""
    decided = []
    for path in sorted((root / 'docs' / 'decisions').glob('ADR-*.md')):
        text = path.read_text(encoding='utf-8')
        if re.search(r'^status: decided\s*$', text, re.M):
            decided.append((path, text))
    named = [m.group(1) for _, text in decided for m in re.finditer(r'^  - "(\S+) (?:E-\S+@\d+|none) \[\[', text, re.M)]
    for path, text in decided:
        for found in re.finditer(r'^  - "(\S+) (E-MODUL-03)@(\d+) \[\[(MOD-25)\]\]"', text, re.M):
            if named.count(found.group(1)) == 1:
                return (path.stem,) + found.groups()
    raise NotApplicable('no entry under expects of a decided decision for E-MODUL-03 from MOD-25 whose file no other entry names')


try:
    USED = used_module_entry(REPO)
except NotApplicable:
    USED = ('?',) * 5


def finding_not_at_use(root):
    """The corpus driver reports a finding of a used file in the line of the block, not at the use (ADR-0075 sentence 3)."""
    used_module_entry(root)
    sub(root / 'model' / 'drivers' / 'korpus.py', r'f\.code, first\[part\[1\]\]', 'f.code, f.line')


def expected_error_missing(root):
    expect(root, f'{PROGRAM} {CODE}@1 [[{RULE}]]')


def expected_error_elsewhere(root):
    expect(root, f'{PROGRAM} {CODE}@2 [[{RULE}]]')
    report(root, 1)


def expected_error_and_another(root):
    expect(root, f'{PROGRAM} {CODE}@1 [[{RULE}]]')
    report(root, 1, 2)


def entry_without_form(root):
    expect(root, f'{PROGRAM} {CODE} [[{RULE}]]')


def entry_spelled_otherwise(root):
    expect(root, f'./{PROGRAM} {CODE}@1 [[{RULE}]]')


def entry_of_another_rule(root):
    expect(root, f'{PROGRAM} {CODE}@1 [[SELFTEST-01]]')


def entry_with_another_code(root):
    expect(root, f'{PROGRAM} E-SELFTEST-01@1 [[{RULE}]]')


def entry_none_beside_code(root):
    expect(root, f'{PROGRAM} {CODE}@1 [[{RULE}]]', f'{PROGRAM} none [[{RULE}]]')


def entry_none_beside_a_code_elsewhere(root):
    # the code comes from another decided decision, and is a defect of its own there: the none counts against it all the same
    expect(root, f'{PROGRAM} none [[{RULE}]]')
    expect(root, f'{PROGRAM} {CODE}@1 [[{RULE}]]', decision=other_decided(root))


def entry_of_a_proposal(root):
    # the entry would hold if the decision were decided; as a proposal it counts for nothing
    expect(root, f'{PROGRAM} {CODE}@1 [[{RULE}]]')
    sub(root / 'docs' / 'decisions' / f'{DECISION}.md', r'^status: decided', 'status: proposed')
    report(root, 1)


def entry_of_a_superseded_decision(root):
    # the entry would hold if the decision were still decided; once superseded it counts no more
    expect(root, f'{PROGRAM} {CODE}@1 [[{RULE}]]')
    sub(root / 'docs' / 'decisions' / f'{DECISION}.md', r'^status: decided', 'status: superseded')
    report(root, 1)


def expected_error_after_twelve(root):
    # every program gets an error, so far more than twelve lines are found before the last program, which carries the entry
    expect(root, f'{LAST} {CODE}@2 [[{RULE}]]')
    report(root, 1)


def corpus_crashes_with_entries(root):
    expect(root, f'{PROGRAM} {CODE}@1 [[{RULE}]]')
    corpus_crashes(root)


def expected_error_in_an_open_hint_file(root):
    # every file gets the error in line 1; the hint file carries the entry, and the checker leaves the rest of it open: met
    first_hint(root)
    expect(root, f'{HINTED} {CODE}@1 [[{RULE}]]')
    report(root, 1)


def expected_error_in_a_hint_file(root):
    # the expected error comes, but the checker leaves nothing open and gives no hint: the hint of the file is missing
    first_hint(root)
    expect(root, f'{HINTED} {CODE}@1 [[{RULE}]]')
    report(root, 1)
    sub(one(root, 'chapter', r'^def check_text\('), r'^    return check\(trees, size\)$',
        "    return [f for f in check(trees, size)[0] if not f.code.startswith('W-')], []")


def islands_driver_skips_guarantees(root):
    sub(root / 'model' / 'drivers' / 'islands.py', r"about == 'reading'", "about == 'readings'")


def islands_driver_skips_begin(root):
    sub(root / 'model' / 'drivers' / 'islands.py', r"about == 'begin'", "about == 'begins'")


def delivery_dropped(root):
    # a tick that begins reads only the first message delivered to it; the others are gone
    sub(one(root, 'rule', r'^def begin_tick\('), r'^(    reading = .*)$', r'\g<1>[:1]')


def same_tick_delivery(root):
    sub(one(root, 'rule', r'^def deliver\('), r'<= sent', '< sent')


def islands_driver_crashes(root):
    # take_turn looks for the other island where there is none: the model fails on the first step of every pair
    sub(one(root, 'rule', r'^def take_turn\('), r'sides\[1 - i\]', 'sides[2 - i]')


def round_too_many(root):
    # a repeat with a number goes one round more than it says; the same steps without a sequence do not
    sub(one(root, 'rule', r'^def go_repeat\('), r'^(        left, ago = end\.answer) - 1, ', r'\g<1>, ')


def time_begins_late(root):
    # a state behind :after begins in the tick, and not when its time ran out; the same automaton without a states does not
    sub(one(root, 'chapter', r'^def eval_states\('), r'min\(holds\.time - length, self\.dt\)', '0')


def islands_stop_planted(root):
    # a stop the automaton of two islands reaches: two messages that one tick sends carry the same send time. The order
    # of reading has no stop it reaches of its own since NR-16 was answered, so the case plants one at the fixture's question
    sub(one(root, 'rule', r'^def in_order\('), r'^([ ]+)(return tuple\(sorted\(messages)',
        r"\g<1>if len({m.sent for m in messages}) < len(messages):\n\g<1>    open_question('NR-98', 'nur im Selbsttest')\n\g<1>\g<2>")


def islands_stop_removed(root):
    sub(one(root, 'rule', r'^def in_order\('), r"^([ ]+)open_question\(('NR-98')", r"\g<1>(lambda *words: None)(\g<2>", count=0)


DEFECTS = [
    ('the unchanged copy', unchanged, ['Result: ok'], True),
    ('a rule without title', no_title, ['has no property title'], False),
    ('an id that is not the file name', id_differs, ['is not the file name'], False),
    ('a question whose number has four digits', question_four_digits, ['NR-1000.md:1: the name does not have the form'], False),
    ('a question whose number has three digits with a leading zero', question_leading_zero,
     ['NR-099.md:1: the name does not have the form'], False),
    ('a status that does not exist', unknown_status, ['has no status done'], False),
    ('a note without type', no_type, ['has no property type'], False),
    ('a link without target', dead_link, ['has no target'], False),
    ('the same name twice in the vault', name_twice, ['exists already'], False),
    ('a rule no chapter embeds', embedded_nowhere, ['embedded in 0 chapters'], False),
    ('a rule two chapters embed', embedded_twice, ['is already embedded in'], False),
    ('a rule in the folder of another chapter', wrong_folder, ['does not lie in the folder'], False),
    ('a chapter that uses what it does not name under needs', needs_emptied, ['does not load', 'CRASH'], False),
    ('needs names a chapter that does not exist', needs_nothing_real, ['there is no chapter'], False),
    ('superseded without a successor', superseded_alone, ['superseded_by is missing'], False),
    ('a superseded decision a rule still names', superseded_but_named, ['under decisions, which is superseded'], False),
    ('code in a decided decision', code_in_decided, ['code stands only in'], False),
    ('the text of a sealed decision changed', sealed_text_changed, ['was changed after it was sealed'], False),
    ('a decided decision without seal', not_sealed, ['but not sealed'], False),
    ('a seal on a proposal', sealed_too_early, ['carries a seal but is'], False),
    ('a wrong value expected', value_wrong, ['FAIL'], False),
    ('an example whose second module has no (module …)', module_head_dropped, ['CRASH', 'kein (module …)'], False),
    ('a wrong effect expected', effects_wrong, ['FAIL'], False),
    ('an example says that a program has no value where it has one', value_expected_to_lack, ['expected the values _', 'got 1'], False),
    ('an example does not name the hole of its program', hole_not_named, ['expected unfinished=, got unfinished=1'], False),
    ('an example names a hole where its program has none', hole_named_too_often, ['expected unfinished=1, got unfinished='], False),
    ('a finding expected in the wrong line', line_wrong, ['FAIL'], False),
    ('an unknown attribute on an example', unknown_attribute, ['unknown attribute'], False),
    ('an example with an error and a stop, and the checker does not stop', error_without_its_stop,
     ['expected not determined because of NR-98'], False),
    ('an example names the stop of a program and not its error', stop_without_its_error,
     ['expected not determined because of NR-98 and no error, got E-FORM-02'], False),
    ('an example names another size than its value shows', size_wrong, ['FAIL'], False),
    ('a size not written as BxH', size_not_bxh, ['is not written as BxH'], False),
    ('an example with output loses its size', size_dropped_at_output, ['FAIL'], False),
    ('no example triggers the diagnostic', no_trigger, ['no example that triggers'], False),
    ('no example stays clean', no_clean, ['no example that stays clean'], False),
    ('a rule with neither source nor decision', no_origin, ['neither source nor decisions'], False),
    ('the wording of a rule no longer stands in its source', wording_changed, ['WORDING'], False),
    ('an interpretation passed off as decided text', interpretation_as_decided, ['WORDING'], False),
    ('a source that cites no sentence', source_cites_nothing, ['WORDING'], False),
    ('the wording of a rule stands only in the document of a topic package', wording_only_in_a_package,
     ['WORDING SELFTEST-01.md SELFTEST-01: not in the source like this: Diesen Satz'], False),
    ('an entry under errata without the form', erratum_without_form, ['errata entry "Tippfehler" is not'], False),
    ('entries under errata in one line', errata_in_one_line, ['errata stand as a list with one entry per line'], False),
    ('an entry under errata at the indentation of its key', erratum_not_indented, ['is no indented entry of the list'], False),
    ('an entry under errata whose heading the decision does not have', erratum_heading_missing,
     ['the heading Begründung stands 0 times in the decision'], False),
    ('an entry under errata whose heading stands twice', erratum_heading_twice,
     ['the heading ADR-9999 Ein Vorschlag, den nur der Selbsttest kennt stands 2 times in the decision'], False),
    ('an entry under errata whose text does not stand below its heading', erratum_text_missing,
     ['„in alle seine Kopien“ stands 0 times from the heading'], False),
    ('an entry under errata whose text stands twice below its heading', erratum_text_twice,
     ['„in jede seiner Kopien“ stands 2 times from the heading'], False),
    ('an entry under covers names a sentence kern.md does not have', covers_no_sentence,
     ['covers kern 99 Nr. 1, which is no numbered sentence of kern.md'], False),
    ('an entry under covers names a question', covers_a_question,
     ['covers kern 2 Nr. 1 with NR-98, which is a question that is open'], False),
    ('an entry under covers names an interpretation', covers_an_interpretation,
     ['covers kern 2 Nr. 1 with SELFTEST-02, which is a rule that is interpretation'], False),
    ('an entry under covers names a decision', covers_a_decision,
     ['covers kern 2 Nr. 1 with ADR-9999, which is a decision that is proposed'], False),
    ('an entry under covers without a rule', covers_without_a_rule, ['covers "kern 2 Nr. 1", which is not'], False),
    ('the same sentence twice under covers of one decision', covers_twice, ['covers kern 2 Nr. 1 a second time'], False),
    ('an entry under outside names a sentence kern.md does not have', outside_no_sentence,
     ['outside kern 99 Nr. 1, which is no numbered sentence of kern.md'], False),
    ('an entry under outside names a question', outside_a_question,
     ['outside kern 2 Nr. 1 with NR-98, which is a question that is open'], False),
    ('an entry under outside without a rule', outside_without_a_rule, ['outside "kern 2 Nr. 1", which is not'], False),
    ('the same sentence twice under outside of one decision', outside_twice, ['outside kern 2 Nr. 1 a second time'], False),
    ('an entry under outside names a sentence an entry under covers names', outside_and_covers,
     ['outside kern 2 Nr. 1, which covers names too'], False),
    ('a syntax error in model code', syntax_error, ['not valid Python', 'does not load'], False),
    ('a rule that raises an error', rule_raises, ['CRASH'], False),
    *([('model code no example reaches', line_unreached, ['UNREACHED'], False)] if hasattr(sys, 'monitoring') else []),    # an older Python does not count them (ADR-0187)
    ('a forbidden import', forbidden_import, ["import 'os' is not allowed"], False),
    ('a question deleted while the code stops at it', question_deleted, ["open_question('NR-98') without a note or box"], False),
    ('a question deleted while the checker leaves a program open at it', question_deleted,
     ["leave_open('NR-98') without a note or box"], False),
    ('a question deleted while an example names it under open=', question_deleted, ['open=NR-98 without a note or box'], False),
    ('a box for a missing part removed', box_removed, ["not_modelled('selftest') without a note or box"], False),
    ('a guarantee without function', guarantee_without_function, ['no function with @guarantee'], False),
    ('the conventions page forgets a status', conventions_forget, ['does not name `dropped`'], False),
    ('a skill folder without SKILL.md', skill_without_file, ['a skill without SKILL.md'], False),
    ('a skill AGENTS.md does not list', skill_not_listed, ['does not list the skill extra-skill'], False),
    ('a listed skill without folder', skill_listed_only, ['there is no such folder'], False),
    ('a skill whose name is not its folder', skill_name_differs, ['is not the name of the folder'], False),
    ('AGENTS.md names a path that does not exist', path_does_not_exist, ['names docs/nowhere/file.md'], False),
    ('AGENTS.md names a path under engine/ that does not exist', engine_path_does_not_exist, ['names engine/nowhere/file.rs'], False),
    ('AGENTS.md names a path under spikes/ that does not exist', spike_path_does_not_exist, ['names spikes/nowhere/src/main.rs'], False),
    ('AGENTS.md names a command that does not exist', command_does_not_exist, ['names the command frobnicate'], False),
    ('a folder the map does not mention', folder_not_in_map, ['what belongs in docs/misc/'], False),
    ('a folder AGENTS.md names only outside the map', folder_named_outside_map, ['what belongs in docs/misc/'], False),
    ('a folder the map names only in its second column', folder_named_in_second_column, ['what belongs in docs/misc/'], False),
    ('a row of the map is missing', map_row_missing, ['what belongs in engine/'], False),
    ('the section of the map is missing', map_heading_renamed, ['has no section "Where things belong" with the map'], False),
    ('a CLAUDE.md with text of its own', claude_md_own_text, ['may hold one line only'], False),
    ('no CLAUDE.md', claude_md_missing, ['is missing; write one line'], False),
    ('a second copy of the skills that differs', skills_copy_differs, ['is a copy of .claude/skills that differs'], False),
    ('a role that preloads a skill that does not exist', role_preloads_nothing, ['there is no such skill'], False),
    ('a role definition AGENTS.md does not name', role_not_named, ['does not name the role definition .claude/agents/extra.md'], False),
    ('a role with a model nobody knows', role_unknown_model, ['is none of'], False),
    ('settings that are not JSON', settings_broken, ['is not JSON'], False),
    ('a skill taken from others was edited', foreign_skill_edited, ['differs from what vendored.json records'], False),
    ('a skill taken from others got a file of ours', foreign_skill_grows, ['is a file vendored.json does not record'], False),
    ('the notice forgets where a skill came from', notice_forgets, ['does not name the commit'], False),
    ('a driver that puts no case before the guarantees', driver_skips_guarantees, ['no driver put a case before it'], True),
    ('a guarantee that does not hold', guarantee_fails, ['FOUND'], True),
    ('a driver that puts no case before the guarantees about whole programs', driver_skips_program_guarantees,
     ['no driver put a case before it'], True),
    ('a guarantee about whole programs that does not hold', program_guarantee_fails, ['does not hold:'], 'small.py'),
    ('a guarantee about whole programs that raises', program_guarantee_raises, ['LookupError in ZS-'], 'small.py'),
    ('a small program at which the model comes to no end', small_program_without_end, ["'(+ 1 1)'), the program checked last: "], 'small.py'),
    ('a guarantee about whole programs that compares none of its cases', program_guarantee_never_compares,
     ['none compared'], 'small.py'),
    ('a guarantee about a single tick that answers None', tick_guarantee_answers_none, ['FOUND    guarantee'], 'small.py'),
    ('a guarantee about a reading that answers None', reading_guarantee_answers_none, ['FOUND    guarantee'], 'islands.py'),
    ('a guarantee that fails only where a definition stands before the expression', guarantee_fails_after_definition, ['FOUND'], True),
    ('a block small with a word spec.py does not know', small_word_unknown, ['the block small top5 holds a word spec.py does not know'],
     False),
    ('a pattern that needs more nodes than its block allows', pattern_without_program, ['no program holds the pattern (selftest {}'],
     'small.py'),
    ('a renamed program whose values Python calls equal and the model shows apart', floats_where_p_stands,
     ['renamed differs: (let [x 1] 1) gives'], 'small.py'),
    ('a block small with a number written without the space', small_without_space,
     ['opens no block of the language small'], False),
    ('a block small with a space before small', small_after_space, ['opens no block of the language small'], False),
    ('the result of a share of the small programs goes missing', share_lost, ['the verdicts do not add up: of'], 'small.py'),
    ('a line ;; === with a word spec.py does not know', stage_word_unknown, ['CRASH'], False),
    ('a line ;; @ of a script that names nothing of the program', script_word_unknown, ['CRASH'], False),
    ('a line ;; @ of a script with a source that its Bindings do not have', script_source_unknown, ['CRASH'], False),
    ('small.py runs a block with versions as one program', versions_run_as_one, ['FOUND    guarantee ZS-27: '], 'small.py'),
    ('a rule that finds an error in every program', error_everywhere, ['a program of the corpus gets an error'], True),
    ('a rule that gives an error case of the corpus another code', other_code, ['an error case of the corpus expects'], True),
    ('the model crashes on a file of the corpus', corpus_crashes, ['crashes on a file of the corpus'], True),
    ('a finding in a used file of the corpus that the driver does not put at the use', finding_not_at_use,
     [f'FOUND    korpus.py: {USED[1]}: {USED[0]} expects {USED[2]} in line {USED[3]} from {USED[4]}; it gets {USED[2]} in line'],
     'korpus.py'),
    ('an error a decision expects does not come', expected_error_missing,
     [f'FOUND    korpus.py: {PROGRAM}: {DECISION} expects {CODE} in line 1 from {RULE}; it gets no error'], 'korpus.py'),
    ('an error a decision expects comes in another line', expected_error_elsewhere,
     [f'FOUND    korpus.py: {PROGRAM}: {DECISION} expects {CODE} in line 2 from {RULE}; it gets {CODE} in line 1'], 'korpus.py'),
    ('a file with expected errors gets one more', expected_error_and_another,
     [f'FOUND    korpus.py: {PROGRAM}: {DECISION} expects {CODE} in line 1 from {RULE}; it gets {CODE} in line 1, {CODE} in line 2'], 'korpus.py'),
    ('an entry under expects without the form', entry_without_form, [f'expects "{PROGRAM} {CODE} [[{RULE}]]", which is neither'], False),
    ('an entry under expects with a file spelled otherwise', entry_spelled_otherwise,
     [f'expects something of ./{PROGRAM}, which is no file of the corpus'], False),
    ('an entry under expects with a rule that does not name the decision', entry_of_another_rule,
     [f'from SELFTEST-01, which is no rule that names {DECISION} under decisions'], False),
    ('an entry under expects with a code that is not the diagnostic', entry_with_another_code,
     [f'expects E-SELFTEST-01 from {RULE}, whose diagnostic is {CODE}'], False),
    ('entries under expects with none and a code for the same rule, at the none', entry_none_beside_code,
     [f'expects of {PROGRAM} from {RULE} no error, and another entry expects an error'], False),
    ('entries under expects with none and a code for the same rule, at the code', entry_none_beside_code,
     [f'expects {CODE} in line 1 of {PROGRAM} from {RULE}, and another entry expects no error'], False),
    ('entries under expects with none and a code for the same rule, the code from another decision and a defect there',
     entry_none_beside_a_code_elsewhere, [f'expects of {PROGRAM} from {RULE} no error, and another entry expects an error'], False),
    ('an entry under expects of a decision that is only proposed', entry_of_a_proposal,
     [f'FOUND    korpus.py: {PROGRAM}: a program of the corpus gets an error: {CODE} in line 1'], 'korpus.py'),
    ('an entry under expects of a decision that is superseded', entry_of_a_superseded_decision,
     [f'FOUND    korpus.py: {PROGRAM}: a program of the corpus gets an error: {CODE} in line 1'], 'korpus.py'),
    ('an error a decision expects comes in another line, after twelve other files found', expected_error_after_twelve,
     [f'FOUND    korpus.py: {LAST}: {DECISION} expects {CODE} in line 2 from {RULE}; it gets {CODE} in line 1'], 'korpus.py'),
    ('the model crashes on a file of the corpus with what a decision expects', corpus_crashes_with_entries,
     [f'FOUND    korpus.py: {PROGRAM}: {DECISION} expects {CODE} in line 1 from {RULE}; the model crashes on a file of the corpus'], 'korpus.py'),
    ('a hint file with the error a decision expects, not determined in the rest', expected_error_in_an_open_hint_file,
     [f'ok       korpus.py: {HINTED}: {DECISION} expects {CODE} in line 1 from {RULE}; it gets {CODE} in line 1'], 'korpus.py'),
    ('a hint file with the error a decision expects, neither with its hint nor not determined', expected_error_in_a_hint_file,
     [f', and neither {HINT} nor "not determined"'], 'korpus.py'),
    ('a driver that puts no case before the guarantees about readings', islands_driver_skips_guarantees,
     ['no driver put a case before it'], True),
    ('a driver that puts no case before the guarantees about the beginning of a tick', islands_driver_skips_begin,
     ['no driver put a case before it'], True),
    ('a tick that drops a message delivered to it', delivery_dropped, ['ZS-25 does not hold'], 'islands.py'),
    ('a delivery to the tick of the receiver at the send time', same_tick_delivery, ['ZS-19 does not hold'], True),
    ('a step of the islands on which the model fails', islands_driver_crashes, ['IndexError with'], True),
    ('a sequence whose repeat goes one round too many', round_too_many, ['FOUND    sequences.py: (let [n'], 'sequences.py'),
    ('a state behind :after whose time begins in the tick', time_begins_late, ['FOUND    states.py: (defrecord Seen'], 'states.py'),
]


# ---- changes and the class risk must give them: (what, done on both sides first, the change, class, compare verdicts?) ----

def decide_a_rule(root):
    sub(planted(root, 'SELFTEST-01'), r'^status: proposed', 'status: decided')


def decided_decision_expects(root):
    # a property outside the seal (ADR-0037): the seal does not see it, risk must
    expect(root, f'{PROGRAM} {CODE}@1 [[{RULE}]]')


def new_question(root):
    chapter = one(root, 'chapter', r'^!\[\[')
    folder = chapter.parent / chapter.stem
    folder.mkdir(exist_ok=True)
    (folder / 'NR-800.md').write_text('---\ntype: question\nid: NR-800\ntitle: "Probe"\nstatus: open\n---\n# NR-800 Probe\n\n> Was der Text nicht sagt.\n',
                                      encoding='utf-8')
    append(chapter, '\n![[NR-800]]')


def code_of_proposed(root):
    after_def(planted(root, 'SELFTEST-01'), 'rule', '    pass\n')


def example_of_decided(root):
    sub(planted(root, 'SELFTEST-01'), rf'^({FENCE}fuga[^\n]*value=\S+)', r'\g<1>9')


def one_more_example(root):
    append(planted(root, 'SELFTEST-01'), f'\n{FENCE}fuga clean\n(+ 1 1)\n{FENCE}')


def wording_of_decided(root):
    sub(planted(root, 'SELFTEST-01'), r'^(> [^\n]*)', r'\g<1> Immer.')


def code_of_decided(root):
    append(planted(root, 'SELFTEST-01'), f'\n{FENCE}python\nUNUSED = 1\n{FENCE}')


def note_removed(root):
    one(root, 'question').unlink()


def id_changed(root):
    sub(one(root, 'question'), r'^id: (\S+)', r'id: \g<1>9')


def tool_changed(root):
    append(root / 'model' / 'spec.py', '# changed')


def agents_changed(root):
    append(root / 'AGENTS.md', 'One more rule.')


def prd_changed(root):
    append(root / 'docs' / 'product' / 'PRD.md', 'Ein Ziel mehr.')


def history_grew(root):
    (root / 'docs' / 'research').mkdir(parents=True, exist_ok=True)
    (root / 'docs' / 'research' / 'selftest-note.md').write_text('Notiz.\n', encoding='utf-8')


def without_drivers(root):
    # the cases of the examples need no drivers: without them risk judges only examples and sessions, in seconds
    for path in (root / 'model' / 'drivers').glob('*.py'):
        path.unlink()


def code_renamed(root):
    # a finding gets another code: the verdict on an example changes, and no program or input moves between a stop and a
    # verdict (ADR-0033)
    sub(one(root, 'rule', r"Finding\('E-NAME-02'"), r"Finding\('E-NAME-02'", "Finding('E-NAME-09'")


def size_turned(root):
    # (rel k) reads the reference size the other way round: only examples that name size= judge differently, and risk
    # sees it only if it judges each example at its size (ADR-0062, 3)
    sub(one(root, 'rule', r'^def eval_rel\('), r'scaled_size\(reference_size\(node, run\),', 'scaled_size(reference_size(node, run)[::-1],')


def effect_target_changed(root):
    # only the effects of a determined example change, never its values: a verdict already given changes (ADR-0057, 4)
    sub(one(root, 'chapter', r'^def eval_send\('), r'node\.items\[3\]\.text, evaluate', "node.items[3].text + 'x', evaluate")


def checker_answers(root):
    # where an example stopped at an open question, the checker reports a finding: the program gets a verdict (ADR-0033, 1)
    sub(planted(root, 'SELFTEST-02'), r"leave_open\(facts, 'NR-98', 'nur im Selbsttest'\)", "facts.malformed.append((node.line, 'nur im Selbsttest'))")


def checker_answers_unseen(root):
    # the same, and the example is gone; the model after the change still judges it (ADR-0033, 2)
    checker_answers(root)
    drop_blocks(planted(root, 'SELFTEST-02'), r'fuga clean open=NR-98')


def no_example_at_question(root):
    without_drivers(root)
    drop_blocks(planted(root, 'SELFTEST-02'), r'fuga clean open=NR-98')


def checker_answers_new_example(root):
    # the same, shown only by an example the change brings; the model before the change judges it too (ADR-0033, 2)
    checker_answers(root)
    append(planted(root, 'SELFTEST-02'), f'\n{FENCE}fuga\n(selftest)\n{FENCE}')


def session_answered(root):
    # an input of a session that stopped at an open question gives a result (ADR-0033, 3)
    sub(planted(root, 'SELFTEST-02'), r"^(    )open_question\('NR-98'", r"\g<1>(lambda *words: None)('NR-98'")


STOP_INPUT = r'^>>> stop_at_question\(\)\nTraceback[^\n]*\n    \.\.\.\nUnspecified: NR-98[^\n]*\n'


def session_answered_unseen(root):
    # the same, and the input is gone; the model after the change still runs it (ADR-0033, 3)
    session_answered(root)
    sub(planted(root, 'SELFTEST-02'), STOP_INPUT, '')


def no_input_at_question(root):
    without_drivers(root)
    sub(planted(root, 'SELFTEST-02'), STOP_INPUT, '')


def session_answered_new_input(root):
    # the same, shown only by a session the change brings; the model before the change runs it too (ADR-0033, 2 and 3)
    session_answered(root)
    append(planted(root, 'SELFTEST-02'), f'\n{FENCE}pycon\n>>> stop_at_question()\n{FENCE}')


ENDLESS, ANSWERS = 'while True: pass', "facts.malformed.append((node.line, 'nur im Selbsttest'))"


def without_end(root):
    # the checker never ends at a program of an example: that side gives it no verdict, and risk goes on (#442)
    without_drivers(root)
    sub(planted(root, 'SELFTEST-02'), r"leave_open\(facts, 'NR-98', 'nur im Selbsttest'\)", ENDLESS)


def end_found(root):
    sub(planted(root, 'SELFTEST-02'), ENDLESS, ANSWERS)


def end_known(root):
    without_end(root)
    end_found(root)


def end_lost(root):
    sub(planted(root, 'SELFTEST-02'), re.escape(ANSWERS), ENDLESS)


def input_without_end(root):
    # the same at an input of a session
    without_drivers(root)
    sub(planted(root, 'SELFTEST-02'), r"open_question\('NR-98', 'nur im Selbsttest'\)", ENDLESS)


def input_end_found(root):
    sub(planted(root, 'SELFTEST-02'), ENDLESS, 'return None')


ERRATUM = '"2026-12-11, Kontext: statt „a“ lies „b“"'


def with_erratum(root):
    # a property outside the seal (ADR-0044): risk lets entries come only at the end of the list
    unmarked = r'\A(?![\s\S]*^errata:)[\s\S]*^seal:'                 # a sealed decision without entries under errata
    sub(one(root, 'decision', unmarked), r'^(status: \w+\s*\n)', lambda m: m.group(1) + f'errata:\n  - {ERRATUM}\n')


def marked(root):
    return one(root, 'decision', re.escape(ERRATUM))


def erratum_changed(root):
    sub(marked(root), r'lies „b“', 'lies „c“')


def erratum_gone(root):
    sub(marked(root), r'^errata:\n(?:  - [^\n]*\n)*', '')


def one_more_erratum(root):
    sub(marked(root), r'^(errata:\n(?:  - [^\n]*\n)*)', lambda m: m.group(1) + '  - "2026-12-11, Kontext: statt „c“ lies „d“"\n')


def move_aside(path):
    """Move a note into a folder beside it; its new path."""
    target = path.parent / 'moved' / path.name
    target.parent.mkdir(exist_ok=True)
    shutil.move(str(path), str(target))
    return target


def superseded_and_changed(root):
    decision = one(root, 'decision', r'^status: decided\s*$')
    sub(decision, r'^status: decided', 'status: superseded')
    append(decision, 'Nachtrag.')


def question_moves_as_rule(root):
    sub(move_aside(one(root, 'question', r'^status: open')), r'^type: question', 'type: rule')


def decision_moves(root):
    move_aside(one(root, 'decision', r'^seal:'))


def decision_moves_and_text_changes(root):
    append(move_aside(one(root, 'decision', r'^seal:')), 'Nachtrag.')


def decision_moves_and_erratum_changes(root):
    sub(move_aside(marked(root)), r'lies „b“', 'lies „c“')


def package_changed(root):
    sub(root / 'docs' / 'brainstorming' / 'packages' / 'selftest.md', r'in jede seiner Kopien', 'in jede Kopie')


def package_grew(root):
    append(root / 'docs' / 'brainstorming' / 'packages' / 'selftest.md', '\nNachtrag vom 11.12.2026, 09:00 UTC: ein Satz mehr.')


def operator_changed(root):
    sub(one(root, 'chapter', r"arithmetic\('\*', lambda a, b: a \* b\)"), r"arithmetic\('\*', lambda a, b: a \* b\)", "arithmetic('*', lambda a, b: a + b)")


def rule_moves(root):
    rule = planted(root, 'SELFTEST-01')
    other = next(d for d in sorted((root / 'docs' / 'spec').iterdir()) if d.is_dir() and d != rule.parent)
    shutil.move(str(rule), str(other / rule.name))


def pattern_removed(root):
    sub(one(root, 'chapter', rf'^{FENCE}small\n'), rf'^({FENCE}small\n(?:[^\n]*\n)*?)\([^\n]*\n({FENCE})', r'\g<1>\g<2>')


def top_removed(root):
    drop_blocks(one(root, 'chapter', rf'^{FENCE}small top\n'), 'small top')


def number_lowered(root):
    # below NUMBERED, or the copies would not see it: the programs of more nodes with its patterns go (ADR-0061)
    sub(one(root, 'chapter', rf'^{FENCE}small \d+\n'), rf'^{FENCE}small \d+\n', f'{FENCE}small {NUMBERED - 1}\n')


PLUS = r"(arithmetic\('\+', lambda a, b: )a \+ b\)"
PLUS_STOPS = r"(arithmetic\('\+', lambda a, b: )open_question\('NR-98', 'nur im Selbsttest'\)\)"


def stop_planted(root):
    # a stop the small programs reach in evaluation: + of two numbers of one kind stops at the fixture's question. A vault
    # holds such a stop only for a while (the last one, at NR-15, went with ADR-0017), so the case plants its own, into
    # both copies
    sub(one(root, 'chapter', PLUS), PLUS, r"\g<1>open_question('NR-98', 'nur im Selbsttest'))")


def stop_removed(root):
    sub(one(root, 'chapter', PLUS_STOPS), PLUS_STOPS, r'\g<1>a + b)')


ENGINE_FILES = {                                     # an engine as its first pull request might bring it (ADR-0060 sentence 1)
    'engine/README.md': '# engine\n',
    'engine/Cargo.toml': '[workspace]\nmembers = ["conformance"]\n',
    'engine/spec-commit': '057af43\n',
    'engine/src/lib.rs': 'pub fn tick() {}\n',
    'engine/conformance/src/main.rs': 'fn main() {}\n',
    'engine/conformance/README.md': '# conformance\n',
    'engine/conformance/stops.txt': 'every-when #200\nfor-each #201\n',
}


def no_engine(root):
    clear(root / 'engine')


def engine_world(root):
    # the cases bring an engine of their own, so that they hold whatever engine the repository holds, or none
    clear(root / 'engine')
    for rel, text in ENGINE_FILES.items():
        (root / rel).parent.mkdir(parents=True, exist_ok=True)
        (root / rel).write_text(text, encoding='utf-8')


def engine_code_changed(root):
    append(root / 'engine' / 'src' / 'lib.rs', 'pub fn read() {}')


def engine_test_added(root):
    (root / 'engine' / 'tests').mkdir(exist_ok=True)
    (root / 'engine' / 'tests' / 'reading.rs').write_text('#[test]\nfn twice() {}\n', encoding='utf-8')


def engine_text_changed(root):
    append(root / 'engine' / 'README.md', 'How to build it.')


def engine_crate_deeper(root):
    # the code of a crate in a folder of its own, its src one level deeper
    (root / 'engine' / 'read' / 'src').mkdir(parents=True, exist_ok=True)
    (root / 'engine' / 'read' / 'src' / 'lib.rs').write_text('pub fn read() {}\n', encoding='utf-8')


def engine_instructions(root):
    # Markdown, but no README: instructions for agents are rules of work, wherever they lie
    (root / 'engine' / 'AGENTS.md').write_text('# Rules for agents in the engine\n', encoding='utf-8')


def engine_build_script(root):
    # Rust, but outside the folders of the code of a crate: Cargo runs it before the build
    (root / 'engine' / 'build.rs').write_text('fn main() {}\n', encoding='utf-8')


def engine_crate_added(root):
    append(root / 'engine' / 'Cargo.toml', '[workspace.dependencies]\nlibm = "0.2"')


def engine_commit_moves(root):
    (root / 'engine' / 'spec-commit').write_text('a189f6f\n', encoding='utf-8')


def engine_comparison_changed(root):
    append(root / 'engine' / 'conformance' / 'src' / 'main.rs', '// the effects too')


def engine_comparison_text(root):
    append(root / 'engine' / 'conformance' / 'README.md', 'How to run it.')


def engine_stop_gone(root):
    (root / 'engine' / 'conformance' / 'stops.txt').write_text('for-each #201\n', encoding='utf-8')


def engine_stop_added(root):
    append(root / 'engine' / 'conformance' / 'stops.txt', 'smooth #202')


def engine_stop_moved(root):
    (root / 'engine' / 'conformance' / 'stops.txt').write_text('for-each #201\nevery-when #200\n', encoding='utf-8')


def engine_stop_changed(root):
    (root / 'engine' / 'conformance' / 'stops.txt').write_text('every-when #203\nfor-each #201\n', encoding='utf-8')


def engine_stops_gone(root):
    (root / 'engine' / 'conformance' / 'stops.txt').unlink()


def engine_built(root):
    # what cargo build leaves behind: git does not see it, and neither does risk
    (root / 'engine' / 'target' / 'debug').mkdir(parents=True, exist_ok=True)
    (root / 'engine' / 'target' / 'debug' / 'fugator').write_bytes(b'\x7fELF')


SPIKE_FILES = {                                      # the spikes as their first pull request might bring them (ADR-0084, "Plan der Spikes")
    'spikes/README.md': '# spikes\n',
    'spikes/Cargo.toml': '[workspace]\nmembers = ["s1-pen"]\nresolver = "3"\n',
    'spikes/Cargo.lock': 'version = 4\n',
    'spikes/deny.toml': '[licenses]\nallow = ["MIT", "Apache-2.0"]\n',
    'spikes/s1-pen/Cargo.toml': '[package]\nname = "s1-pen"\npublish = false\n',
    'spikes/s1-pen/src/main.rs': 'fn main() {}\n',
}


def no_spikes(root):
    clear(root / 'spikes')


def spikes_world(root):
    # as for the engine: the cases bring spikes of their own, so that they hold whatever spikes the repository holds, or none
    clear(root / 'spikes')
    for rel, text in SPIKE_FILES.items():
        (root / rel).parent.mkdir(parents=True, exist_ok=True)
        (root / rel).write_text(text, encoding='utf-8')


def spike_code_changed(root):
    append(root / 'spikes' / 's1-pen' / 'src' / 'main.rs', 'fn draw() {}')


def spike_added(root):
    (root / 'spikes' / 's2-swap' / 'src').mkdir(parents=True, exist_ok=True)
    (root / 'spikes' / 's2-swap' / 'src' / 'main.rs').write_text('fn main() {}\n', encoding='utf-8')


def spike_text_changed(root):
    append(root / 'spikes' / 'README.md', 'How to measure.')


def spike_crate_added(root):
    append(root / 'spikes' / 's1-pen' / 'Cargo.toml', '[dependencies]\nwintab_lite = "1"')


def spike_lock_changed(root):
    append(root / 'spikes' / 'Cargo.lock', '[[package]]\nname = "wintab_lite"\nversion = "1.0.1"')


def spike_licences_changed(root):
    sub(root / 'spikes' / 'deny.toml', r'"Apache-2\.0"\]', '"Apache-2.0", "GPL-3.0-only"]')


def spike_build_script(root):
    (root / 'spikes' / 's1-pen' / 'build.rs').write_text('fn main() {}\n', encoding='utf-8')


def spike_shader(root):
    (root / 'spikes' / 's1-pen' / 'shaders').mkdir(exist_ok=True)
    (root / 'spikes' / 's1-pen' / 'shaders' / 'stroke.wgsl').write_text('@vertex fn vs() {}\n', encoding='utf-8')


def spike_shader_in_src(root):
    # in src, but not Rust: B, so that risk notices when it gives A to every file under src
    (root / 'spikes' / 's1-pen' / 'src' / 'shader.wgsl').write_text('@vertex fn vs() {}\n', encoding='utf-8')


def spike_built(root):
    (root / 'spikes' / 'target' / 'debug').mkdir(parents=True, exist_ok=True)
    (root / 'spikes' / 'target' / 'debug' / 's1-pen.exe').write_bytes(b'MZ')


RISKS = [
    ('nothing changes', None, unchanged, 'A', True),
    ('a new open question', None, new_question, 'A', False),
    ('the code of a proposed rule changes', None, code_of_proposed, 'A', False),
    ('a proposed rule becomes decided', None, decide_a_rule, 'C', False),
    ('an example of a decided rule changes', decide_a_rule, example_of_decided, 'C', False),
    ('the wording of a decided rule changes', decide_a_rule, wording_of_decided, 'C', False),
    ('a decided rule gets one more example', decide_a_rule, one_more_example, 'A', False),
    ('a decided rule gets more code', decide_a_rule, code_of_decided, 'A', False),
    ('the text of a decided decision changes', None, sealed_text_changed, 'STOP', False),
    ('a decided decision loses its seal', None, not_sealed, 'STOP', False),
    ('a note disappears', None, note_removed, 'STOP', False),
    ('the id of a note changes', None, id_changed, 'STOP', False),
    ('the checker changes', None, tool_changed, 'B', False),
    ('AGENTS.md changes', None, agents_changed, 'B', False),
    ('the PRD changes', None, prd_changed, 'C', False),
    ('a new file in the history', None, history_grew, 'A', False),
    ('a file of the history disappears', history_grew, None, 'STOP', False),
    ('a proposed rule moves to another chapter', None, rule_moves, 'A', False),
    ('a decided rule moves to another chapter', decide_a_rule, rule_moves, 'C', False),
    ('a verdict the model already gave changes', None, operator_changed, 'B', True),
    ('a verdict the model already gave on an example changes', without_drivers, code_renamed, 'B', True),
    ('only the effects of a determined example change', without_drivers, effect_target_changed, 'B', True),
    ('a verdict the model gives on an example only at its size changes', without_drivers, size_turned, 'B', True),
    ('a chapter takes a pattern away from the small programs', None, pattern_removed, 'B', True),
    ('a chapter takes its definition away from the small programs', None, top_removed, 'B', True),
    ('a chapter lowers the number of a block of small programs', None, number_lowered, 'B', True),
    ('the stop at an open question is removed', stop_planted, stop_removed, 'C', True),
    ('the checker gives a verdict where an example stopped at an open question', without_drivers, checker_answers, 'C', True),
    ('the checker gives a verdict where an example stopped at an open question, and the example is gone', without_drivers,
     checker_answers_unseen, 'C', True),
    ('the checker gives a verdict where the model before stopped at an open question, shown only by a new example',
     no_example_at_question, checker_answers_new_example, 'C', True),
    ('an input of a session that stopped at an open question gives a result', without_drivers, session_answered, 'C', True),
    ('an input of a session that stopped at an open question gives a result, and the input is gone', without_drivers,
     session_answered_unseen, 'C', True),
    ('an input that only a new session holds gives a result where the model before stopped at an open question',
     no_input_at_question, session_answered_new_input, 'C', True),
    ('the model gives a verdict where it never ended before', without_end, end_found, 'A', True),
    ('the model no longer ends where it gave a verdict', end_known, end_lost, 'B', True),
    ('an input of a session gives a result where the model never ended before', input_without_end, input_end_found, 'A', True),
    ('the delivery between islands changes', None, same_tick_delivery, 'B', True),
    ('the stop at an open question between islands is removed', islands_stop_planted, islands_stop_removed, 'C', True),
    ('a decided decision gets an entry under expects', None, decided_decision_expects, 'C', False),
    ('an entry under errata of a decided decision changes', with_erratum, erratum_changed, 'STOP', False),
    ('an entry under errata of a decided decision goes', with_erratum, erratum_gone, 'STOP', False),
    ('a decided decision gets one more entry under errata', with_erratum, one_more_erratum, 'C', False),
    ('a decided decision moves to another folder', None, decision_moves, 'C', False),
    ('a decided decision moves and its text changes', None, decision_moves_and_text_changes, 'STOP', False),
    ('a decided decision moves and an entry under errata changes', with_erratum, decision_moves_and_erratum_changes, 'STOP', False),
    ('a decided decision becomes superseded and its text changes', None, superseded_and_changed, 'STOP', False),
    ('an open question moves and becomes a rule', None, question_moves_as_rule, 'STOP', False),
    ('the document of a topic package changes in its middle', None, package_changed, 'STOP', False),
    ('the document of a topic package grows at its end', None, package_grew, 'B', False),
    ('the engine comes, with its comparison and its list of reasons to stop', no_engine, engine_world, 'B', False),
    ('the code of the engine changes', engine_world, engine_code_changed, 'A', False),
    ('the engine gets a test', engine_world, engine_test_added, 'A', False),
    ('the engine gets a crate whose code lies deeper', engine_world, engine_crate_deeper, 'A', False),
    ('the README of the engine changes', engine_world, engine_text_changed, 'A', False),
    ('the engine gets instructions for agents', engine_world, engine_instructions, 'B', False),
    ('the engine gets a build script', engine_world, engine_build_script, 'B', False),
    ('a crate comes into the engine', engine_world, engine_crate_added, 'B', False),
    ('the commit the engine is judged against moves', engine_world, engine_commit_moves, 'B', False),
    ('the comparison of the engine with the model changes', engine_world, engine_comparison_changed, 'B', False),
    ('the README of the comparison of the engine changes', engine_world, engine_comparison_text, 'B', False),
    ('the engine stops for one reason less', engine_world, engine_stop_gone, 'A', False),
    ('the engine stops for one reason more', engine_world, engine_stop_added, 'B', False),
    ('a reason the engine stops for moves in its list', engine_world, engine_stop_moved, 'B', False),
    ('a reason the engine stops for changes', engine_world, engine_stop_changed, 'B', False),
    ('the list of reasons the engine stops for disappears', engine_world, engine_stops_gone, 'B', False),
    ('Cargo builds the engine', engine_world, engine_built, 'A', False),
    ('the first spike comes, with its workspace, its lock file and its licences', no_spikes, spikes_world, 'B', False),
    ('the code of a spike changes', spikes_world, spike_code_changed, 'A', False),
    ('a new spike brings only its code', spikes_world, spike_added, 'A', False),
    ('the README of the spikes changes', spikes_world, spike_text_changed, 'A', False),
    ('a crate comes into a spike', spikes_world, spike_crate_added, 'B', False),
    ('the lock file of the spikes changes', spikes_world, spike_lock_changed, 'B', False),
    ('the licences the spikes allow change', spikes_world, spike_licences_changed, 'B', False),
    ('a spike gets a build script', spikes_world, spike_build_script, 'B', False),
    ('a spike gets a shader in a file of its own', spikes_world, spike_shader, 'B', False),
    ('a spike gets a shader in its folder src', spikes_world, spike_shader_in_src, 'B', False),
    ('Cargo builds the spikes', spikes_world, spike_built, 'A', False),
]


# ---- command lines spec.py once read wrong, and reports it or mutation.py gives: (what, the command and the words after
# it, or the tool and its words, a line the answer must hold or several it must hold one after the other, and what to
# plant first into a copy, whose path stands for {work} in the words; without it, the command reads the vault of the
# repository) ----

def question_three_digits(root):
    """A question NR-800 beside NR-98 of the fixture: by the order of characters it would stand before it (ADR-0095)."""
    question_named(root, 'NR-800')


def base_for_risk(root):
    """A copy of the copy inside it, in a folder risk does not read as part of the copy."""
    base = root / 'risk-base-selftest'
    for child in list(root.iterdir()):
        if child.is_dir():
            shutil.copytree(child, base / child.name, symlinks=True)
        else:
            base.mkdir(exist_ok=True)
            shutil.copy(child, base / child.name)
    return base


def question_three_digits_for_risk(root):
    """A base for risk without NR-98 of the fixture; then a question NR-800 beside NR-98 in the copy, so that both are
    new to risk."""
    planted(base_for_risk(root), 'NR-98').unlink()
    question_three_digits(root)


def end_found_for_risk(root):
    """A base for risk whose checker never ends at the program `(selftest)`, which the copy answers."""
    without_end(root)
    base_for_risk(root)
    end_found(root)


def kern_through_sources(root):
    """A kern.md of five sentences for the sources they name (ADR-0072), and the rule of the fixture with the source
    X9 Regel 2; x-abschluss.md 7.1b Regel 2; kern 99 Nr. 2. The first names X9 Regeln 1, 3 und 2; the second names
    X9 Regel 2 and has the rule by name too; the third holds the wording of the interpretation of the fixture, names
    X9 Regel 2 outside its parentheses and inside only X9 and X8 Regel 2; the fourth names x-abschluss.md 7.1b Regeln
    1 bis 3; the fifth holds the wording of the rule. So the second counts by name, the first, fourth and fifth through
    their sources, the third not at all."""
    folder = root / 'kern-selftest'
    clear(folder)
    folder.mkdir()
    (folder / 'kern.md').write_text('## 99 Selbsttest\n\n1. Ein Satz, den nur der Selbsttest hat (X9 Regeln 1, 3 und 2).\n'
                                    '2. Ein Satz mit seiner Regel beim Namen (X9 Regel 2).\n'
                                    '3. Diese Auslegung kennt nur der Selbsttest. Er nennt X9 Regel 2 hier (X9; X8 Regel 2).\n'
                                    '4. Noch ein Satz (`x-abschluss.md` 7.1b Regeln 1 bis 3).\n'
                                    '5. Diese Regel legt nur der Selbsttest an. Mehr steht hier nicht.\n', encoding='utf-8')
    sub(planted(root, 'SELFTEST-01'), r'^status: proposed$',
        'status: proposed\nsource: "X9 Regel 2; x-abschluss.md 7.1b Regel 2; kern 99 Nr. 2"')


def kern_through_a_decision(root):
    """The kern.md of kern_through_sources, and a decided decision whose covers name the rule of the fixture for the
    third sentence, which has none, for the second, which has it by name, and for the first, which counts through its
    sources (ADR-0078). So the third counts through the decision, the second only by name, the first only through
    its sources."""
    kern_through_sources(root)
    cover(root / 'docs' / 'decisions' / f'{other_decided(root)}.md', 'kern 99 Nr. 3 [[SELFTEST-01]]', 'kern 99 Nr. 2 [[SELFTEST-01]]',
          'kern 99 Nr. 1 [[SELFTEST-01]]')


def kern_outside_the_model(root):
    """The kern.md of kern_through_sources, and a decided decision whose outside names the rule of the fixture for the
    third sentence, which has none, and for the second, which has it by name (ADR-0106). So the third counts outside
    the model, the second only by name."""
    kern_through_sources(root)
    put_outside(root / 'docs' / 'decisions' / f'{other_decided(root)}.md', 'kern 99 Nr. 3 [[SELFTEST-01]]', 'kern 99 Nr. 2 [[SELFTEST-01]]')


def kern_not_outside_the_model(root):
    """The kern.md of kern_through_sources; the proposal of the fixture names the rule of the fixture under outside for
    the third sentence (ADR-0106). It does not count."""
    kern_through_sources(root)
    put_outside(planted(root, 'ADR-9999'), 'kern 99 Nr. 3 [[SELFTEST-01]]')


def kern_not_through_a_decision(root):
    """The kern.md of kern_through_sources; the proposal of the fixture names the rule of the fixture for the third
    sentence, and a decided decision names the interpretation of the fixture for it (ADR-0078). Neither counts."""
    kern_through_sources(root)
    cover(planted(root, 'ADR-9999'), 'kern 99 Nr. 3 [[SELFTEST-01]]')
    cover(root / 'docs' / 'decisions' / f'{other_decided(root)}.md', 'kern 99 Nr. 3 [[SELFTEST-02]]')

def state_between_examples(root):
    """A note whose first example leaves a list behind that its second reads without reaching the code: only the
    second notices the change of the second value, only the first that of the first; nobody reads the third."""
    path = root / 'docs' / 'spec' / '99-selftest' / 'SELFTEST-03.md'
    path.write_text(f'''---
type: rule
id: SELFTEST-03
title: "Ein Zustand, den ein Beispiel dem nächsten lässt"
status: interpretation
source: "model/selftest.py"
---
# SELFTEST-03 Ein Zustand, den ein Beispiel dem nächsten lässt

> Diese Auslegung kennt nur der Selbsttest.

{FENCE}pycon
>>> remember(3)
3
{FENCE}

{FENCE}pycon
>>> SEEN[3][1]
6
{FENCE}

## Modell

{FENCE}python
SEEN = {{}}


def remember(kind):
    if kind not in SEEN:
        SEEN[kind] = [kind, kind * 2, True]
    return SEEN[kind][0]
{FENCE}
''', encoding='utf-8')
    sub(planted(root, '99-selftest'), r'^!\[\[SELFTEST-02\]\]$', '![[SELFTEST-02]]\n\n![[SELFTEST-03]]')

def cache_of_an_earlier_chapter(root):
    """A chapter whose example fills a cache, and a later one whose examples read it on a path of their own: without
    the first, the second takes the other path and misses the changes on the path the full run takes."""
    folder = root / 'docs' / 'spec'
    (folder / '98-selftest-cache').mkdir(exist_ok=True)
    (folder / '98-selftest-cache.md').write_text('''---
type: chapter
title: "Selbsttest mit Zwischenspeicher"
status: draft
---
# Selbsttest mit Zwischenspeicher

`model/selftest.py` legt dieses Kapitel nur für einen Aufruf von `mutation.py` an.

![[SELFTEST-04]]
''', encoding='utf-8')
    (folder / '98-selftest-cache' / 'SELFTEST-04.md').write_text(f'''---
type: rule
id: SELFTEST-04
title: "Ein Zwischenspeicher, den ein Kapitel dem nächsten füllt"
status: interpretation
source: "model/selftest.py"
---
# SELFTEST-04 Ein Zwischenspeicher, den ein Kapitel dem nächsten füllt

> Diese Auslegung kennt nur der Selbsttest.

{FENCE}pycon
>>> prime()
{FENCE}

## Modell

{FENCE}python
CACHE = {{}}


def prime():
    CACHE[3] = 6


def look(k):
    if k in CACHE:
        return CACHE[k] * 1
    return k * 2
{FENCE}
''', encoding='utf-8')
    (folder / '99-selftest' / 'SELFTEST-05.md').write_text(f'''---
type: rule
id: SELFTEST-05
title: "Ein Weg, den der Zwischenspeicher wählt"
status: interpretation
source: "model/selftest.py"
---
# SELFTEST-05 Ein Weg, den der Zwischenspeicher wählt

> Diese Auslegung kennt nur der Selbsttest.

{FENCE}pycon
>>> look(3)
6
>>> look(5)
10
{FENCE}
''', encoding='utf-8')
    chapter = planted(root, '99-selftest')
    sub(chapter, r'^needs:$', 'needs:\n  - "[[98-selftest-cache]]"')
    sub(chapter, r'^!\[\[SELFTEST-02\]\]$', '![[SELFTEST-02]]\n\n![[SELFTEST-05]]')


def number_another_chapter_reads(root):
    """A chapter with a note that has two numbers, which loading reaches: an example of a later chapter reads one of
    them, nobody the other (ADR-0206)."""
    folder = root / 'docs' / 'spec'
    (folder / '98-selftest-read').mkdir(exist_ok=True)
    (folder / '98-selftest-read.md').write_text('''---
type: chapter
title: "Selbsttest mit einer Zahl, die ein anderes Kapitel liest"
status: draft
---
# Selbsttest mit einer Zahl, die ein anderes Kapitel liest

`model/selftest.py` legt dieses Kapitel nur für einen Aufruf von `mutation.py` an.

![[SELFTEST-13]]
''', encoding='utf-8')
    (folder / '98-selftest-read' / 'SELFTEST-13.md').write_text(f'''---
type: rule
id: SELFTEST-13
title: "Zwei Zahlen, von denen ein anderes Kapitel eine liest"
status: interpretation
source: "model/selftest.py"
---
# SELFTEST-13 Zwei Zahlen, von denen ein anderes Kapitel eine liest

> Diese Auslegung kennt nur der Selbsttest.

## Modell

{FENCE}python
READ_LATER = 8
READ_BY_NOBODY = 8
{FENCE}
''', encoding='utf-8')
    (folder / '99-selftest' / 'SELFTEST-14.md').write_text(f'''---
type: rule
id: SELFTEST-14
title: "Ein Beispiel, das die Zahl eines anderen Kapitels liest"
status: interpretation
source: "model/selftest.py"
---
# SELFTEST-14 Ein Beispiel, das die Zahl eines anderen Kapitels liest

> Diese Auslegung kennt nur der Selbsttest.

{FENCE}pycon
>>> READ_LATER
8
{FENCE}
''', encoding='utf-8')
    chapter = planted(root, '99-selftest')
    sub(chapter, r'^needs:$', 'needs:\n  - "[[98-selftest-read]]"')
    sub(chapter, r'^!\[\[SELFTEST-02\]\]$', '![[SELFTEST-02]]\n\n![[SELFTEST-14]]')


def value_an_earlier_chapter_leaves(root):
    """A chapter whose example leaves a value behind, and a note of a later one whose example reads it and so fails on
    its own, with more to say than a pipe takes at a time; the number of that note, which loading reaches, nobody
    reads. Its second example runs a loop, which a change makes endless; not on Windows, where no example has a limit of
    its own and the change would run as long as all examples may (ADR-0149)."""
    example, loop = (f'''{FENCE}pycon
>>> up_to_three(2)
3
{FENCE}

''', '''

def up_to_three(n):
    while n < 3:
        n = n + 1
    return n
''') if hasattr(os, 'fork') else ('', '')
    folder = root / 'docs' / 'spec'
    (folder / '98-selftest-left').mkdir(exist_ok=True)
    (folder / '98-selftest-left.md').write_text('''---
type: chapter
title: "Selbsttest mit einem Wert, der bleibt"
status: draft
---
# Selbsttest mit einem Wert, der bleibt

`model/selftest.py` legt dieses Kapitel nur für einen Aufruf von `mutation.py` an.

![[SELFTEST-11]]
''', encoding='utf-8')
    (folder / '98-selftest-left' / 'SELFTEST-11.md').write_text(f'''---
type: rule
id: SELFTEST-11
title: "Ein Beispiel, das einen Wert zurücklässt"
status: interpretation
source: "model/selftest.py"
---
# SELFTEST-11 Ein Beispiel, das einen Wert zurücklässt

> Diese Auslegung kennt nur der Selbsttest.

{FENCE}pycon
>>> leave(4)
{FENCE}

## Modell

{FENCE}python
LEFT = []


def leave(x):
    LEFT.append(x)
{FENCE}
''', encoding='utf-8')
    (folder / '99-selftest' / 'SELFTEST-12.md').write_text(f'''---
type: rule
id: SELFTEST-12
title: "Ein Beispiel, das ein früheres Kapitel braucht"
status: interpretation
source: "model/selftest.py"
---
# SELFTEST-12 Ein Beispiel, das ein früheres Kapitel braucht

> Diese Auslegung kennt nur der Selbsttest.

{FENCE}pycon
>>> LEFT or 'x' * 70000
[4]
{FENCE}

{example}## Modell

{FENCE}python
NOBODY_READS = 8
{loop}{FENCE}
''', encoding='utf-8')
    chapter = planted(root, '99-selftest')
    sub(chapter, r'^needs:$', 'needs:\n  - "[[98-selftest-left]]"')
    sub(chapter, r'^!\[\[SELFTEST-02\]\]$', '![[SELFTEST-02]]\n\n![[SELFTEST-12]]')


def kept_value(root):
    """A note whose model holds a value that no example can tell from another: raising its number by one survives. It
    is reached while loading, so the change runs every example of the copy, longer than the least limit the call gives
    (ADR-0101)."""
    path = root / 'docs' / 'spec' / '99-selftest' / 'SELFTEST-06.md'
    path.write_text(f'''---
type: rule
id: SELFTEST-06
title: "Ein Wert, den kein Beispiel unterscheidet"
status: interpretation
source: "model/selftest.py"
---
# SELFTEST-06 Ein Wert, den kein Beispiel unterscheidet

> Diese Auslegung kennt nur der Selbsttest.

{FENCE}pycon
>>> KEPT > 0
True
{FENCE}

## Modell

{FENCE}python
KEPT = 1
{FENCE}
''', encoding='utf-8')
    sub(planted(root, '99-selftest'), r'^!\[\[SELFTEST-02\]\]$', '![[SELFTEST-02]]\n\n![[SELFTEST-06]]')


def value_that_may_be_large(root):
    """A note whose model holds zeros that no example counts: one if BASE is 1, 2 GB if a change makes it 2. Nothing writes
    into them, so they take room in the address space and hardly any memory (ADR-0139)."""
    (root / 'docs' / 'spec' / '99-selftest' / 'SELFTEST-09.md').write_text(f'''---
type: rule
id: SELFTEST-09
title: "Ein Wert, den eine Änderung sehr groß macht"
status: interpretation
source: "model/selftest.py"
---
# SELFTEST-09 Ein Wert, den eine Änderung sehr groß macht

> Diese Auslegung kennt nur der Selbsttest.

{FENCE}pycon
>>> len(ZEROS) > 0
True
{FENCE}

## Modell

{FENCE}python
BASE = 1
ZEROS = bytes(BASE**31)
{FENCE}
''', encoding='utf-8')
    sub(planted(root, '99-selftest'), r'^!\[\[SELFTEST-02\]\]$', '![[SELFTEST-02]]\n\n![[SELFTEST-09]]')


def value_an_example_leaves(root):
    """A note with three numbers nobody reads, each reached by one example that would seem to notice a change of it in a
    careless model: `left()` fails on its own, for it reads what `leave(4)` left behind, `waits()` does not end on its
    own, and `look()` reads what loading put into a cache (ADR-0140)."""
    (root / 'docs' / 'spec' / '99-selftest' / 'SELFTEST-10.md').write_text(f'''---
type: rule
id: SELFTEST-10
title: "Ein Beispiel, das allein nicht besteht"
status: interpretation
source: "model/selftest.py"
---
# SELFTEST-10 Ein Beispiel, das allein nicht besteht

> Diese Auslegung kennt nur der Selbsttest.

{FENCE}pycon
>>> leave(4)
{FENCE}

{FENCE}pycon
>>> left()
4
{FENCE}

{FENCE}pycon
>>> waits()
[4]
{FENCE}

{FENCE}pycon
>>> look()
1
{FENCE}

{FENCE}pycon
>>> after(1)
2
{FENCE}

## Modell

{FENCE}python
import functools
import itertools

LEFT = []


@functools.lru_cache(maxsize=None)
def table():
    return {{}}


table()['a'] = 1


def leave(x):
    LEFT.append(x)


def left():
    nobody_reads = 8
    return LEFT[0]


def waits():
    nobody_reads = 8
    return next(left for left in itertools.repeat(LEFT) if left)


def look():
    nobody_reads = 8
    return table()['a']


def after(x):
    return x + 1
{FENCE}
''', encoding='utf-8')
    sub(planted(root, '99-selftest'), r'^!\[\[SELFTEST-02\]\]$', '![[SELFTEST-02]]\n\n![[SELFTEST-10]]')


def shared_code(root):
    """SELFTEST-07 has a function and no example; the one example of SELFTEST-08 reaches it through a function of its own
    (ADR-0103)."""
    for ident, title, body in (
            ('SELFTEST-07', 'Eine Funktion, die nur ein Beispiel einer anderen Notiz erreicht', f"""
## Modell

{FENCE}python
def doubled(x):
    return x + x
{FENCE}
"""),
            ('SELFTEST-08', 'Ein Beispiel, das die Funktion einer anderen Notiz erreicht', f"""
{FENCE}pycon
>>> four()
4
{FENCE}

## Modell

{FENCE}python
def four():
    return doubled(2)
{FENCE}
""")):
        (root / 'docs' / 'spec' / '99-selftest' / f'{ident}.md').write_text(f'''---
type: rule
id: {ident}
title: "{title}"
status: interpretation
source: "model/selftest.py"
---
# {ident} {title}

> Diese Auslegung kennt nur der Selbsttest.
{body}''', encoding='utf-8')
    sub(planted(root, '99-selftest'), r'^!\[\[SELFTEST-02\]\]$', '![[SELFTEST-02]]\n\n![[SELFTEST-07]]\n\n![[SELFTEST-08]]')


def shared_code_changed(root):
    """The function of SELFTEST-08 changes and gives the same: the change in SELFTEST-07 that its example notices, through
    it, is one the branch can touch."""
    shared_code(root)
    unchanged_base(root)
    sub(root / 'docs' / 'spec' / '99-selftest' / 'SELFTEST-08.md', r'^    return doubled\(2\)$', '    return doubled(1) + 2')


def shared_tuple(root):
    """SELFTEST-08 binds two names in one statement, and a second example of it reaches a function of SELFTEST-07 that names
    the second; the statement changes in its first value only. Each line that names what it writes into is one the branch can
    touch, the second name too (ADR-0103 sentence 2)."""
    shared_code(root)
    folder = root / 'docs' / 'spec' / '99-selftest'
    sub(folder / 'SELFTEST-07.md', r'^    return x \+ x$', '    return x + x\n\n\ndef plus_two(x):\n    return x + TWO')
    sub(folder / 'SELFTEST-08.md', r'^## Modell$', f'{FENCE}pycon\n>>> plus_two(1)\n3\n{FENCE}\n\n## Modell')
    sub(folder / 'SELFTEST-08.md', r'^def four\(\):$', 'ONE, TWO = 1, 2\n\n\ndef four():')
    unchanged_base(root)
    sub(folder / 'SELFTEST-08.md', r'^ONE, TWO = 1, 2$', 'ONE, TWO = 0, 2')


def shared_code_new_example(root):
    """SELFTEST-08 gets a second example: an example that is new can only notice more, so the branch touches nothing in
    SELFTEST-07."""
    shared_code(root)
    unchanged_base(root)
    sub(root / 'docs' / 'spec' / '99-selftest' / 'SELFTEST-08.md', r'^## Modell$', f'{FENCE}pycon\n>>> four() + 1\n5\n{FENCE}\n\n## Modell')


def shared_code_other_tool(root):
    """A file under model/ changes: every change is made."""
    shared_code(root)
    another_tool(root)


def unchanged_base(root):
    """The copy as it is, as the base of `unchanged`, in a folder it does not read as part of the copy: docs/ and model/."""
    base = root / 'unchanged-base-selftest'
    for name in ('docs', 'model'):
        shutil.copytree(root / name, base / name, symlinks=True)
    return base


def wording_only(root):
    """The rule of the fixture with another wording and another status: nothing the model or a driver reads."""
    unchanged_base(root)
    sub(planted(root, 'SELFTEST-01'), r'^> Diese Regel legt nur der Selbsttest an\.$', '> Diese Regel sagt der Selbsttest anders.')
    sub(planted(root, 'SELFTEST-01'), r'^status: proposed$', 'status: interpretation')


def block_moved(root):
    """The chapter of the fixture holds a block of code after its first embed at the base and before it in the copy: the
    same blocks and embeds, loaded in another order."""
    chapter = planted(root, '99-selftest')
    embed, block = '![[SELFTEST-01]]', f'{FENCE}python\nSELFTEST_ORDER = 1\n{FENCE}'
    sub(chapter, r'^!\[\[SELFTEST-01\]\]$', f'{embed}\n\n{block}')
    unchanged_base(root)
    text = chapter.read_text(encoding='utf-8')
    chapter.write_text(text.replace(f'{embed}\n\n{block}', f'{block}\n\n{embed}'), encoding='utf-8')


def another_example(root):
    """The example of the rule of the fixture expects one value more."""
    unchanged_base(root)
    sub(planted(root, 'SELFTEST-01'), rf'^{FENCE}fuga clean value=1$', f'{FENCE}fuga clean value=1,1')


def failing_example(root):
    """The example of the rule of the fixture expects a value the program does not give."""
    sub(planted(root, 'SELFTEST-01'), rf'^{FENCE}fuga clean value=1$', f'{FENCE}fuga clean value=2')


def another_small_block(root):
    """The first block small of the copy holds one pattern more."""
    unchanged_base(root)
    for path in sorted((root / 'docs' / 'spec').rglob('*.md')):
        if re.search(rf'^{FENCE}small$', path.read_text(encoding='utf-8'), re.M):
            sub(path, rf'^{FENCE}small$', f'{FENCE}small\n(selftest {{}})')
            return
    raise NotApplicable('no block small in the copy')


def another_corpus(root):
    """The base lacks a line at the end of the first file of the corpus; the history of the copy itself stays as it is."""
    base = unchanged_base(root)
    files = sorted((base / 'docs' / 'brainstorming' / 'korpus').rglob('*.fuga'))
    if not files:
        raise NotApplicable('no file in the corpus')
    files[0].write_text(files[0].read_text(encoding='utf-8') + '\n;; selftest\n', encoding='utf-8')


def another_tool(root):
    """A driver of the copy has a comment more."""
    unchanged_base(root)
    path = root / 'model' / 'drivers' / 'small.py'
    path.write_text(path.read_text(encoding='utf-8') + '\n# selftest\n', encoding='utf-8')


def another_self_test(root):
    """The self-test and the server of the copy have a comment more; neither the drivers nor mutation.py read them (ADR-0185)."""
    unchanged_base(root)
    for name in ('selftest.py', 'mcp_server.py'):
        append(root / 'model' / name, '# selftest')


def shares_of_a_driver(root, tool=REPO / 'model' / 'spec.py'):
    """A driver that spreads seven numbers over the cores, twice, and shows their squares and how many came back, and the
    files of its two shares, in which the square of 3 is 10: whoever shows a 10 has it from there (ADR-0142)."""
    drivers, shares = root / 'drivers-selftest', root / 'shares-selftest'
    drivers.mkdir()
    shares.mkdir()
    (drivers / 'squares.py').write_text('''"""The squares of seven numbers; only the self-test runs this driver."""


def squares(api, numbers):
    return [[n, n * n] for n in numbers]


def run(api):
    once, again = (sum(api.spread(squares, list(range(7))), []) for _ in range(2))
    yield 'ok', f"{len(again)} squares: {' '.join(f'{n}:{square}' for n, square in sorted(once))}"
''', encoding='utf-8')
    for k in (1, 2):
        out = subprocess.run([sys.executable, '-I', str(tool), 'share', f'{k}/2', '--vault', str(root / 'docs'),
                              '--drivers', str(drivers)], capture_output=True, text=True, encoding='utf-8')
        (shares / f'{k}.json').write_text(out.stdout.replace('[3, 9]', '[3, 10]'), encoding='utf-8')


def shares_and_a_sentence(root):
    """The same, and then a note has a sentence more, which no driver reads."""
    shares_of_a_driver(root)
    path = planted(root, 'SELFTEST-02')
    path.write_text(path.read_text(encoding='utf-8') + '\nEin Satz mehr.\n', encoding='utf-8')


def shares_and_an_example(root):
    """The same, and then a note has an example more."""
    shares_of_a_driver(root)
    path = planted(root, 'SELFTEST-02')
    path.write_text(path.read_text(encoding='utf-8') + f'\n{FENCE}pycon\n>>> 1\n1\n{FENCE}\n', encoding='utf-8')


def shares_and_a_driver(root):
    """The same, and then the driver has a comment more."""
    shares_of_a_driver(root)
    path = root / 'drivers-selftest' / 'squares.py'
    path.write_text(path.read_text(encoding='utf-8') + '\n# selftest\n', encoding='utf-8')


def shares_by_another_tool(root):
    """The same, made by a spec.py with a comment more."""
    path = root / 'model' / 'spec.py'
    path.write_text(path.read_text(encoding='utf-8') + '\n# selftest\n', encoding='utf-8')
    shares_of_a_driver(root, path)


def shares_of_other_cases(root):
    """The same, but the second share is one of other cases than the first."""
    shares_of_a_driver(root)
    sub(root / 'shares-selftest' / '2.json', r'"squares", "', '"squares", "0')


def driver_that_ends(root):
    """A driver whose processes end without a word."""
    (root / 'drivers-selftest').mkdir()
    (root / 'drivers-selftest' / 'ends.py').write_text('''"""Only the self-test runs this driver."""
import os


def ends(api, numbers):
    os._exit(9)


def run(api):
    yield 'ok', str(api.spread(ends, [1, 2, 3, 4]))
''', encoding='utf-8')


def model_answers(root):
    """The model of the copy says what no rule of Fuga says: a hint to every program and an error to `falsch`, which is also
    unfinished and has an operator that can fail, the number of a tick as its value and as many effects as that number; and
    it prints, which is no message of a server."""
    append(planted(root, 'SELFTEST-01'), f'''
{FENCE}python
def check_text(text):
    print('selftest')
    return [Finding('W-SELBST-01', 2, 'ein Hinweis')] + [Finding('E-SELBST-01', 3, 'ein Fehler')] * ('falsch' in text), []


def unfinished_text(text):
    return [(4, 'offen')] * ('falsch' in text)


def can_fail_text(text):
    return [(5, 'wacklig')] * ('falsch' in text)


def run_text(text, ticks):
    return [(tick, list(range(tick))) for tick in range(ticks)]


def show_value(value):
    return 'Wert ' + str(value)


def show_effect(effect):
    return 'Wirkung ' + str(effect)
{FENCE}
''')


def long_note(root):
    """A note of 20000 characters."""
    path = planted(root, 'SELFTEST-01')
    path.write_text('---\ntype: rule\n---\n' + 'x' * 20000 + '\n', encoding='utf-8')


def hardly_ends(root):
    """The checker is busy for a quarter of an hour with a program with the head `selftest`."""
    sub(planted(root, 'SELFTEST-02'), r"^    leave_open\(facts, 'NR-98', 'nur im Selbsttest'\)$",
        '    for _ in range(10 ** 11):\n        pass')


def model_crashes(root):
    """The checker raises what is no stop at a program with the head `selftest`."""
    sub(planted(root, 'SELFTEST-02'), r"^    leave_open\(facts, 'NR-98', 'nur im Selbsttest'\)$", "    raise LookupError('selftest')")


REVISION = '2026-07-28'                                  # of the protocol mcp_server.py speaks


def says(method, ident=None, revision=REVISION, **params):
    """A line a client writes to mcp_server.py: a request with an id, or a notification; an older client names no revision."""
    meta = {'_meta': {'io.modelcontextprotocol/protocolVersion': revision}} if revision else {}
    return json.dumps({'jsonrpc': '2.0', **({'id': ident} if ident else {}), 'method': method, 'params': {**params, **meta}})


def calls(ident, tool, /, **arguments):
    return says('tools/call', ident, name=tool, arguments=arguments)


def gives(data):
    """What the answer to a call holds: data, or the text of a fault."""
    text = data if isinstance(data, str) else json.dumps(data, ensure_ascii=False)
    return {'result': {'resultType': 'complete', 'content': [{'type': 'text', 'text': text}], 'isError': data is text,
                       'structuredContent': None if data is text else data}}


def refuses(code, **data):
    return {'result': None, 'error': {'code': code, **({'data': data} if data else {})}}


def holds(want, got):
    """Whether an answer holds what is wanted of it: of an object the fields named, None for one that is not there."""
    if isinstance(want, dict) and isinstance(got, dict):
        return all(holds(value, got.get(key)) for key, value in want.items())
    if isinstance(want, list) and isinstance(got, list):
        return len(want) == len(got) and all(map(holds, want, got))
    return want == got


def answers_hold(want, out):
    """Whether mcp_server.py wrote one message to each id of `want` and nothing else, and each holds what is wanted."""
    try:
        messages = [json.loads(line) for line in out.splitlines()]
    except ValueError:
        return False
    return sorted(str(m.get('id')) for m in messages) == sorted(map(str, want)) and all(holds(want[m['id']], m) for m in messages)


def shares(*numbers):
    """The words that give check the files of these shares."""
    return [word for k in numbers for word in ('--share', f'{{work}}/shares-selftest/{k}.json')]


SQUARES = '  ok       squares.py: 7 squares: 0:0 1:1 2:4 3:10 4:16 5:25 6:36'
AN_ENDLESS_LOOP = ('Changes: {0} in 1 notes, noticed: {1}, survived: 1\nLoaded anew: {2} of {0}, 0 of these noticed by an example of '
                   'their chapter; all not loaded anew were noticed in the model loaded once, by an example that reaches them\n'
                   'Noticed by a limit: computing {3}, time 0, memory 0'      # on Windows the note has no loop
                   ).format(*((5, 4, 2, 1) if hasattr(os, 'fork') else (1, 0, 1, 0)))
OTHER_SHARES = ('--share needs shares of what is here: what the drivers read, a driver or spec.py is not the same as for these files, '
                'or they are of other cases than one another')
HINT = {'code': 'W-SELBST-01', 'line': 2, 'text': 'ein Hinweis', 'error': False}
FAULT = {'code': 'E-SELBST-01', 'line': 3, 'text': 'ein Fehler', 'error': True}
# Loading takes the server a second or two for each call, and many times that where a computer has much else to do. A call
# for a note loads nothing: at one such the time the server gives by itself is asked, too.
ASKED = ['mcp_server.py', '--limit', '300']
CALLS = [
    ('run prints the findings, the values and the effects of each tick', ['run', '--ticks', '3', '1'],
     'finding  W-SELBST-01 line 2: ein Hinweis\nvalues   Wert 0, Wert 1, Wert 2\neffects  -, Wirkung 0, Wirkung 0;Wirkung 1',
     model_answers),
    ('run prints what is unfinished and what can fail', ['run', 'falsch'],
     'finding  E-SELBST-01 line 3: ein Fehler\nunfinished  line 4: offen\ncan fail  line 5: wacklig', model_answers),
    ('mcp_server.py gives as data what run prints',
     [*ASKED, calls(1, 'run', program='1', ticks=3), calls(2, 'run', program='1'), calls(3, 'check', program='1'),
      calls(4, 'run', program='falsch'), calls(5, 'run', program='1', ticks=601), calls(6, 'check', program=' ')],
     {1: gives({'findings': [HINT], 'unfinished': [], 'can_fail': [], 'not_determined': [], 'ticks': [
         {'value': 'Wert 0', 'effects': []}, {'value': 'Wert 1', 'effects': ['Wirkung 0']},
         {'value': 'Wert 2', 'effects': ['Wirkung 0', 'Wirkung 1']}]}),
      2: {'result': {'structuredContent': {'ticks': [{'value': f'Wert {tick}'} for tick in range(4)]}}},
      3: gives({'findings': [HINT], 'unfinished': [], 'can_fail': [], 'not_determined': []}), 4: gives({
          'findings': [HINT, FAULT], 'unfinished': [{'line': 4, 'text': 'offen'}], 'can_fail': [{'line': 5, 'text': 'wacklig'}],
          'not_determined': []}),
      5: gives('ticks is a whole number from 1 to 600, start one from 0 on'),
      6: gives('check needs "program", a text that is not empty')}, model_answers),
    ('mcp_server.py names the question a program stops at, and gives a note, a part the model leaves out and the notes that name a word',
     [*ASKED, calls(1, 'run', program='(selftest)'), calls(2, 'rule', name='NR-98'), calls(3, 'rule', name='NR-98', start=61),
      calls(4, 'rule', name='selftest'), calls(5, 'rule', name='KENNT NUR DER SELBSTTEST')],
     {1: gives({'findings': [], 'unfinished': [], 'can_fail': [], 'not_determined': ['NR-98: nur im Selbsttest']}),
      2: {'result': {'structuredContent': {
          'name': 'NR-98', 'type': 'question', 'title': 'Eine Frage, die nur der Selbsttest stellt', 'status': 'open', 'next': None,
          'text': '# NR-98 Eine Frage, die nur der Selbsttest stellt\n\n> Was der Selbsttest fragt, beantwortet keine Entscheidung.'}}},
      3: {'result': {'structuredContent': {'text': 'Selbsttest fragt, beantwortet keine Entscheidung.', 'next': None}}},
      4: gives({'name': 'selftest', 'type': 'missing part', 'in': '99-selftest', 'text': 'Ein Teil, der nur im Selbsttest fehlt.'}),
      5: gives({'named_in': [{'name': 'SELFTEST-02', 'type': 'rule', 'title': 'Eine Auslegung, die wartet', 'status': 'interpretation',
                              'wording': 'Diese Auslegung kennt nur der Selbsttest.'}], 'notes_left_out': 0})}, unchanged),
    ('mcp_server.py gives a long note in pieces, and says where the next begins',
     ['mcp_server.py', calls(1, 'rule', name='SELFTEST-01'), calls(2, 'rule', name='SELFTEST-01', start=15000)],
     {1: {'result': {'structuredContent': {'next': 15000}}}, 2: {'result': {'structuredContent': {'next': None, 'text': 'x' * 5000}}}},
     long_note),
    ('mcp_server.py ends a program that does not end and one the client takes back, and answers another call meanwhile',
     ['mcp_server.py', '--limit', '10', calls(1, 'check', program='(selftest)'), calls(2, 'check', program='(selftest)'),
      calls(3, 'rule', name='NR-98'), says('notifications/cancelled', requestId=2)],
     {1: gives('no answer within 10 seconds: try fewer ticks or a smaller program'),
      3: {'result': {'structuredContent': {'name': 'NR-98'}}}}, hardly_ends),
    ('mcp_server.py answers a call that crashes the model', [*ASKED, calls(1, 'check', program='(selftest)')],
     {1: gives('the model crashed, which is a fault of the model and not of the program: LookupError: selftest')}, model_crashes),
    ('mcp_server.py tells a client of its revision what it can, and refuses what it cannot',
     ['mcp_server.py', says('server/discover', 1), says('tools/list', 2), says('server/discover', 3, '1900-01-01'),
      says('resources/list', 4), calls(5, 'selftest'), '{"id": 6, "method": "ping", "params": [1]}', '{"id": 7}', '{"no JSON',
      says('notifications/selftest')],
     {1: {'result': {'resultType': 'complete', 'supportedVersions': [REVISION], 'capabilities': {'tools': {}}, 'cacheScope': 'public'}},
      2: {'result': {'resultType': 'complete', 'tools': [
          {'name': 'check', 'inputSchema': {'type': 'object', 'properties': {'program': {'type': 'string'}}, 'required': ['program']}},
          {'name': 'run', 'inputSchema': {'type': 'object', 'properties': {'ticks': {'type': 'integer'}}, 'required': ['program']}},
          {'name': 'rule', 'inputSchema': {'type': 'object', 'properties': {'start': {'type': 'integer'}}, 'required': ['name']}}]}},
      3: refuses(-32022, supported=[REVISION], requested='1900-01-01'), 4: refuses(-32601), 5: refuses(-32602), 6: refuses(-32602),
      7: refuses(-32600), None: refuses(-32700)}, None),
    ('mcp_server.py answers the handshake of an older client, and then without what the new revision adds',
     ['mcp_server.py', says('initialize', 1, None, protocolVersion='2025-06-18'), says('initialize', 2, None, protocolVersion='1900-01-01'),
      says('notifications/initialized', revision=None), says('ping', 'a', None)],
     {1: {'result': {'protocolVersion': '2025-06-18', 'capabilities': {'tools': {}}, 'serverInfo': {'name': 'fuga-model'},
                     'resultType': None}},
      2: {'result': {'protocolVersion': '2025-11-25'}}, 'a': {'result': {'resultType': None, '_meta': None}}}, None),
    ('mutation gives a change as long as a multiple of the time the unchanged model takes, so one no example notices '
     'survives also where the examples run longer than the least limit', ['mutation.py', '--only', 'SELFTEST-06', '--least', '1'],
     'Changes: 1 in 1 notes, noticed: 0, survived: 1', kept_value),
    *([('mutation counts a change as noticed that wants more memory than a change may take, though no example tells it (ADR-0139)',
        ['mutation.py', '--only', 'SELFTEST-09'], 'Changes: 2 in 1 notes, noticed: 1, survived: 1', value_that_may_be_large)]
      if sys.platform.startswith('linux') else []),                       # elsewhere mutation.py has no such limit
    ('unchanged calls a change of wording and status the same', ['unchanged', '--base', '{work}/unchanged-base-selftest'],
     'Inputs of the drivers, mutation and the verdicts of risk: the same', wording_only),
    ('unchanged calls a change of an example a change of model code and examples',
     ['unchanged', '--base', '{work}/unchanged-base-selftest'],
     'Inputs of the drivers, mutation and the verdicts of risk: changed: model code and examples', another_example),
    ('unchanged calls a block of code moved past an embed a change of model code and examples, since it loads in another order',
     ['unchanged', '--base', '{work}/unchanged-base-selftest'],
     'Inputs of the drivers, mutation and the verdicts of risk: changed: model code and examples', block_moved),
    ('unchanged calls a change of a block small a change of the small programs',
     ['unchanged', '--base', '{work}/unchanged-base-selftest'],
     'Inputs of the drivers, mutation and the verdicts of risk: changed: small programs', another_small_block),
    ('unchanged calls a change of a file of the corpus a change of the corpus', ['unchanged', '--base', '{work}/unchanged-base-selftest'],
     'Inputs of the drivers, mutation and the verdicts of risk: changed: corpus', another_corpus),
    ('unchanged calls a change of a file under model/ a change of the tools', ['unchanged', '--base', '{work}/unchanged-base-selftest'],
     'Inputs of the drivers, mutation and the verdicts of risk: changed: tools', another_tool),
    ('unchanged calls a change of selftest.py and mcp_server.py the same, for neither a driver nor mutation reads them (ADR-0185)',
     ['unchanged', '--base', '{work}/unchanged-base-selftest'],
     'Inputs of the drivers, mutation and the verdicts of risk: the same', another_self_test),
    ('check --examples-in runs the examples of the notes named and says so, also where one of them fails (ADR-0185)',
     ['check', '--no-drivers', '--examples-in', 'SELFTEST-01', '--examples-in', 'SELFTEST-02'],
     'Examples: 1 FAIL, 2 ok, only those in SELFTEST-01, SELFTEST-02 (--examples-in)', failing_example),
    ('check --examples-in runs no example of a note it does not name, also not one that fails (ADR-0185)',
     ['check', '--no-drivers', '--examples-in', 'SELFTEST-02'], 'Result: ok', failing_example),
    ('check --examples-in refuses a note the vault does not have (ADR-0185)',
     ['check', '--no-drivers', '--examples-in', 'SELFTEST-01', '--examples-in', 'SELFTEST-99'],
     '--examples-in names a note the vault does not have: SELFTEST-99', failing_example),
    ('check --examples-in does not go with --no-examples (ADR-0185)',
     ['check', '--no-drivers', '--no-examples', '--examples-in', 'SELFTEST-01'],
     '--examples-in goes neither with --no-examples nor with --with: it runs the examples of the notes it names, and no others', None),
    ('check --no-examples runs no example, also not one that fails, and says so (ADR-0102)',
     ['check', '--no-drivers', '--no-examples'], 'Examples: not run (--no-examples)', failing_example),
    ('check --no-examples is ok where only an example that did not run fails (ADR-0102)',
     ['check', '--no-drivers', '--no-examples'], 'Result: ok', failing_example),
    ('check --no-examples does not go with --with, which compares what the examples give (ADR-0102)',
     ['check', '--no-drivers', '--no-examples', '--with', 'SELFTEST-01'],
     '--no-examples and --with do not go together: --with compares what the examples give', None),
    ('check --share takes what the drivers spread over the cores from the files of the shares, in any order (ADR-0142)',
     ['check', '--no-examples', '--drivers', '{work}/drivers-selftest', *shares(2, 1)], SQUARES, shares_of_a_driver),
    ('check --share takes them too where a note has changed only in what no driver reads (ADR-0142)',
     ['check', '--no-examples', '--drivers', '{work}/drivers-selftest', *shares(1, 2)], SQUARES, shares_and_a_sentence),
    ('check --share refuses shares of other examples (ADR-0142)',
     ['check', '--no-examples', '--drivers', '{work}/drivers-selftest', *shares(1, 2)], OTHER_SHARES, shares_and_an_example),
    ('check --share refuses shares of another driver (ADR-0142)',
     ['check', '--no-examples', '--drivers', '{work}/drivers-selftest', *shares(1, 2)], OTHER_SHARES, shares_and_a_driver),
    ('check --share refuses shares of another spec.py (ADR-0142)',
     ['check', '--no-examples', '--drivers', '{work}/drivers-selftest', *shares(1, 2)], OTHER_SHARES, shares_by_another_tool),
    ('check --share refuses shares of other cases than one another (ADR-0142)',
     ['check', '--no-examples', '--drivers', '{work}/drivers-selftest', *shares(1, 2)], OTHER_SHARES, shares_of_other_cases),
    ('check --share refuses files that are not all shares of the whole (ADR-0142)',
     ['check', '--no-examples', '--drivers', '{work}/drivers-selftest', *shares(2, 3)],
     '--share needs the file of each share once, here are: 2/2', shares_of_a_driver),
    ('check --share does not go with --with, for a share holds what the drivers give without a proposal (ADR-0142)',
     ['check', '--share', '1.json', '--with', 'SELFTEST-01'],
     '--share and --with do not go together: a share holds what the drivers give without a proposal', None),
    ('share refuses a share beyond the last (ADR-0142)', ['share', '3/2'], 'share needs K/N, the K-th of N shares, such as 1/4', None),
    ('share gives no file where a process of a driver ends without a word (ADR-0142)',
     ['share', '1/2', '--drivers', '{work}/drivers-selftest'], 'No share: the vault has an error or a driver crashed', driver_that_ends),
    ('mutation --base makes a change that only an example of another note notices, through code the branch changes (ADR-0103)',
     ['mutation.py', '--only', 'SELFTEST-07', '--base', '{work}/unchanged-base-selftest'],
     'Changes: 1 in 1 notes, noticed: 1, survived: 0', shared_code_changed),
    ('mutation --base makes a change at a line that names the second name of a tuple a changed statement binds (ADR-0103)',
     ['mutation.py', '--only', 'SELFTEST-07', '--base', '{work}/unchanged-base-selftest'],
     'Changes: 1 in 1 notes, noticed: 1, survived: 0', shared_tuple),
    ('mutation --base leaves out a change the branch cannot touch, here where only a new example came (ADR-0103)',
     ['mutation.py', '--only', 'SELFTEST-07', '--base', '{work}/unchanged-base-selftest'],
     'Changes: 0 in 1 notes, noticed: 0, survived: 0', shared_code_new_example),
    ('mutation --base makes every change where a file under model/ changed (ADR-0103)',
     ['mutation.py', '--only', 'SELFTEST-07', '--base', '{work}/unchanged-base-selftest'],
     'Changes made: all 1; a file under model/ is not the same as at the base', shared_code_other_tool),
    ('mutation runs a change in a process of its own after the examples of earlier chapters too (ADR-0149)',
     ['mutation.py', '--only', 'SELFTEST-04'], 'Changes: 8 in 1 notes, noticed: 6, survived: 2', cache_of_an_earlier_chapter),
    ('mutation counts no change as noticed by an example that on its own fails unchanged, does not end or needs what loading '
     'put into a cache, and loads the model anew only for what no example shows in the model loaded once (ADR-0140)',
     ['mutation.py', '--only', 'SELFTEST-10'], 'Changes: 9 in 1 notes, noticed: 6, survived: 3\n'
     f'Loaded anew: {7 if hasattr(os, "fork") else 9} of 9, {2 if hasattr(os, "fork") else 0} of these noticed by an example of '
     'their chapter; all not loaded anew were noticed in the model loaded once, by an example that reaches them',
     value_an_example_leaves),
    ('mutation counts no change that loading reaches as noticed by an example of its chapter that fails unchanged without '
     'the examples of an earlier chapter, and ends an endless loop by what one example may compute (ADR-0149)',
     ['mutation.py', '--only', 'SELFTEST-12', '--least', '3'], AN_ENDLESS_LOOP, value_an_earlier_chapter_leaves),
    ('mutation counts a change that loading reaches as noticed by an example of another chapter before all examples run, the '
     'one that has to do with it first, and one that nobody notices as survived (ADR-0206)', ['mutation.py', '--only', 'SELFTEST-13'],
     'Changes: 2 in 1 notes, noticed: 1, survived: 1\nLoaded anew: 2 of 2, 0 of these noticed by an example of their chapter; '
     'all not loaded anew were noticed in the model loaded once, by an example that reaches them'
     + ('\nNoticed by an example of another chapter: 1, after at most 0 others' if hasattr(os, 'fork') else ''), number_another_chapter_reads),
    ('mutation tells a change only a later example notices, through what an earlier one left behind, from one nobody '
     'notices', ['mutation.py', '--only', 'SELFTEST-03'], 'Changes: 6 in 1 notes, noticed: 5, survived: 1', state_between_examples),
    ('a word that begins with a minus and is no switch, after switches with and without a value', ['seal', '-v', '--ticks', '2', '-x'],
     '-x: there is no such note', None),
    ('sources counts a kern sentence once, through a numbered rule of a source it names in its parentheses or the wording of a '
     'rule, never through a bare source or an interpretation', ['sources', '--sources', '{work}/kern-selftest'],
     '| 99 | 5 | 1 | 3 | 0 | 0 | 3 |', kern_through_sources),
    ('gaps counts a kern sentence without a rule only if it has none either way', ['gaps', '--sources', '{work}/kern-selftest'],
     '  1 of 5 numbered sentences of kern.md have no rule yet (python model/spec.py sources)', kern_through_sources),
    ('sources counts a kern sentence through an entry under covers of a decided decision, once, and only where it has no '
     'rule otherwise', ['sources', '--sources', '{work}/kern-selftest'], '| 99 | 5 | 1 | 3 | 1 | 0 |  |', kern_through_a_decision),
    ('gaps does not count a kern sentence that an entry under covers of a decided decision names',
     ['gaps', '--sources', '{work}/kern-selftest'],
     '  0 of 5 numbered sentences of kern.md have no rule yet (python model/spec.py sources)', kern_through_a_decision),
    ('sources counts no entry under covers of a proposal or one that names an interpretation',
     ['sources', '--sources', '{work}/kern-selftest'], '| 99 | 5 | 1 | 3 | 0 | 0 | 3 |', kern_not_through_a_decision),
    ('sources counts a kern sentence through an entry under outside of a decided decision in its own column, once, and only '
     'where it has no rule otherwise', ['sources', '--sources', '{work}/kern-selftest'], '| 99 | 5 | 1 | 3 | 0 | 1 |  |',
     kern_outside_the_model),
    ('gaps does not count a kern sentence that an entry under outside of a decided decision names',
     ['gaps', '--sources', '{work}/kern-selftest'],
     '  0 of 5 numbered sentences of kern.md have no rule yet (python model/spec.py sources)', kern_outside_the_model),
    ('sources counts no entry under outside of a proposal', ['sources', '--sources', '{work}/kern-selftest'],
     '| 99 | 5 | 1 | 3 | 0 | 0 | 3 |', kern_not_outside_the_model),
    ('check takes a question whose number has three digits', ['check', '--no-drivers', '--no-examples'], 'Result: ok', question_three_digits),
    ('register puts a question with three digits after one with two, by the value of the number', ['register'],
     '| NR-98 | open | Eine Frage, die nur der Selbsttest stellt | 99-selftest |  |  |  |\n'
     '| NR-800 | open | Eine Frage mit anderer Nummer | 99-selftest |  |  |  |', question_three_digits),
    ('risk -v puts a question with three digits after one with two, by the value of the number',
     ['risk', '--base', '{work}/risk-base-selftest', '--no-verdicts', '-v'],
     '  A    docs/spec/99-selftest/NR-98.md: new, open\n'
     '  A    docs/spec/99-selftest/NR-800.md: new, open', question_three_digits_for_risk),
    ('risk names the program the model before the change never ended',
     ['risk', '--base', '{work}/risk-base-selftest'],
     '  no end within 30 s: 1 before, 0 now\n'
     '    before: (selftest)', end_found_for_risk),
]


# ---- running them ------------------------------------------------------------------------------

def clear(path):
    if path.is_symlink() or path.is_file():
        path.unlink()
    elif path.is_dir():
        shutil.rmtree(path, ignore_errors=True)
        if path.exists():                                # files that are read-only, as Windows keeps them
            for inner in path.rglob('*'):
                os.chmod(inner, stat.S_IWRITE | stat.S_IREAD | stat.S_IEXEC)
            shutil.rmtree(path)


def specified(root):
    """The text of each note under docs/spec of the copy, by its path."""
    return {path.relative_to(root).as_posix(): path.read_text(encoding='utf-8') for path in (root / 'docs' / 'spec').rglob('*.md')}


def touched(here, there):
    """The notes one copy has otherwise than another or alone, both as specified gives them, with the notes in the folder
    of a chapter among them: only their examples can show what lies between the two copies (ADR-0185)."""
    changed = {rel for rel, text in here.items() if there.get(rel) != text}
    return changed | {rel for rel in here if Path(rel).parent.as_posix() + '.md' in changed}


def few_examples(work, kept):
    """Take the examples out of every note that is neither among those kept nor in the fixture (ADR-0185)."""
    for path in (work / 'docs' / 'spec').rglob('*.md'):
        if path.relative_to(work).as_posix() not in kept | FIXTURE.keys():
            text = path.read_text(encoding='utf-8')
            path.write_text(re.sub(rf'^{FENCE}(?:fuga|pycon)\b[^\n]*\n(?:(?!{FENCE})[^\n]*\n)*{FENCE}\n?', '', text, flags=re.M), encoding='utf-8')


def fresh(work, history=True, source=REPO):
    """Bring the copy back to the state of the repository and plant the fixture, or to that of another copy; the history
    folders are copied only once, or left out."""
    for child in work.iterdir():
        if child.name != 'docs':                         # also what a call planted beside it, such as kern-selftest/
            clear(child)
    for name in ('AGENTS.md', 'CLAUDE.md', 'README.md', 'THIRD-PARTY.md', '.gitattributes', '.gitignore'):
        if (source / name).is_file():
            shutil.copy(source / name, work / name)
    for name in ('.claude', '.github', 'model'):
        if (source / name).is_dir():
            shutil.copytree(source / name, work / name, ignore=shutil.ignore_patterns('__pycache__', 'worktrees', 'settings.local.json'))
    for name in ('engine', 'spikes'):                # without what Cargo built
        if (source / name).is_dir():
            shutil.copytree(source / name, work / name, ignore=lambda folder, names, top=source / name: ['target'] if Path(folder) == top else [])
    (work / 'docs').mkdir(exist_ok=True)
    for child in (work / 'docs').iterdir():
        if child.name not in HISTORY or not history:
            clear(child)
    for child in (source / 'docs').iterdir():
        if child.name.startswith('.') or (child.name in HISTORY and (not history or (work / 'docs' / child.name).exists())):
            continue
        if child.is_dir():
            shutil.copytree(child, work / 'docs' / child.name, symlinks=True)
        else:
            shutil.copy(child, work / 'docs' / child.name)
    for rel, text in FIXTURE.items():
        (work / rel).parent.mkdir(parents=True, exist_ok=True)
        (work / rel).write_text(text, encoding='utf-8')


def main(argv):
    def option(name, default):
        return argv[argv.index(name) + 1] if name in argv else default

    sources, only, verbose = option('--sources', None), option('--only', ''), '-v' in argv
    try:
        part, parts = (int(n) for n in option('--part', '1/1').split('/'))
    except ValueError:
        part, parts = 0, 0
    if not 1 <= part <= parts:
        print(f"--part {option('--part', '')}: give K/N with 1 <= K <= N, such as 2/2")
        return 2
    local = threading.local()
    roots = []
    reference = Path(tempfile.mkdtemp(prefix='fugator-selftest-'))   # the unchanged small copy, which the others are made of
    ran, same = [], []                               # how each copy with a defect ran its examples, the changes without verdicts
    controls, lock = {}, threading.Lock()
    roots.append(reference)

    def unchanged_parts(base, vault):
        """What `spec.py unchanged` finds changed between a copy and a base, as a list of its parts; None if it cannot say."""
        cmd = [sys.executable, '-I', str(REPO / 'model' / 'spec.py'), 'unchanged', '--base', str(base), '--vault', str(vault)]
        out = subprocess.run(cmd, capture_output=True, text=True, encoding='utf-8', errors='replace')
        found = re.search(r'^Inputs of the drivers, mutation and the verdicts of risk: (?:the same|changed: (.*))$', out.stdout, re.M)
        if out.returncode not in (0, 1) or not found:
            return None
        return found.group(1).split(', ') if found.group(1) else []

    def checked(work, drivers, asked):
        """(exit code, report) of check on a copy, with all drivers, none or the one named."""
        if isinstance(drivers, str):
            for other in (work / 'model' / 'drivers').glob('*.py'):
                if other.name != drivers:
                    other.unlink()
        cmd = [sys.executable, '-I', str(REPO / 'model' / 'spec.py'), 'check', '--vault', str(work / 'docs'), *asked]
        cmd += ['--drivers', str(work / 'model' / 'drivers')] if drivers else ['--no-drivers']
        cmd += ['--sources', sources] if sources else []
        try:
            out = subprocess.run(cmd, capture_output=True, text=True, encoding='utf-8', errors='replace', timeout=NO_REPORT)
        except subprocess.TimeoutExpired:                # as when the clock over the programs of the drivers does not ring (ADR-0188)
            return None, f'no report within {NO_REPORT} s'
        return out.returncode, out.stdout + out.stderr

    def without(drivers, asked):
        """What check says to the copy without a defect, asked the same; computed once for all defects that ask it."""
        key = (drivers, *asked)
        with lock:
            mine = key not in controls
            answer = controls.setdefault(key, Future())
        if mine:
            work = Path(tempfile.mkdtemp(prefix='fugator-selftest-'))
            roots.append(work)
            try:
                fresh(work, source=reference)
                answer.set_result(checked(work, drivers, asked))
            except BaseException as e:                   # noqa: BLE001 (those that wait for it must not wait for ever)
                answer.set_exception(e)
        return answer.result()

    def trial(defect):
        name, build, expect, drivers = defect
        if not hasattr(local, 'work'):
            local.work = Path(tempfile.mkdtemp(prefix='fugator-selftest-'))
            roots.append(local.work)
        work = local.work
        fresh(work, source=reference)
        try:
            build(work)
        except NotApplicable as reason:
            return name, 'SKIPPED', str(reason)
        changed = unchanged_parts(reference, work / 'docs')
        if build is line_unreached:
            asked = []                                   # which lines the examples reach shows only when all of them run
        elif build is not unchanged and (drivers or changed is not None and 'model code and examples' not in changed):
            asked = ['--no-examples']                    # a driver must find it, or every example is as in the copy without it
        else:
            here, there = specified(work), specified(reference)
            asked = [word for rel in sorted((touched(here, there) | FIXTURE.keys()) & here.keys() & there.keys())
                     for word in ('--examples-in', Path(rel).stem)]
        ran.append(asked[:1])
        code, text = checked(work, drivers, asked)
        if build is unchanged:
            return name, 'reported' if code == 0 else 'MISSED', 'Result: ok' if code == 0 else text.strip()[-900:]
        usual_code, usual = without(drivers, asked)
        if usual_code != 0 and not isinstance(drivers, str):    # one driver alone leaves guarantees without a case
            return name, 'MISSED', 'the same copy without the defect does not pass:\n' + usual.strip()[-900:]
        seen = set(usual.split('\n'))
        hits = [line.strip() for line in text.split('\n') if line not in seen and any(e in line for e in expect)]
        if hits and code == 1:
            return name, 'reported', hits[0]
        return name, 'MISSED', text.strip()[-900:]

    def classed(risk):
        name, both, change, expect, compare = risk
        if not hasattr(local, 'base'):
            local.base, local.head = (Path(tempfile.mkdtemp(prefix='fugator-selftest-')) for _ in range(2))
            roots.extend([local.base, local.head])
        base, head = local.base, local.head
        fresh(base, history=False, source=reference)     # two copies without the history: a risk case never touches the real one
        fresh(head, history=False, source=reference)
        try:
            if both:
                both(base)
                if change:
                    both(head)
            if change:
                change(head)
        except NotApplicable as reason:
            return name, 'SKIPPED', str(reason)
        if compare:
            here, there = specified(head), specified(base)
            kept = touched(here, there) | touched(there, here)
            few_examples(base, kept)
            few_examples(head, kept)
        cmd = [sys.executable, '-I', str(REPO / 'model' / 'spec.py'), 'risk', '--base', str(base), '--vault', str(head / 'docs')]
        if compare and unchanged_parts(base, head / 'docs') == []:
            compare = False                              # both copies read the same: the verdicts cannot differ (ADR-0101)
            same.append(name)
        out = subprocess.run(cmd + ([] if compare else ['--no-verdicts']), capture_output=True, text=True, encoding='utf-8', errors='replace')
        text = out.stdout + out.stderr
        got = (re.findall(r'^Class: (\S+)', text, re.M) or ['?'])[-1]
        if got == expect:
            return name, 'reported', f'Class: {got}'
        return name, 'MISSED', f'expected class {expect}, got {got}\n' + text.strip()[-900:]

    def answered(call):
        name, words, line, build = call
        work = REPO
        if build:
            if not hasattr(local, 'work'):
                local.work = Path(tempfile.mkdtemp(prefix='fugator-selftest-'))
                roots.append(local.work)
            work = local.work
            fresh(work, source=reference)
            try:
                build(work)
            except NotApplicable as reason:
                return name, 'MISSED', f'cannot plant what the call needs: {reason}'
            if words[0] in ('mutation.py', 'risk'):      # they run every example the copy and its base have
                here = specified(work)
                kept = touched(here, specified(reference))
                if build in (value_an_earlier_chapter_leaves, kept_value):    # there the examples must take much longer than loading
                    first = sorted({str(Path(rel).parent) for rel in here if Path(rel).parent.name != 'spec'})[:FOLDERS]
                    kept |= {rel for rel in here if str(Path(rel).parent) in first}
                for copy in (work, *work.glob('*-base-selftest')):
                    few_examples(copy, kept)
        written = ''.join(word + '\n' for word in words if word.startswith('{"'))    # what a client writes to mcp_server.py
        words = [word.replace('{work}', str(work)) for word in words if not word.startswith('{"')]
        if words[0].endswith('.py'):                     # another tool than spec.py
            cmd = [sys.executable, '-I', str(REPO / 'model' / words[0]), '--vault', str(work / 'docs'), *words[1:]]
        else:
            cmd = [sys.executable, '-I', str(REPO / 'model' / 'spec.py'), words[0], '--vault', str(work / 'docs'), *words[1:]]
        out = subprocess.run(cmd, input=written, capture_output=True, text=True, encoding='utf-8', errors='replace')
        text = out.stdout + out.stderr
        if isinstance(line, dict):                       # the answers of mcp_server.py, by the id of what they answer
            if answers_hold(line, out.stdout):
                return name, 'reported', f'{len(line)} answers'
            return name, 'MISSED', f'expected these answers and no other: {line}\n' + text.strip()[-3000:]
        if f'\n{line}\n' in f'\n{text}\n':                   # one line, or several one after the other
            return name, 'reported', line
        return name, 'MISSED', f'expected the line {line!r}\n' + text.strip()[-900:]

    control = [d for d in DEFECTS if d[1] is unchanged]   # it shows that the unchanged copy passes with all drivers
    cases = [('defect', d) for d in DEFECTS if only in d[0] and d[1] is not unchanged] + \
        [('risk', r) for r in RISKS if only in r[0]] + [('call', c) for c in CALLS if only in c[0]]
    mine = cases[part - 1::parts]
    chosen = [c for kind, c in mine if kind == 'defect']
    chosen = control + chosen if chosen or any(only in d[0] for d in control) else chosen
    risks = [c for kind, c in mine if kind == 'risk']
    calls = [c for kind, c in mine if kind == 'call']
    timed = [c for c in calls if c[1][0] == 'mutation.py']    # it gives each change some seconds, so it has the cores for itself
    fresh(reference)
    small_world(reference)
    try:
        with ThreadPoolExecutor(int(option('--jobs', '6'))) as pool:
            waiting = [pool.map(work, cases) for work, cases in ((trial, chosen), (classed, risks), (answered, [c for c in calls if c not in timed]))]
            results, classes, answers = (list(done) for done in waiting)
        answers += [answered(c) for c in timed]
    finally:
        for root in roots:
            clear(root)
    for name, verdict, detail in results:
        if verdict != 'reported' or verbose:
            print(f'{verdict:9} {name}')
            for line in detail.split('\n') if verdict == 'MISSED' else [detail[:200]]:
                print(f'            {line}')
    for name, verdict, detail in classes:
        if verdict != 'reported' or verbose:
            print(f"{'classed' if verdict == 'reported' else verdict:9} {name}")
            for line in detail.split('\n'):
                print(f'            {line[:200]}')
    for name, verdict, detail in answers:
        if verdict != 'reported' or verbose:
            print(f"{'answered' if verdict == 'reported' else verdict:9} {name}")
            for line in detail.split('\n'):
                print(f'            {line[:200]}')
    if parts > 1:
        print(f'Part {part} of {parts}: {len(mine)} of the {len(cases)} cases, numbers {part}, {part + parts}, {part + 2 * parts} and so on, '
              'and the unchanged copy in every part with defects')
    tally = {v: sum(1 for _, verdict, _ in results if verdict == v) for v in ('reported', 'MISSED', 'SKIPPED')}
    print(f"Self-test of check: {len(results)} defects, {tally['reported']} reported, {tally['MISSED']} missed, {tally['SKIPPED']} skipped")
    right = sum(1 for _, verdict, _ in classes if verdict == 'reported')
    wrong = sum(1 for _, verdict, _ in classes if verdict == 'MISSED')
    skipped = len(classes) - right - wrong
    print(f'Self-test of risk: {len(classes)} changes, {right} in the right class, {wrong} in the wrong one, {skipped} skipped')
    compared = sum(1 for kind, c in mine if kind == 'risk' and c[4])
    none, some, every = (sum(1 for asked in ran if asked == word) for word in (['--no-examples'], ['--examples-in'], []))
    print(f'Examples (ADR-0102, ADR-0185): {none} copies with a defect ran none of them, {some} those of the notes between them and the copy '
          f'without the defect, {every} all; the verdicts of {len(same)} of {compared} changes that compare them are not computed, '
          'for their two sides read the same')
    heard = sum(1 for _, verdict, _ in answers if verdict == 'reported')
    print(f'Self-test of the command line: {len(answers)} calls, {heard} answered as they must, {len(answers) - heard} not')
    ok = tally['MISSED'] == 0 and tally['SKIPPED'] == 0 and wrong == 0 and skipped == 0 and heard == len(answers)
    print('Result: ' + ('ok' if ok else 'NOT ok'))
    return 0 if ok else 1


if __name__ == '__main__':
    sys.stdout.reconfigure(encoding='utf-8', errors='replace')    # a Windows console may not be UTF-8
    sys.exit(main(sys.argv))
