---
type: rule
id: TYPE-31
title: "Der Typ einer Rechnung, die nicht passt"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`pair_type` und `beside` in [[73-library]]"
---
# TYPE-31 Der Typ einer Rechnung, die nicht passt

> Passen in einer Rechnung zwei Zahlen nicht zueinander, hat sie den Typ der ersten; ist eines der Argumente keine Zahl, gilt sie wie ein Loch.

Satz S3d aus dem Nachtrag des Pakets ([[ADR-0109]]). Nach [[TYPE-27]] ist das spätere Argument falsch, also zählt das erste. `(count [1])` ist ein `Int`, und `b` ist es auch:

```fuga finding=E-TYP-09@1
(let [b (+ (count [1]) 2.5)]
  (mod b 2))
```

Steht das `Float` vorn, ist `b` eines und passt nicht zu `mod`:

```fuga finding=E-TYP-09@1,E-TYP-09@2
(let [b (+ 2.5 (count [1]))]
  (mod b 2))
```

Neben einem `Bool` weiß der Prüfer nicht, was gemeint war:

```fuga finding=E-TYP-09@1
(let [b (+ 1.5 true)]
  (mod b 2))
```

```fuga finding=E-TYP-09@1
(let [b (max true 1)]
  (+ 1.5 b))
```

Ebenso, wo die Zahl vorn steht:

```fuga finding=E-TYP-09@1
(let [b (max 1.5 true)]
  (mod b 1))
```

Was in ihren Argumenten noch offen ist, legt die Rechnung dann nicht fest ([[54-types]]): `x` steht in einem davon neben einer 1 und bleibt offen, und der Aufruf in Zeile 2 bekommt keinen zweiten Befund ([[TYPE-20]]):

```fuga finding=E-TYP-06@1
(let [f (fn [x] (+ [] (if true x 1)))]
  (f true))
```
