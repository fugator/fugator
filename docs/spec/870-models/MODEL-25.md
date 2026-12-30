---
type: rule
id: MODEL-25
title: "Ein Gelenk, das ruht"
status: decided
decisions:
  - "[[ADR-0200]]"
implementation: "`posture` in [[MODEL-24]]"
---
# MODEL-25 Ein Gelenk, das ruht

> Ein Gelenk, das die Bewegung nicht bewegt, hat in jeder Haltung seine Lage `rest`.

Satz N25 ([[ADR-0200]]).

```pycon
>>> posture(['r0', 'r1'], {})
['r0', 'r1']
```
