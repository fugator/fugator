---
type: rule
id: PURE-06
title: "Wo Reinheit verlangt ist, ist jede Wirkung verboten"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Das Modell kennt keine Wirkungen (Kasten `effects` in [[30-names]]); an `send` und `emit` hält es an wie an jedem Kopf, den es nicht kennt (Kasten `library` in [[20-expressions]])"
---
# PURE-06 Wo Reinheit verlangt ist, ist jede Wirkung verboten

> Welche Formen Wirkungen sind, hat das Paket „Wirkungen“ entschieden (P3 dort); wo Reinheit verlangt ist, ist jede verboten, auch über einen Aufruf.

Der zweite Satz von Z9 ([[ADR-0042]]). Die Liste der Wirkungen steht im Eintrag dieses Pakets (ADR-0041), der noch nicht auf `main` liegt. Welchen Code der Befund hat, sagt die Stelle ([[PURE-08]]): im `fn` E-REIN-02, im Startwert E-REIN-05 ([[PREV-10]]), unter `:pure` E-REIN-06 ([[PURE-19]]), in einem rekursiven Operator E-REKURSION-01 ([[PURE-27]]).

Im `fn` verlangt der Satz E-REIN-02 am `emit` in Zeile 1. Das Modell kennt `emit` nicht:

```fuga open=library
(let [f (fn [t] (emit (Warn t)))]
  (f "zu laut"))
```

Über einen Aufruf unter `:pure`, wie F74 der Probe: Der Satz verlangt E-REIN-06 am Aufruf `(warne …)` in Zeile 2. Das Modell hält an jedem `defop` mit einer Angabe an:

```fuga open=options
(defop warne [(text String)] -> Unit (emit (Warn text)))
(defop pruefe [(x Int)] -> Int :pure (do (warne "geprueft") x))
(pruefe 1)
```
