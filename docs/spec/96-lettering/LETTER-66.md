---
type: rule
id: LETTER-66
title: "Ein Text ohne endliche Größe"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "`set_text` in [[LETTER-08]]"
---
# LETTER-66 Ein Text ohne endliche Größe

> Ist `:size` Unendlich oder `:line` Unendlich oder NaN, zeichnet der Text nichts, und seine Ausdehnung ist (0, 0).

Antwort 1 auf [[NR-227]] ([[ADR-0176]]). Dasselbe gilt für eine Größe, die nicht größer als 0 ist, und damit für NaN ([[LETTER-28]], [[LETTER-29]]). Ein Titel, dessen Größe für ein Bild aus dem Ruder läuft, fehlt in diesem Bild:

```fuga clean value=Satz[inf]
(layout "ab" :size (/ 1.0 0.0))
```

```pycon
>>> [first_value(f'(extent (layout "a\\nb" :size {size} :line {line}))') for size, line in (('(/ 1.0 0.0)', '1.0'), ('1.0', '(/ 1.0 0.0)'), ('1.0', '(/ 0.0 0.0)'))]
['(0.0 0.0)', '(0.0 0.0)', '(0.0 0.0)']
```

Ist nur der Zeilenabstand kaputt, fehlt auch ein Text mit einer einzigen Zeile, denn der Satz fragt nicht nach den Zeilen:

```fuga clean value=Satz[1.0]
(layout "a" :size 1.0 :line (/ 1.0 0.0))
```

Minus Unendlich hinter `:line` zählt als 0.0 ([[LETTER-64]]):

```fuga clean value=Satz[1.0|a@-0.5/-0.5]
(layout "a" :size 1.0 :line (/ -1.0 0.0))
```
