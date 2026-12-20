---
type: rule
id: INCR-17
title: "Was über eine Sammlung läuft"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 15"
---
# INCR-17 Was über eine Sammlung läuft

> Auf der CPU ist nichts klein, was über eine Sammlung läuft.

Der vierte Satz von kern 7 Nr. 15, wörtlich ([[ADR-0085]]). Über eine Sammlung laufen `for-each` und jeder Operator über Sammlungen aus [[64-collections]], auch wo er eine baut, und eine Liste als Literal (P8). Ein `for-each` ist nicht klein, auch wenn sein Körper klein ist ([[INCR-06]]):

```fuga clean value=2,2,2,2
(let [xs (range 3)]
  (count (filter xs (fn [x] (< 0 x)))))
```

```pycon
>>> report('(let [xs (range 3)] (count (filter xs (fn [x] (< 0 x)))))')
L S S S  (range 3)
L S S S  (count (filter xs (fn [x] (< 0 x))))
L S S S  (filter xs (fn [x] (< 0 x)))
```

## Modell

```python
LOOPS = ('for-each',) + tuple(OPERATIONS)     # what runs over a collection or builds one (chapter 64)
```
