---
type: rule
id: EACH-21
title: "Schlüssel sind Int, String, Id und Enums"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "folgt aus `key_of` in [[EACH-26]] und, für den Typ, `is_key` in [[54-types]]"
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

Eine Ganzzahl, ein String und ein Enum ohne Payload sind Schlüssel (die vier Beispiele kamen mit [[ADR-0080]] von [[EACH-20]]):

```fuga clean value=[5|6],[10|12],[15|18]
(for-each [x [5 6] :key x]
  (let [n (+ (prev n 0) x)] n))
```

Mit einem String ebenso; hier haben beide Elemente den Schlüssel `"a"`, und jedes hat einen eigenen Zustand nach seinem Rang ([[EACH-28]]):

```fuga clean value=[5|6],[10|12],[15|18],[20|24]
(for-each [x [5 6] :key "a"]
  (let [n (+ (prev n 0) x)] n))
```

Ein Enum kommt aus `defenum` ([[ENUM-01]]); hier hat jedes Element seinen eigenen Fall als Schlüssel:

```fuga clean value=[5|6],[10|12],[15|18],[20|24]
(defenum Seite (Links) (Rechts))
(for-each [x [5 6] :key (if (< x 6) (Links) (Rechts))]
  (let [n (+ (prev n 0) x)] n))
```

Eine `Id` kommt etwa aus `new-id` ([[ID-03]]). Weil `new-id` den Tick liest, hat der `for-each` die Rate „in jedem Tick“, und `check` gibt hier den Hinweis `W-KOSTEN-02` ([[INCR-28]]):

```fuga finding=W-KOSTEN-02@1
(for-each [x [5 6] :key (new-id x)]
  (let [n (+ (prev n 0) x)] n))
```

Das `Id` hängt am Tick; ohne den Prüfer gerechnet, ist jedes Element in jedem Tick ein neues, und sein Zähler beginnt neu:

```pycon
>>> [show_value(v) for v, effects in run_ticks(read('(for-each [x [5 6] :key (new-id x)]\n  (let [n (+ (prev n 0) x)] n))'), 2)]
['[5|6]', '[5|6]']
```
