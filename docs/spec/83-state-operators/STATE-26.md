---
type: rule
id: STATE-26
title: "Ohne Zeit"
status: decided
decisions:
  - "[[ADR-0113]]"
implementation: "`step_smooth` in [[STATE-24]]"
---
# STATE-26 Ohne Zeit

> Ist t höchstens 0, ist `(smooth x t)` x.

Satz N26 zu W5 ([[ADR-0113]]), wie `xfade` ohne Zeit springt ([[FADE-34]]).

```fuga clean value=1.0,1.0,5.0,5.0
(let [t (+ (prev t 0) 1)]
  (smooth (if (< t 3) 1.0 5.0) 0.0))
```

```fuga clean value=1.0,1.0,5.0,5.0
(let [t (+ (prev t 0) 1)]
  (smooth (if (< t 3) 1.0 5.0) -1.0))
```

Kommt später eine Zeit dazu, läuft es von dem Wert weiter, der zuletzt herauskam:

```fuga clean value=1.0,2.0,2.0,2.0
(let [t (+ (prev t 0) 1)]
  (smooth (if (< t 2) 1.0 2.0) (if (< t 3) 0.0 0.1)))
```
