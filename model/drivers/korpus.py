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

A decided decision may expect errors in a file of the corpus under its property expects
(ADR-0037). Such a file gets exactly the errors its entries name, as pairs of code and line, and
"not determined" does not suffice. A hint its line `;; ERWARTET:` names is still judged by
ADR-0010 sentence 3: the hint comes, or the checker leaves something open, or the run stops at an
open question. The driver names every entry on every run, also beyond the twelve lines it shows of
everything else, and also when the model crashes on the file. spec.py checks the entries and hands
over those that hold.
"""
import re
from pathlib import Path

HOME = Path(__file__).resolve().parent.parent.parent / 'docs' / 'brainstorming'
EXPECTED = re.compile(r'^;; ERWARTET: \w+ ([EW]-[A-Z]+-\d+)', re.M)
TICKS = 4


def corpus(api):
    """(name, text, expected code or None) for every file, in a fixed order."""
    for folder in api.CORPUS:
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
    for name, text, _ in corpus(api):
        try:
            yield name, verdict(api, text)
        except Exception as e:                           # noqa: BLE001
            yield name, ('crash', f'{type(e).__name__}: {e}')


def run(api):
    programs, cases, found = {'error': 0, 'determined': 0, 'open': 0}, {'code': 0, 'open': 0, 'other': 0}, []
    met, named = {'exactly': 0, 'other': 0}, []          # ADR-0037: files with entries; every one is named, outside the cap
    for name, text, expected in corpus(api):
        entries = sorted(api.EXPECTS.get(name, ()), key=lambda e: (e[3], e[2], e[0] or '', e[1] or 0))
        said = '; '.join(f'{d} expects {c} in line {n} from {r}' if c else f'{d} expects no error from {r}' for c, n, r, d in entries)
        try:
            kind, detail = verdict(api, text)
            findings, undetermined = api.check_text(text)
        except Exception as e:                           # noqa: BLE001
            crash = f'the model crashes on a file of the corpus: {type(e).__name__}: {e}'
            if entries:
                met['other'] += 1
                named.append(('FOUND', f'{name}: {said}; {crash}'))
            else:
                found.append(f'{name}: {crash}')
            continue
        if entries:                                      # ADR-0037 sentences 4 and 5
            want = {(code, line) for code, line, _, _ in entries if code}
            errors = {(f.code, f.line) for f in findings if api.is_error(f)}
            # a hint the line ;; ERWARTET: names stays under ADR-0010 sentence 3: its code, or "not determined" from checker or run
            hint = (expected is None or expected.startswith('E-') or expected in (f.code for f in findings)
                    or bool(undetermined) or kind == 'open')
            got = ', '.join(f'{c} in line {n}' for c, n in sorted(errors)) or 'no error'
            exactly = errors == want and hint
            met['exactly' if exactly else 'other'] += 1
            named.append(('ok' if exactly else 'FOUND',
                          f'{name}: {said}; it gets {got}' + ('' if hint else f', and neither {expected} nor "not determined"')))
        elif expected is None:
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
    if api.EXPECTS:
        yield 'ok', (f"{sum(met.values())} files of the corpus with what a decision expects: {met['exactly']} with exactly that, "
                     f"{met['other']} with something else")
    yield from named
    for text in found[:12]:
        yield 'FOUND', text
    if len(found) > 12:
        yield 'FOUND', f'and {len(found) - 12} more'
