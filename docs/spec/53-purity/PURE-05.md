---
type: rule
id: PURE-05
title: "Rein heißt ohne Zustand und ohne Wirkung"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "für den Zustand kein eigener Code: Ob ein Operator Zustand hat, leitet [[DEFOP-19]] ab. Wirkungen meldet das Modell noch nicht als unrein; im Körper eines `fn`, im Startwert eines `prev`, im `:init` eines Lesers, hinter `:key`, in einem Delegate und in einem Operator unter `:pure` oder mit Rekursion hält es an ihnen an (Kasten `effect-purity` in [[62-effects]]), über einen Aufruf an ihren Zielen"
---
# PURE-05 Rein heißt ohne Zustand und ohne Wirkung

> Rein heißt ohne Zustand und ohne Wirkung.

Der erste Satz von Z9 ([[ADR-0042]]). `kern.md` 3 Nr. 1 sagt „Rein ist er ohne Zustand und ohne `send`“, und 9.4 rechnet zu „sendet“ „`send` und die anderen Wirkungen“. Lesen macht nicht unrein (kern 3 Nr. 1, Nachtrag vom 03.12.2026). Welche Formen Wirkungen sind, sagt [[PURE-06]].

`doppelt` ist rein, und ein `fn` darf ihn aufrufen; das Modell rechnet es:

```fuga clean value=6
(defop doppelt [(x Int)] -> Int (* x 2))
(let [f (fn [y] (doppelt y))]
  (f 3))
```

`frisch` liest nur und ist rein ([[DEFOP-17]]), und ein `fn` darf ihn aufrufen:

```fuga clean value=true,false,false,false
(defop frisch [] -> Bool (entered?))
(let [f (fn [] (frisch))]
  (f))
```

`halte` hat Zustand und ist nicht rein; der Satz von [[FN-13]] verlangt E-REIN-01 am Aufruf in Zeile 2:

```fuga finding=E-REIN-01@2
(defop halte [(c Bool)] -> Int (every-when c 1))
(let [f (fn [] (halte true))]
  (f))
```
