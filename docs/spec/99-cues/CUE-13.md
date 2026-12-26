---
type: rule
id: CUE-13
title: "Wie lang eine Blende ist"
status: decided
decisions:
  - "[[ADR-0170]]"
diagnostic: E-TYP-09
implementation: "`type_fades` im Block Modell unten; die Typen vergleicht `expect` in [[54-types]]"
---
# CUE-13 Wie lang eine Blende ist

> `:fade` und `:update-fade` sind Sekunden vom Typ `Float`.

Satz N13 zu P5 ([[ADR-0170]]). Wie hinter `:slew` und `:time`; `8` steht dort für `8.0` ([[NUM-10]]):

```fuga clean
(Control w :default 0.0 :range [0 1])
(Cues M :update-fade 2 (Cue 1 :set {w 0.5} :fade 8))
```

```fuga finding=E-TYP-09@2,E-TYP-09@3
(Control w :default 0.0 :range [0 1])
(Cues M :update-fade "kurz"
  (Cue 1 :set {w 0.5} :fade "lang"))
```

## Modell

```python
def type_fades(t):
    for x in fades_in(t.facts.top):
        t.expect(FLOAT, type_of(x, t), x, 'die Dauer einer Blende')


DEFINE.append(type_fades)
```
