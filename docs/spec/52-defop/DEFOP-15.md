---
type: rule
id: DEFOP-15
title: "Ein prev ohne Namen ist eine Zelle des Operators"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "kein eigener Code: Die Zelle entsteht je Aufruf wie jede Zelle im Körper ([[PREV-02]], [[DEFOP-03]]), und dass der Operator damit Zustand hat, leitet [[DEFOP-19]] ab"
---
# DEFOP-15 Ein `prev` ohne Namen ist eine Zelle des Operators

> Ein `prev` über einem Ausdruck ohne Namen ist im Körper eines `defop` eine Zelle des Operators, wie im `fn` (FN-02).

Z2 ([[ADR-0042]]). Für einen Ausdruck ohne Namen ist der Kontext der Ort des `prev` ([[PREV-02]]); im Körper eines `defop` liegt er im Operator, und jeder Aufruf hat seine eigene Zelle ([[DEFOP-03]]). Damit hat der Operator Zustand ([[PURE-01]]), wie ein `fn` mit einem solchen `prev` eigenen Zustand hätte ([[FN-02]]). Den Hinweis W-ZUSTAND-03 für ein `prev` über einem Ausdruck ohne Namen gibt das Modell schon ([[PREV-05]]).

Das Modell rechnet die Zelle schon: `(f 1)` ergibt 0, dann 2.

```fuga finding=W-ZUSTAND-03@1 value=0,2,2,2
(defop f [(x Int)] -> Int (prev (+ x 1) 0))
(f 1)
```

Zwei Aufrufe haben zwei Zellen: 0 und 0, dann 2 und 11.

```fuga finding=W-ZUSTAND-03@1 value=0,13,13,13
(defop f [(x Int)] -> Int (prev (+ x 1) 0))
(+ (f 1) (f 10))
```

Weil `f` Zustand hat, darf ihn kein `fn` aufrufen: Der Satz von [[FN-13]] verlangt E-REIN-01 am Aufruf `(f 1)` in Zeile 2, und den Hinweis zum `prev` gibt es weiter:

```fuga finding=E-REIN-01@2,W-ZUSTAND-03@1
(defop f [(x Int)] -> Int (prev (+ x 1) 0))
(let [g (fn [] (f 1))]
  (g))
```
