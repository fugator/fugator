---
type: rule
id: NUM-19
title: "Der Code für ein Int-Literal außerhalb des Bereichs"
status: decided
diagnostic: E-TYP-09
decisions:
  - "[[ADR-0100]]"
implementation: "`settle` in [[54-types]]; den Befund gibt [[TYPE-04]]"
---
# NUM-19 Der Code für ein `Int`-Literal außerhalb des Bereichs

> Den Fehler aus [[NUM-12]] meldet der Prüfer mit `E-TYP-09` am Literal.

Der Satz S3 aus [[ADR-0100]]; er beantwortet [[NR-92]] ohne Karte. Der Fehler entsteht erst mit dem Typ: Dasselbe Literal ist an einer anderen Stelle ein gültiger `Float` ([[NUM-08]]). Dann gilt der Code, den jeder Wert bekommt, der nicht zu seinem Typ passt ([[TYPE-04]]), auch in einem Zweig, der nie läuft ([[IF-03]]), und auch, wo das Ergebnis der Rechnung passte:

```fuga finding=E-TYP-09@1
2147483648
```

```fuga finding=E-TYP-09@1
-2147483649
```

```fuga finding=E-TYP-09@1
(if false 2147483648 0)
```

```fuga finding=E-TYP-09@1
(- 0 2147483648)
```

Der Befund steht am Literal, hier in Zeile 2:

```fuga finding=E-TYP-09@2
(let [a 1
      b 2147483648]
  (+ a b))
```

Das kleinste `Int` ist kein Fehler, und wo ein `Float` erwartet wird, ist das Literal keiner:

```fuga clean value=-2147483648
-2147483648
```

```fuga clean value=2147483648.0
(+ 2147483648 0.0)
```
