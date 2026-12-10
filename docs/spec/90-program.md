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

Das Urteil über ein Programm hat zwei Teile: die Befunde und die Fragen, an denen der Prüfer nicht weiterkam. Lässt eine offene Frage ein Programm auf zwei Arten lesen ([[NR-31]]), liest der Prüfer es auf beide. Er behält nur die Befunde, die beide Lesarten gleich haben, mit Code, Zeile und Satz. Die Fragen sind die der ersten Lesart, und zu ihnen gehört dann die offene.

```python
def check(trees):
    facts = gather(trees)
    others = [around for around in (reading(facts) for reading in READINGS) if around is not None]
    findings, undetermined = judge(facts)
    for around in others:
        more = judge(gather(trees, around))[0]
        findings = [f for f in findings if f in more]
    return sorted(findings, key=lambda f: (f.line, f.code)), undetermined


def judge(facts):
    findings, undetermined = [], list(facts.undetermined)
    for fn in RULES.values():
        try:
            findings.extend(fn(facts))
        except Unspecified as stop:
            undetermined.append(str(stop))
    return findings, undetermined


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

Was in beiden Lesarten falsch ist, meldet der Prüfer, auch wo die Frage offen bleibt. Hier bindet das äußere `let` den Namen `a` zweimal ([[LET-02]]); ob das `prev` mehrdeutig ist, fragt [[NR-31]]:

```pycon
>>> check_text('(let [a 1 a 2]\n  (let [b (+ (prev count 0) 1)\n        count 3]\n    b))')
([Finding(code='E-NAME-02', line=1, text=...)], ['NR-31: count in Zeile 2 gilt ohne Bindung, und die Bindung desselben Namens ist dort noch nicht sichtbar'])
```

Einen Befund, den nur eine Lesart hat, meldet er nicht, auch wenn die andere in derselben Zeile einen mit demselben Code hat. Hier steht `x` in beiden Lesarten vor seiner Bindung, `not` nur in der ersten:

```pycon
>>> check_text('(let [a (not x) not false x true] a)')
([Finding(code='E-NAME-01', line=1, text="Name 'x' wird vor seiner Definition benutzt; das geht nur in prev")], ['NR-31: not in Zeile 1 gilt ohne Bindung, und die Bindung desselben Namens ist dort noch nicht sichtbar'])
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
>>> run_text('(smooth 3)', 1)
Traceback (most recent call last):
    ...
Unspecified: library: Operator smooth in Zeile 1
```
