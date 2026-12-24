---
type: rule
id: DEVICE-98
title: "Ein Sample, das nicht endlich ist"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`played` in [[DEVICE-77]]"
---
# DEVICE-98 Ein Sample, das nicht endlich ist

> Am Klangausgang wird es Stille, mit kurzem Aus- und Einblenden.

Satz N98 zu 6.5 Punkt 6 ([[ADR-0124]]). Wie der Host dabei aus- und einblendet, rechnet das Modell nicht.

```pycon
>>> played(math.nan, 2), played((math.inf, 0.5), 2), played((math.inf, 0.5), 1)
([0.0, 0.0], [0.0, 0.5], [0.0])
```
