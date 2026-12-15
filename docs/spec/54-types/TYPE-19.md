---
type: rule
id: TYPE-19
title: "Strings und Keywords"
status: decided
decisions:
  - "[[ADR-0063]]"
implementation: "`typed` in [[54-types]]; wie ein String im Text steht, sagt [[READ-05]]"
---
# TYPE-19 Strings und Keywords

> Strings und Keywords sind Werte der Typen `String` und `Keyword`.

Z5 ([[ADR-0063]]). [[IFACE-01]] nennt beide Typen, und K1 Regel 2 nennt ein Keyword vor den benannten Argumenten „einen Wert“ ([[DEFOP-25]]). Zwei Strings und zwei Keywords vergleichen von selbst:

```fuga clean value=true
(= "a" "a")
```

```fuga clean value=false
(= :a :b)
```

Ein String ist ein Wert des Programms:

```fuga clean value="abc"
"abc"
```

Ein String ist keine Zahl, und ein String ist kein Keyword; beides ist `E-TYP-09` ([[TYPE-04]]):

```fuga finding=E-TYP-09@1
(+ "a" 1)
```

```fuga finding=E-TYP-09@1
(= "a" :a)
```
