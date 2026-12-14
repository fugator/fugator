---
type: rule
id: EACH-21
title: "Schlüssel sind Int, String, Id und Enums"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "folgt aus `a_key` in [[EACH-20]]"
---
# EACH-21 Schlüssel sind `Int`, `String`, `Id` und Enums

> Schlüssel sind `Int`, `String`, `Id` und Enums (P5).

Der erste Satz von Z3 ([[ADR-0052]]): kern 4.5 Nr. 3 ([[EACH-20]]) als abgeschlossene Liste gelesen, mit den Namen der Typen. Ein Schlüssel kann gerechnet sein, solange er ein `Int` ist:

```fuga clean value=[1|1],[2|2],[3|3]
(for-each [x [10 20] :key (+ x 1)]
  (let [n (+ (prev n 0) 1)] n))
```

Ein Enum ist ein Schlüssel, wenn seine Payloads Schlüssel sind ([[EACH-24]]):

```fuga clean value=[1|2],[2|4],[3|6],[4|8]
(defenum Farbe (Rot) (Blau))
(for-each [x [1 2] :key (if (< x 2) (Rot) (Blau))]
  (let [n (+ (prev n 0) x)] n))
```
