---
type: rule
id: PURE-19
title: "Der Code unter :pure"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Das Modell hält an jedem `defop` mit einer Angabe an (Kasten `options` in [[52-defop]])"
---
# PURE-19 Der Code unter `:pure`

> Körper eines `defop` mit `:pure`: E-REIN-06 (F56, F69, F74).

Der zweite Punkt der Liste zu P1 ([[ADR-0042]]): ein Code für die Stelle, gleich ob dort Zustand entsteht (F56), eine Wirkung steht (F69) oder ein Operator aufgerufen wird, der eine hat (F74). F69 und F74 senden an `pult`, ohne es zu deklarieren; ihr Fall steht hier mit `warne` aus [[FN-14]].

F56 aus der Probe ohne seine Kopfzeilen: Der Satz verlangt E-REIN-06 in Zeile 3. Das Modell hält an:

```fuga open=options
(defop traege [(x Float)] -> Float
  :pure
  (let [y (+ (* (prev y 0.0) 0.9) (* x 0.1))]
    y))

(output main (fill (rel 1.0) (traege 1.0)))
```

Wie F74: Der Satz verlangt E-REIN-06 am Aufruf `(warne …)` in Zeile 4:

```fuga open=options
(defop warne [(text String)] -> Unit (emit (Warn text)))
(defop pruefe [(x Int)] -> Int
  :pure
  (do (warne "geprueft") x))
(pruefe 1)
```
