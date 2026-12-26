---
type: rule
id: DEFOP-43
title: "Ein Vektor aus zwei Namen hinter einem Binder in einer Kette"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "`piped` in [[DEFOP-31]]"
---
# DEFOP-43 Ein Vektor aus zwei Namen hinter einem Binder in einer Kette

> Steht in einem `for-each` hinter dem Namen eines Binders ein Vektor aus zwei Namen, ist er dessen Sammlung, in einer Kette wie außerhalb.

Zu #892 ([[ADR-0176]]). In einer Kette wird ihr Wert die Sammlung des ersten Binders, der keine hat ([[DEFOP-31]]), und ein Vektor aus zwei Namen darf auch dort stehen, wo ein Name steht ([[DATA-04]]). Man könnte `[x [a b] ys]` darum auf zwei Arten lesen. Es gilt die, die auch ohne Kette gilt: `x` läuft über `[a b]`. Dann bleibt der Kette kein Binder:

```fuga finding=E-FORM-03@1
(|> [(pair 5 6)] (for-each [x [a b] [(pair 1 2)]] (+ x.first a)))
```

```fuga finding=E-FORM-03@2
(let [a 1 b 2]
  (|> [5 6] (for-each [x [a b]] (+ x 1))))
```

Wer das andere meint, schreibt den Binder ohne Sammlung ans Ende:

```fuga clean value=[6]
(|> [(pair 5 6)] (for-each [[a b] [(pair 1 2)] x] (+ x.first a)))
```

Ohne Kette:

```fuga clean value=[2|3]
(let [a 1 b 2]
  (for-each [x [a b]] (+ x 1)))
```
