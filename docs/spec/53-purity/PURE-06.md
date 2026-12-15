---
type: rule
id: PURE-06
title: "Wo Reinheit verlangt ist, ist jede Wirkung verboten"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Das Modell kennt `send`, `emit` und `output` ([[62-effects]]), meldet sie aber nicht als unrein; im Körper eines `fn`, im Startwert eines `prev`, im `:init` eines Lesers, hinter `:key`, in einem Delegate und in einem Operator unter `:pure` oder mit Rekursion hält es an ihnen an (Kasten `effect-purity` dort), über einen Aufruf an ihren Zielen"
---
# PURE-06 Wo Reinheit verlangt ist, ist jede Wirkung verboten

> Welche Formen Wirkungen sind, hat das Paket „Wirkungen“ entschieden (P3 dort); wo Reinheit verlangt ist, ist jede verboten, auch über einen Aufruf.

Der zweite Satz von Z9 ([[ADR-0042]]). Die Liste der Wirkungen steht in [[EFFECT-01]], aus P3 von [[ADR-0041]]. Welchen Code der Befund hat, sagt die Stelle ([[PURE-08]]): im `fn` E-REIN-02, im Startwert E-REIN-05 ([[PREV-10]]), unter `:pure` E-REIN-06 ([[PURE-19]]), in einem rekursiven Operator E-REKURSION-01 ([[PURE-27]]).

Im `fn` verlangt der Satz E-REIN-02 am `emit` in Zeile 1. Eine Wirkung meldet das Modell noch nicht als unrein; es hält an `Warn` an, das es nicht kennt (Kasten `library` in [[20-expressions]]), und am `emit` dort (Kasten `effect-purity` in [[62-effects]]):

```fuga open=library
(let [f (fn [t] (emit (Warn t)))]
  (f "zu laut"))
```

Über einen Aufruf unter `:pure`, wie F74 der Probe: Der Satz verlangt E-REIN-06 am Aufruf `(warne …)` in Zeile 2. Auch hier hält das Modell an `Warn` an:

```fuga open=library
(defop warne [(text String)] -> Unit (emit (Warn text)))
(defop pruefe [(x Int)] -> Int :pure (do (warne "geprueft") x))
(pruefe 1)
```
