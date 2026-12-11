---
type: rule
id: PURE-25
title: "Was rekursiv ist"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Das Modell hält an, wo ein `defop` sich selbst aufruft, auch über einen anderen (Kasten `recursion` in [[52-defop]]), und am bloßen Namen eines Operators (Kasten `function-values` in [[50-fn]])"
---
# PURE-25 Was rekursiv ist

> Rekursiv ist ein Operator, dessen Körper seinen eigenen Namen benutzt, als Aufruf, in einem `fn` oder als Funktionswert, und jeder Operator in einem Kreis von Aufrufen.

Der erste Satz von Z12 ([[ADR-0042]]), als Lesart vorgelegt und so bestätigt: `kern.md` 3 Nr. 6 erlaubt Rekursion nur reinen Operatoren, sagt aber nicht, was als rekursiv zählt. Die Folgen der Antwort A zu [[NR-34]] im Paket „Namen“ ([[ADR-0040]]) lassen einen Operator den Namen eines anderen benutzen, auch vor dessen Definition; so entstehen Kreise über mehrere Operatoren. Was ein rekursiver Operator darf, sagen [[PURE-26]] und [[PURE-27]].

Alle vier Operatoren sind rekursiv und rein, also erlaubt. Als Aufruf:

```fuga clean open=recursion
(defop hoch [(n Int)] -> Int (if (< n 1) 1 (* 2 (hoch (- n 1)))))
(hoch 3)
```

In einem `fn`:

```fuga clean open=recursion
(defop r [(n Int)] -> Int
  (let [f (fn [m] (r m))]
    (if (< n 1) 0 (f (- n 1)))))
(r 2)
```

Als Funktionswert; hier hält das Modell schon am bloßen Namen `r` an (Kasten `function-values` in [[50-fn]]):

```fuga clean open=function-values
(defop r [(n Int)] -> Int
  (let [g r]
    (if (< n 1) 0 (g (- n 1)))))
(r 2)
```

In einem Kreis von Aufrufen:

```fuga clean open=recursion
(defop gerade [(n Int)] -> Bool (if (< n 1) true (ungerade (- n 1))))
(defop ungerade [(n Int)] -> Bool (if (< n 1) false (gerade (- n 1))))
(gerade 4)
```
