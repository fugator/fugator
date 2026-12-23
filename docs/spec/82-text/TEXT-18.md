---
type: rule
id: TEXT-18
title: "Ohne Stellen kein Punkt"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "`fixed` in [[TEXT-16]]"
---
# TEXT-18 Ohne Stellen kein Punkt

> Mit `{:.0}` steht kein Punkt im Text.

Satz N78 zu P18 ([[ADR-0112]]).

```fuga clean value="4"
(format "{:.0}" 3.7)
```

```fuga clean value="0"
(format "{:.0}" 0.5)
```

```fuga clean value="120"
(format "{:.0}" 120.0)
```
