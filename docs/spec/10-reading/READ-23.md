---
type: rule
id: READ-23
title: "Ein Blatt mit einem anderen Minuszeichen und einer Ziffer"
status: decided
diagnostic: E-BLATT-01
decisions:
  - "[[ADR-0098]]"
implementation: "wie [[READ-20]]: `leaf_no_number` in [[20-expressions]], an `begins_with_other_minus` ([[READ-22]])"
---
# READ-23 Ein Blatt mit einem anderen Minuszeichen und einer Ziffer

> Ein Blatt, das mit U+2212 (`−`), U+FE63 (`﹣`) oder U+FF0D (`－`) und einem Zeichen beginnt, das Unicode als Ziffer führt, steht nur, wo eine Deklaration es liest, und ist sonst `E-BLATT-01`.

Der Satz aus [[ADR-0098]]; er sagt für die drei anderen Minuszeichen, was [[READ-20]] und [[READ-21]] für die Ziffern und das Minus `-` sagen. Ein Name ist ein solches Blatt nicht ([[READ-22]]), eine Zahl auch nicht ([[READ-14]]):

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

Was eine Deklaration an einem solchen Blatt liest, sagt ihr Kapitel; bis dahin hält das Modell dort an wie bei [[READ-20]] (Kasten `library`):

```fuga clean open=library
(Control uhr :default −3)
```
