---
type: rule
id: MATH-28
title: "`smoothstep` mit gleichen Kanten"
status: decided
decisions:
  - "[[ADR-0107]]"
implementation: "`eval_smoothstep` in [[MATH-27]] fragt zuerst, ob `a` und `b` gleich sind, wie `=` es sagt ([[NUM-17]])."
---
# MATH-28 `smoothstep` mit gleichen Kanten

> Sind `a` und `b` gleich, ist `(smoothstep a b x)` gleich `(step a x)`.

Satz N23 zu P9 ([[ADR-0107]]): Sonst teilte [[MATH-27]] durch 0, und `smoothstep` darf nicht scheitern ([[MATH-03]]).

```fuga clean value=1.0
(smoothstep 0.5 0.5 0.5)
```

```fuga clean value=0.0
(smoothstep 0.5 0.5 0.4)
```

```fuga clean value=1.0
(smoothstep -0.0 0.0 0.0)
```
