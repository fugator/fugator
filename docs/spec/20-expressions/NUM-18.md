---
type: rule
id: NUM-18
title: "Kleiner mit zwei Float"
status: decided
decisions:
  - "[[ADR-0022]]"
implementation: "`ALWAYS` und die Tabelle der Rechenzeichen in [[20-expressions]] vergleichen zwei Float mit dem Vergleich von Python, der IEEE 754 folgt"
---
# NUM-18 Kleiner mit zwei `Float`

> `<` mit zwei `Float` ist wahr, wenn der erste nach IEEE 754 kleiner ist als der zweite, und sonst falsch.

```fuga clean value=true
(< 0.25 0.5)
```

```fuga clean value=false
(< 0.5 0.25)
```

```fuga clean value=false
(< 0.5 0.5)
```

```fuga clean value=true
(< -0.5 0.0)
```

−0.0 ist nach IEEE 754 nicht kleiner als 0.0, und ein NaN ist weder kleiner noch größer als irgendein Wert:

```fuga clean value=false
(< -0.0 0.0)
```

```fuga clean value=[false|false]
(let [x (/ 0.0 0.0)] [(< x 1.0) (< 1.0 x)])
```

```fuga clean value=[true|true]
[(< 1.0 (/ 1.0 0.0)) (< (/ -1.0 0.0) 1.0)]
```
