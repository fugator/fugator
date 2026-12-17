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

`doppelt` hat keinen Zustand und sendet nicht; `p` darf ihn unter `:pure` aufrufen (dieses und die zwei nächsten Beispiele kamen mit [[ADR-0080]] von [[PURE-36]]):

```fuga clean value=6
(defop doppelt [(x Int)] -> Int (* x 2))
(defop p [(x Int)] -> Int :pure (doppelt x))
(p 3)
```

`zaehler` hat Zustand und ist nicht rein; unter `:pure` ist sein Aufruf E-REIN-06 in Zeile 2:

```fuga finding=E-REIN-06@2
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(defop p [] -> Int :pure (zaehler))
(p)
```

`melde` sendet und ist nicht rein; der Satz verlangt auch hier E-REIN-06 in Zeile 2. Eine Wirkung meldet das Modell noch nicht als unrein. Über den Aufruf hält es an ihrem Ziel an, hier an `show`, das ein Operator ansprechen darf ([[EFFECT-07]]) und von dem das Modell nicht kennt, was es annimmt (Kasten `builtin-targets` in [[62-effects]]):

```fuga open=builtin-targets
(defop melde [(x Int)] -> Int (do (send x -> show) x))
(defop p [(x Int)] -> Int :pure (melde x))
(p 3)
```
