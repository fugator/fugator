---
type: rule
id: TEXT-11
title: "NaN und Unendlich als Text"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "das Modell bildet weder NaN noch Unendlich (Kasten `non-finite` in [[20-expressions]])"
---
# TEXT-11 NaN und Unendlich als Text

> Der Text von NaN ist `NaN`, der von Unendlich `inf` und der von minus Unendlich `-inf`.

Satz N15 zu P4 ([[ADR-0112]]). Das Modell rechnet beide nicht und hält am Kasten `non-finite` in [[20-expressions]] an, bevor `str` sie sieht:

```fuga clean open=non-finite
(str (/ 1.0 0.0))
```

```fuga clean open=non-finite
(str (/ 0.0 0.0))
```

Eine große Zahl ist nicht Unendlich:

```fuga clean value="340000000000000000000000000000000000000.0"
(str 340000000000000000000000000000000000000.0)
```
