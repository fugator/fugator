---
type: rule
id: TEXT-20
title: "NaN und Unendlich an einer Stelle mit Stellen"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "`fixed` in [[TEXT-16]]"
---
# TEXT-20 NaN und Unendlich an einer Stelle mit Stellen

> NaN und Unendlich stehen an einer Stelle `{:.n}` mit ihrem Text nach N15.

Satz N80 zu P18 ([[ADR-0112]]); mit N15 ist der Satz von [[TEXT-11]] gemeint.

```fuga clean value="inf"
(format "{:.1}" (/ 1.0 0.0))
```

```fuga clean value=["-inf"|"NaN"]
[(format "{:.0}" (/ -1.0 0.0)) (format "{:.2}" (/ 0.0 0.0))]
```

```fuga clean value="0.5"
(format "{:.1}" (/ 1.0 2.0))
```
