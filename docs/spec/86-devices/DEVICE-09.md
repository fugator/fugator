---
type: rule
id: DEVICE-09
title: "Welche Typen ein Eintrag von Serial hat"
status: decided
decisions:
  - "[[ADR-0124]]"
  - "[[ADR-0133]]"
diagnostic: E-GERAET-02
---
# DEVICE-09 Welche Typen ein Eintrag von Serial hat

> Der Typ eines Eintrags von `Serial` ist `Float`, `Int`, `Bool`, `String`, `WallTime`, `Date`, `TimeOfDay` oder `(Events t)` mit einem davon; ein anderer ist `E-GERAET-02`.

Satz N9 zu P1 ([[ADR-0124]]), mit den drei Typen für Uhrzeit und Datum aus F4 ([[ADR-0133]]). Je Eintrag kommt ein Wert; einen Record baut das Programm daraus.

```fuga clean value=0
(Serial a :device "COM3" :out [(x Float :init 0.0) (n Int :init 0) (an Bool :init false) (text String :init "") (wort (Events String))])
(port a n)
```
```fuga clean value=18:00:00
(Serial a :device "COM3" :out [(tag Date :init 2026-01-01) (um TimeOfDay :init 18:00) (seit (Events WallTime))])
(port a um)
```
```fuga finding=E-GERAET-02@1
(Serial a :device "COM3" :out [(ort Vec2 :init (vec2 0.0 0.0))])
(ok? a)
```
```fuga finding=E-GERAET-02@1
(Serial a :device "COM3" :out [(taste (Events Unit))])
(ok? a)
```

## Modell

```python
ENTRY_TYPES['Serial'] = lambda e, found: text_of(carried(e)) in ONE_ARGUMENT


@rule('DEVICE-09')
def type_of_a_word(facts):
    for d, e in wrong_types(facts, 'Serial'):
        yield Finding('E-GERAET-02', e.node.line, f'aus einem Wort einer Zeile wird kein {text_of(e.type)}')
```
