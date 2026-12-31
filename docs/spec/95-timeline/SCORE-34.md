---
type: rule
id: SCORE-34
title: "Nummern kommen nicht wieder"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`free` in `Score` in [[95-timeline]]"
---
# SCORE-34 Nummern kommen nicht wieder

> Eine Nummer, die eine Partitur einmal vergeben hat, vergibt sie nicht wieder.

Aus dem Dokument des Pakets ([[ADR-0195]]). Sonst träfe ein Griff, der etwas später ankommt, einen fremden Clip:

```fuga clean value=[[0|1]|[2|3]]
(let [s (edit (score [(clip 1 (seconds 0))]) [(Insert (clip 2 (seconds 1))) (Remove 1) (Insert (clip 3 (seconds 1)))])]
  (for-each [c (clips s)] [c.nr c.what]))
```

Das gilt auch zwischen `edit` und `record`:

```fuga clean value=[0|3]
(let [a (record (score Int) (seconds 0) 5)
      b (edit a [(Insert (clip 6 (seconds 1))) (Insert (clip 7 (seconds 1))) (Remove 1) (Remove 2)])]
  (for-each [c (clips (record b (seconds 2) 8))] c.nr))
```

`(score (clips s))` ist eine neue Partitur und zählt von vorn ([[SCORE-06]]):

```fuga clean value=[0|1]
(let [s (edit (score [(clip 1 (seconds 0)) (clip 2 (seconds 1)) (clip 3 (seconds 2))]) [(Remove 0)])]
  (for-each [c (clips (score (clips s)))] c.nr))
```
