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

Each file is the root module of a program with every module it reaches over use (ADR-0075): the
driver finds a module among the files of the corpus by the name in its (module …), writes the
program as one block with a line ;; --- before each further module, and checks and runs that block.
A finding in another file of the program counts for the file it reads, in the line of the first use
of that file through which it reaches the other one, unless the finding also comes when the other
file is read as a program itself.
"""
import re
from pathlib import Path

HOME = Path(__file__).resolve().parent.parent.parent / 'docs' / 'brainstorming'
EXPECTED = re.compile(r'^;; ERWARTET: \w+ ([EW]-[A-Z]+-\d+)', re.M)
TICKS = 4


SEPARATOR = '\n;; ---\n'                       # between two modules of a block (ADR-0075 sentence 1)


def corpus(api):
    """(name, text, expected code or None) for every file, in a fixed order."""
    for folder in api.CORPUS:
        for path in sorted((HOME / folder).rglob('*.fuga')):
            text = path.read_text(encoding='utf-8')
            code = EXPECTED.search(text)
            yield path.relative_to(HOME).as_posix(), text, code.group(1) if code else None


class Programs:
    """The files of the corpus as programs: each with the modules it reaches over use (ADR-0075 sentences 2 to 4)."""

    def __init__(self, api, files):
        self.api, self.texts, self.own = api, dict(files), {}
        self.modular = all(hasattr(api, n) for n in ('Block', 'is_form', 'named'))    # a model before modules reads each file alone
        self.trees = {name: api.read(text) for name, text in self.texts.items()}
        self.carriers = {}                               # the name in (module …) -> the files that carry it
        for name, trees in self.trees.items() if self.modular else ():
            form = next((t for t in trees if api.is_form(t, 'module') and len(t.items) > 1), None)
            if form is not None:
                self.carriers.setdefault(api.text_of(form.items[1]), []).append(name)

    def used(self, name):
        """(line of the use, file it names) for each use of the file, in the order of the text."""
        return [(use.line, other) for use in self.trees[name] if self.modular and self.api.is_form(use, 'use')
                for module in self.api.named(use) for other in self.carriers.get(module, [])]

    def reached(self, name):
        """file -> the line of the first use of this file through which it reaches that file (sentences 2 and 4)."""
        first = {}
        for line, other in self.used(name):
            todo = [other]
            while todo:
                f = todo.pop(0)
                if f != name and f not in first:
                    first[f] = line
                    todo += [o for _, o in self.used(f)]
        return first

    def block(self, name):
        """The program the file writes, as one block, and (first line, last line, file) for each further module."""
        lines, parts = self.texts[name].rstrip('\n').split('\n'), []
        for other in self.reached(name):
            more = self.texts[other].rstrip('\n').split('\n')
            parts.append((len(lines) + 2, len(lines) + 1 + len(more), other))
            lines += [SEPARATOR.strip('\n')] + more
        text = '\n'.join(lines) + '\n'
        return (self.api.Block(text) if self.modular else text), parts

    def check(self, name):
        """The findings and the open questions of the file as a program; a finding in another file of it stands at the
        line of the use through which the file reaches that one, unless it comes there also when that file is read
        as a program (sentence 3)."""
        text, parts = self.block(name)
        findings, undetermined = self.api.check_text(text)
        first, out = self.reached(name), []
        for f in findings:
            part = next(((a, other) for a, b, other in parts if a <= f.line <= b), None)
            if part is None:
                out.append(f)
            elif (f.code, f.line - part[0] + 1) not in self.alone(part[1]):
                out.append(type(f)(f.code, first[part[1]], f'{f.text} (in {part[1]} line {f.line - part[0] + 1})'))
        return out, undetermined

    def alone(self, name):
        """(code, line) of each finding in the file itself when it is read as a program."""
        if name not in self.own:
            text, parts = self.block(name)
            last = parts[0][0] - 2 if parts else len(text.split('\n'))
            self.own[name] = {(f.code, f.line) for f in self.api.check_text(text)[0] if f.line <= last}
        return self.own[name]

    def run(self, name, ticks):
        return self.api.run_program(self.api.read(self.block(name)[0]), ticks)


def verdict(api, text, programs=None, name=None):
    """('error', codes) or ('determined', (codes, values)) or ('open', question), as small.py gives them; a file of
    the corpus is read with the modules it reaches (ADR-0075)."""
    if programs is None:
        programs, name = Programs(api, [('', text)]), ''
    findings, undetermined = programs.check(name)
    codes = tuple(f.code for f in findings)
    if any(api.is_error(f) for f in findings):
        return 'error', codes
    if undetermined:
        return 'open', undetermined[0].split(':')[0]
    try:
        return 'determined', (codes, tuple(programs.run(name, TICKS)))
    except api.Unspecified as stop:
        return 'open', stop.question


def programs_of(api):
    files = [(name, text) for name, text, _ in corpus(api)]
    return files, Programs(api, files)


def verdicts(api):
    """Every file with its verdict; `risk` compares these between two states of the model."""
    try:
        files, programs = programs_of(api)
    except Exception as e:                               # noqa: BLE001
        for name, text, _ in corpus(api):
            yield name, ('crash', f'{type(e).__name__}: {e}')
        return
    for name, text in files:
        try:
            yield name, verdict(api, text, programs, name)
        except Exception as e:                           # noqa: BLE001
            yield name, ('crash', f'{type(e).__name__}: {e}')


def run(api):
    programs, cases, found = {'error': 0, 'determined': 0, 'open': 0}, {'code': 0, 'open': 0, 'other': 0}, []
    met, named = {'exactly': 0, 'other': 0}, []          # ADR-0037: files with entries; every one is named, outside the cap
    try:
        together = programs_of(api)[1]
    except Exception as e:                               # noqa: BLE001
        together, broken = None, f'{type(e).__name__}: {e}'
    for name, text, expected in corpus(api):
        entries = sorted(api.EXPECTS.get(name, ()),
                         key=lambda e: (api.by_number(e[3]), api.by_number(e[2]), e[0] or '', e[1] or 0))
        said = '; '.join(f'{d} expects {c} in line {n} from {r}' if c else f'{d} expects no error from {r}' for c, n, r, d in entries)
        try:
            if together is None:
                raise RuntimeError(broken)
            kind, detail = verdict(api, text, together, name)
            findings, undetermined = together.check(name)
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
