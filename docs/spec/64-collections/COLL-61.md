---
type: rule
id: COLL-61
title: "Ein Element, wo eine Sammlung erwartet wird"
status: decided
diagnostic: E-TYP-07
decisions:
  - "[[ADR-0063]]"
  - "[[ADR-0112]]"
implementation: "`mismatch` in [[54-types]] und `element_of` in [[64-collections]], der Befund in [[COLL-27]]"
---
# COLL-61 Ein Element, wo eine Sammlung erwartet wird

> Ein Element, wo eine Sammlung erwartet wird, ist `E-TYP-07`.

N23 zu P15 ([[ADR-0063]]). An `for-each`, an einem Aggregat und an einem Parameter, der eine Liste nimmt:

```fuga finding=E-TYP-07@1
(for-each [x 5] x)
```

Auch wo `_` das Element nimmt und es damit nichts bindet ([[LET-09]]):

```fuga finding=E-TYP-07@1
(for-each [_ 5] 1)
```

```fuga finding=E-TYP-07@1
(sum 5)
```

```fuga finding=E-TYP-07@2
(defop f [(xs (List Int))] -> Int (count xs))
(f 5)
```

Mit einer Liste ist der Wert 3:

```fuga clean value=3
(sum (list 1 2))
```

An der Stelle von `ys` in `append` sagt es [[COLL-27]]; den umgekehrten Fall [[COLL-03]].
