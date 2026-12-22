---
type: rule
id: TYPE-20
title: "Nach einem Versuch, der nicht passt"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`unify` und `give_up` in [[54-types]]"
---
# TYPE-20 Nach einem Versuch, der nicht passt

> Passen zwei Typen nicht zueinander, bleibt vom Versuch nichts, und was in beiden offen ist, legt danach nichts anderes mehr fest.

Satz S2a zu P2 ([[ADR-0109]]); so stand es als Lesart in [[ADR-0063]]. Aus einem Fehler folgt damit kein zweiter. Der `fn` passt nicht zu `(Fn [Float] Float)`, denn er gibt einen `Bool`. Dass `v` dabei schon `Float` geworden war, gilt nicht mehr, und `(= v true)` in Zeile 3 bekommt keinen Befund; auch kein `E-TYP-01` kommt für `v` dazu:

```fuga finding=E-TYP-09@2
(defop zweimal [(f (Fn [Float] Float)) (x Float)] -> Float (f (f x)))
(zweimal (fn [v] (if true false
                   (= v true))) 1.0)
```

Zwei Fehler, die nichts miteinander zu tun haben, sind zwei Befunde. Die `0` müsste `0.0` heißen; die Zelle ist wegen ihr ein `Int`, und das passt weder zu `0.9` noch zum Ergebnis von `f`:

```fuga finding=E-TYP-09@2,E-TYP-09@3
(defop f [(x Float)] -> Float
  (let [y (+ (* (prev y 0) 0.9) x)]
    y))
(f 1.0)
```
