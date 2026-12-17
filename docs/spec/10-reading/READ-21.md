---
type: rule
id: READ-21
title: "Ebenso mit einer anderen Ziffer"
status: decided
diagnostic: E-BLATT-01
decisions:
  - "[[ADR-0071]]"
implementation: "wie [[READ-20]]: `leaf_no_number` in [[20-expressions]], an `begins_with_other_digit` ([[READ-13]])"
---
# READ-21 Ebenso mit einer anderen Ziffer

> Ebenso ein Blatt, das mit einem anderen Zeichen, das Unicode als Ziffer führt, oder mit einem Minus und einem solchen Zeichen beginnt.

Der Satz N5 aus [[ADR-0071]]; mit [[READ-20]] beantwortet er [[NR-43]] mit Antwort 2 (Karte 6). „Ebenso“ meint den Satz davor: Ein solches Blatt steht nur, wo eine Deklaration es liest, und ist sonst `E-BLATT-01`. Welche Zeichen Unicode als Ziffer führt, sagt [[READ-13]]:

```fuga finding=E-BLATT-01@1
(let [a ١٢] a)
```

```fuga finding=E-BLATT-01@1
(if false -² 1)
```

Mit den Ziffern `0` bis `9` ist dasselbe Blatt eine Zahl:

```fuga clean value=12
(let [a 12] a)
```
