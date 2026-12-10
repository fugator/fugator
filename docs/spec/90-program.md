---
type: chapter
title: "Ein Programm prüfen und laufen lassen"
status: draft
date: 2026-12-04
needs:
  - "[[00-foundations]]"
  - "[[10-reading]]"
  - "[[20-expressions]]"
  - "[[30-names]]"
  - "[[35-if]]"
  - "[[40-state]]"
  - "[[80-guarantees]]"
---
# Ein Programm prüfen und laufen lassen

Die zwei Eingänge, die das Werkzeug und die Treiber benutzen. Dieses Kapitel enthält keine Regel der Sprache.

## Prüfen

Das Urteil über ein Programm hat zwei Teile: die Befunde und die Fragen, an denen der Prüfer nicht weiterkam. Kommt er schon beim Lesen der Namen nicht weiter ([[NR-31]]), urteilt keine Regel, und das Urteil ist nur diese Frage.

```python
def check(trees):
    try:
        facts = gather(trees)
    except Unspecified as stop:          # the walk cannot say what a name means, so no rule can judge
        return [], [str(stop)]
    findings, undetermined = [], list(facts.undetermined)
    for fn in RULES.values():
        try:
            findings.extend(fn(facts))
        except Unspecified as stop:
            undetermined.append(str(stop))
    return sorted(findings, key=lambda f: (f.line, f.code)), undetermined


def check_text(text):
    try:
        trees = read(text)
    except ReadError as stop:
        return [Finding('E-READ-01', stop.line, str(stop))], []
    return check(trees)
```

```pycon
>>> check_text('(let [a 1 a 2] a)')
([Finding(code='E-NAME-02', line=1, text="Name 'a' wird im selben let zweimal gebunden")], [])
>>> check_text('(let [a 1] a)')
([], [])
>>> check_text('(+ 1 [2 3)')
([Finding(code='E-READ-01', line=1, text='[ aus Zeile 1 endet mit )')], [])
>>> check_text('(+ 1\n {:a 2')
([Finding(code='E-READ-01', line=2, text='{ wird nicht geschlossen')], [])
```

## Laufen lassen

Gerechnet wird nur, was der Prüfer ohne Fehler durchlässt und wozu er ein Urteil hat.

```python
class Rejected(Exception):
    """The checker reports an error; the program has no meaning."""


def run_text(text, ticks):
    findings, undetermined = check_text(text)
    errors = [f for f in findings if is_error(f)]
    if errors:
        raise Rejected(', '.join(f.code for f in errors))
    if undetermined:
        question, _, what = undetermined[0].partition(': ')
        raise Unspecified(question, what)
    return run_program(read(text), ticks)
```

```pycon
>>> run_text('(let [n (+ (prev n 0) 1)] n)', 4)
[1, 2, 3, 4]
>>> run_text('(let [a (+ a 1)] a)', 1)
Traceback (most recent call last):
    ...
Rejected: E-KAUSAL-01
>>> run_text('(* 65536 65536)', 1)
Traceback (most recent call last):
    ...
Unspecified: NR-15: * verlässt 32 Bit
```
