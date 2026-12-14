---
type: rule
id: DEFOP-16
title: "Eine Zelle, die ein fn im defop anlegt, gehört dem Operator"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "kein eigener Code: Ein `prev` im `fn` liest die Zelle des Namens, den er nennt ([[FN-02]]), die Zelle eines Parameters entsteht je Aufruf ([[DEFOP-03]]), und dass der Operator damit Zustand hat, leitet [[DEFOP-19]] ab"
---
# DEFOP-16 Eine Zelle, die ein `fn` im `defop` anlegt, gehört dem Operator

> Legt ein `fn` im Körper eines `defop` eine Zelle auf einen Namen des Operators an, gehört sie dem Operator: `(defop vorher [(x Int)] -> Int (let [g (fn [y] (+ y (prev x 0)))] (g 0)))` hat Zustand, und `(vorher t)` mit `t` = 1, 2, 3, 4 ergibt 0, 1, 2, 3.

Z3 ([[ADR-0042]]). Ein `fn` darf `prev` auf äußere Namen ([[FN-02]]); die Zelle hat ihren Kontext dort, wo der Name definiert ist (kern 4.1 Nr. 2), für einen Parameter also in der Aufruf-Instanz ([[DEFOP-03]]). Sie ist Zustand des Operators, nicht des `fn`, und der Operator hat damit Zustand ([[PURE-01]]).

Das Modell rechnet den Wert schon:

```fuga clean value=0,1,2,3
(defop vorher [(x Int)] -> Int
  (let [g (fn [y] (+ y (prev x 0)))]
    (g 0)))
(let [t (+ (prev t 0) 1)]
  (vorher t))
```

Weil `vorher` Zustand hat, darf ihn kein `fn` aufrufen: Der Satz von [[FN-13]] verlangt E-REIN-01 am Aufruf `(vorher 1)` in Zeile 4. Der `fn` `g` dagegen blickt auf einen Namen des Operators und bekommt keinen Befund ([[FN-02]]):

```fuga finding=E-REIN-01@4
(defop vorher [(x Int)] -> Int
  (let [g (fn [y] (+ y (prev x 0)))]
    (g 0)))
(let [f (fn [] (vorher 1))]
  (f))
```
