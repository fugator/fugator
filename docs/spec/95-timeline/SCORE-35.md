---
type: rule
id: SCORE-35
title: "`edit` lässt den Stand"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`edited` in [[SCORE-29]]"
---
# SCORE-35 `edit` lässt den Stand

> `edit` ändert den Stand einer Partitur nicht.

Aus der Durchsicht des Dokuments ([[ADR-0195]]). Wer in der Mitschrift aufräumt, schreibt damit nicht neu ein, was vor dem Stand lag:

```fuga clean value=[0|1]
(let [a (record (record (score Int) (seconds 0) 1) (seconds 5) 1)
      b (edit a [(Remove 0)])]
  [(count (clips (record b (seconds 3) 2))) (count (clips (record b (seconds 5) 2)))])
```
