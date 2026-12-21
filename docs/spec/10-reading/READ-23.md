---
type: rule
id: READ-23
title: "Ebenso mit einem anderen Minus"
status: decided
diagnostic: E-BLATT-01
decisions:
  - "[[ADR-0098]]"
implementation: "wie [[READ-20]]: `leaf_no_number` in [[20-expressions]], an `begins_with_other_minus` ([[READ-22]])"
---
# READ-23 Ebenso mit einem anderen Minus

> Ebenso ein Blatt, das mit U+2212 (`−`), U+FE63 (`﹣`) oder U+FF0D (`－`) und einem Zeichen beginnt, das Unicode als Ziffer führt.

Der Satz aus [[ADR-0098]], gebaut wie [[READ-21]]: „Ebenso“ meint den Satz von [[READ-20]]. Ein solches Blatt steht nur, wo eine Deklaration es liest, und ist sonst `E-BLATT-01`. Ein Name ist es nicht ([[READ-22]]), eine Zahl auch nicht ([[READ-14]]):

```fuga finding=E-BLATT-01@1
(let [x 2] (* x −3))
```

Auch mit einem Punkt, in einem Zweig, der nicht läuft ([[IF-03]]), und allein:

```fuga finding=E-BLATT-01@1
(if false −3.5 1)
```

```fuga finding=E-BLATT-01@1
﹣١
```

Mit dem Minus `-` ist dasselbe Blatt eine Zahl ([[READ-06]]):

```fuga clean value=-6
(let [x 2] (* x -3))
```
