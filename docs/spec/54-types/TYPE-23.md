---
type: rule
id: TYPE-23
title: "Ein Name, der schon seinen Befund hat"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`of_name`, `circled` und `bound_twice_there` in [[54-types]]"
---
# TYPE-23 Ein Name, der schon seinen Befund hat

> Ein Gebrauch, der `E-NAME-01` bekommt, und jeder Gebrauch eines Namens, der auf einem Kreis liegt oder im selben `let`, unter denselben Parametern, im selben `for-each` oder im selben Muster mehr als einmal gebunden ist, gilt für die Typen wie ein Loch.

Satz S2d zu P2 ([[ADR-0109]]), in der Fassung aus dem Nachtrag des Pakets. `a` steht vor `b`, und mehr sagt der Prüfer dazu nicht:

```fuga finding=E-NAME-01@1
(let [a b
      b true]
  (+ a 1))
```

Ein Gebrauch nach der Bindung hat seinen Typ, und sein Fehler bleibt nach der Reparatur:

```fuga finding=E-NAME-01@1,E-TYP-09@3
(let [a b
      b true]
  (+ b 1))
```

Auf einem Kreis steht der Typ nie fest, auch wo die Form ihn zeigt:

```fuga finding=E-KAUSAL-01@1
(let [a (count [a 1])]
  (not a))
```

Zweimal gebunden: Ohne `a 1` stimmt `(not a)`:

```fuga finding=E-NAME-02@2
(let [a 1
      a true]
  (not a))
```

Ebenso zwei gleiche Parameter und zwei gleiche Namen im `for-each` und im Muster:

```fuga finding=E-NAME-02@1
(let [f (fn [x x] (+ x true))]
  (f 1 2))
```

```fuga finding=E-NAME-02@1
(for-each [x [1] x [true]] (+ x 1.5))
```

```fuga finding=E-NAME-02@2
(defenum Paar (P Int Bool))
(match (P 1 true) ((P a a) (+ a 1.5)))
```

Zwei Fälle desselben Namens zählt der Satz nicht auf ([[REC-14]]). `(A)` ist ein `E`, welcher von beiden es auch ist, und eine Zahl wird es mit keiner Reparatur:

```fuga finding=E-NAME-02@1,E-TYP-09@2
(defenum E (A) (A))
(+ 1 (A))
```
