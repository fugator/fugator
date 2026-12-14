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

Das Urteil über ein Programm hat zwei Teile: die Befunde und die Fragen, an denen der Prüfer nicht weiterkam.

```python
def check(trees, size=None):
    facts = gather(trees)
    facts.size = size
    findings, undetermined = [], list(facts.undetermined)
    for fn in RULES.values():
        try:
            findings.extend(fn(facts))
        except Unspecified as stop:
            undetermined.append(str(stop))
    return sorted(findings, key=lambda f: (f.line, f.code)), undetermined


def check_text(text, size=None):
    try:
        trees = read(text)
    except ReadError as stop:
        return [Finding('E-READ-01', stop.line, str(stop))], []
    except Unspecified as stop:                           # reading itself stops at an open question or a box
        return [], [str(stop)]
    return check(trees, size)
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
>>> check_text('(f \ue000)')
([], ['unicode: Zeichen U+E000 am Anfang eines Blattes in Zeile 1'])
```

## Laufen lassen

Gerechnet wird nur, was der Prüfer ohne Fehler durchlässt und wozu er ein Urteil hat. Von jedem Tick sieht das Werkzeug den Wert von `main` und die Folge seiner Wirkungen (P1 in [[ADR-0041]]); ein Beispiel nennt sie mit `value=` und `effects=` ([[ADR-0057]]).

```python
class Rejected(Exception):
    """The checker reports an error; the program has no meaning."""


def run_text(text, ticks, size=None):
    findings, undetermined = check_text(text, size)
    errors = [f for f in findings if is_error(f)]
    if errors:
        raise Rejected(', '.join(f.code for f in errors))
    if undetermined:
        question, _, what = undetermined[0].partition(': ')
        raise Unspecified(question, what)
    return run_ticks(read(text), ticks, size)
```

```pycon
>>> run_text('(let [n (+ (prev n 0) 1)] n)', 4)
[(1, []), (2, []), (3, []), (4, [])]
>>> run_text('(let [a (+ a 1)] a)', 1)
Traceback (most recent call last):
    ...
Rejected: E-KAUSAL-01
>>> run_text('(smooth 3)', 1)
Traceback (most recent call last):
    ...
Unspecified: library: Operator smooth in Zeile 1
```
