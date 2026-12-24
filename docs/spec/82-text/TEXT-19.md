---
type: rule
id: TEXT-19
title: "Eine gerundete Null hat kein Minus"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "`fixed` in [[TEXT-16]]"
---
# TEXT-19 Eine gerundete Null hat kein Minus

> Ist die gerundete Zahl null, steht kein Minus davor.

Satz N79 zu P18 ([[ADR-0112]]). Rust schreibt für -0.04 `-0.0`; eine Anzeige, die um null zittert, wechselte dann ständig ihr Vorzeichen.

```fuga clean value="0.0"
(format "{:.1}" -0.04)
```

```fuga clean value="0.0"
(format "{:.1}" -0.0)
```

```fuga clean value="-0.1"
(format "{:.1}" -0.06)
```
