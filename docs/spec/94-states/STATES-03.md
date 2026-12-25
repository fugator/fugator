---
type: rule
id: STATES-03
title: "Der Zustand, der gilt"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`eval_states` in [[94-states]]"
---
# STATES-03 Der Zustand, der gilt

> Der Wert eines `states` ist der Zustand, der gerade gilt.

Der erste Teil von S3 des Pakets ([[ADR-0145]], Karte 1).

```fuga clean value=1,1,1,2,2,2,1
(defenum Z (A) (B))
(match (states (A) ((A) (to (B) :after 0.05)) ((B) (to (A) :after 0.05)))
  ((A) 1)
  ((B) 2))
```

Ein Zustand darf einen Payload haben; hier zählt er die Runden:

```fuga clean value=0,1,2,3
(defenum Z (Runde Int))
(match (states (Runde 0) ((Runde k) (to (Runde (+ k 1)) :when true))) ((Runde k) k))
```
