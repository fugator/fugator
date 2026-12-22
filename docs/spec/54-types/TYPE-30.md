---
type: rule
id: TYPE-30
title: "Der Typ nach einem Befund"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`each_of`, `called`, `no_function` und `give_up` in [[54-types]], `same_collection` in [[64-collections]]"
---
# TYPE-30 Der Typ nach einem Befund

> Hat ein Ausdruck einen Befund der Typen, hat er trotzdem den Typ, den die Regel seiner Form auch ohne die falschen Teile nennt; nennt sie ihm keinen, gilt er wie ein Loch.

Satz S3c aus dem Nachtrag des Pakets ([[ADR-0109]]). Ein Vergleich ist ein `Bool`, was auch immer seine Seiten sind, und darum passt `b` nicht zu `+`:

```fuga finding=E-TYP-09@1,E-TYP-09@2
(let [b (= 1 true)]
  (+ 1 b))
```

`mod` gibt ein `Int` ([[NUM-09]]), und ein eigener Operator, was hinter `->` steht:

```fuga finding=E-TYP-09@1,E-TYP-09@2
(let [b (mod 1.5 2)]
  (+ 1.5 b))
```

```fuga finding=E-TYP-09@2,E-TYP-09@3
(defop f [(x Int)] -> Int x)
(let [b (f true)]
  (+ 1.5 b))
```

`filter` gibt eine Sammlung wie seine erste. Ist die keine, nennt nichts den Typ, und `b` passt an jede Stelle:

```fuga finding=E-TYP-07@1
(let [b (filter 1 (fn [x] true))]
  (+ 1.5 b))
```

Ebenso ein `if`, dessen Zweige nicht zueinander passen ([[TYPE-25]]):

```fuga finding=E-TYP-09@1
(let [b (if true 1 false)]
  (vec2 b b))
```
