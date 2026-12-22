---
type: rule
id: TEXT-20
title: "NaN und Unendlich an einer Stelle mit Stellen"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "das Modell bildet weder NaN noch Unendlich (Kasten `non-finite` in [[20-expressions]])"
---
# TEXT-20 NaN und Unendlich an einer Stelle mit Stellen

> NaN und Unendlich stehen an einer Stelle `{:.n}` mit ihrem Text nach N15.

Satz N80 zu P18 ([[ADR-0112]]); das Dokument schrieb statt des Verweises „nach N15“. Das Modell rechnet beide nicht (Kasten `non-finite` in [[20-expressions]]):

```fuga clean open=non-finite
(format "{:.1}" (/ 1.0 0.0))
```

```fuga clean value="0.5"
(format "{:.1}" (/ 1.0 2.0))
```
