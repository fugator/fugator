"""korpus.py: every file of the corpus, checked and run.

Not a rule and not part of the specification: a driver. The corpus is the material the language
was designed on. It lies under docs/brainstorming/: whole programs, the files of one project and
error cases in korpus/, and the cases of the feasibility probe in probe/v2/neu/. A file with a line
`;; ERWARTET: <kind> <CODE>` is an error case and expects that code; every other file is a program.

The model contains a small part of the language, so it determines almost nothing here. What it
must never do is guess. The driver looks for
  * a program that gets an error,
  * an error case that gets neither its code nor "not determined",
  * a file on which the checker or the model fails.
"""
import re
from pathlib import Path

HOME = Path(__file__).resolve().parent.parent.parent / 'docs' / 'brainstorming'
FOLDERS = ('korpus', 'probe/v2/neu')
EXPECTED = re.compile(r'^;; ERWARTET: \w+ ([EW]-[A-Z]+-\d+)', re.M)
TICKS = 4


def corpus():
    """(name, text, expected code or None) for every file, in a fixed order."""
    for folder in FOLDERS:
        for path in sorted((HOME / folder).rglob('*.fuga')):
            text = path.read_text(encoding='utf-8')
            code = EXPECTED.search(text)
            yield path.relative_to(HOME).as_posix(), text, code.group(1) if code else None


def verdict(api, text):
    """('error', codes) or ('determined', (codes, values)) or ('open', question), as small.py gives them."""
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
    """Every file with its verdict; `risk` compares these between two states of the model."""
    for name, text, _ in corpus():
        try:
            yield name, verdict(api, text)
        except Exception as e:                           # noqa: BLE001
            yield name, ('crash', f'{type(e).__name__}: {e}')


def run(api):
    programs, cases, found = {'error': 0, 'determined': 0, 'open': 0}, {'code': 0, 'open': 0, 'other': 0}, []
    for name, text, expected in corpus():
        try:
            kind, detail = verdict(api, text)
            findings = api.check_text(text)[0]
        except Exception as e:                           # noqa: BLE001
            found.append(f'{name}: the model crashes on a file of the corpus: {type(e).__name__}: {e}')
            continue
        if expected is None:
            programs[kind] += 1
            for f in findings:
                if api.is_error(f):
                    found.append(f'{name}: a program of the corpus gets an error: {f.code} in line {f.line}, {f.text}')
        elif expected in (f.code for f in findings):
            cases['code'] += 1
        elif kind == 'open':
            cases['open'] += 1
        else:
            cases['other'] += 1
            got = ', '.join(f'{f.code} in line {f.line}' for f in findings) or f'no finding, values {detail[1]}'
            found.append(f'{name}: an error case of the corpus expects {expected} or "not determined", and gets {got}')
    yield 'ok', (f"{sum(programs.values())} programs of the corpus: {programs['error']} with an error, "
                 f"{programs['determined']} determined, {programs['open']} not determined")
    yield 'ok', (f"{sum(cases.values())} error cases of the corpus: {cases['code']} with their code, {cases['open']} not determined, "
                 f"{cases['other']} with something else")
    for text in found[:12]:
        yield 'FOUND', text
    if len(found) > 12:
        yield 'FOUND', f'and {len(found) - 12} more'
