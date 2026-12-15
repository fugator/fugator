---
type: rule
id: GPU-23
title: "Der Fehler steht am Aufruf und nennt den Weg"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "reported in [[66-gpu]]: was ein Aufruf in einem GPU-Körper erreicht, meldet der Prüfer an der Zeile des Aufrufs; den Weg nennt die Meldung."
---
# GPU-23 Der Fehler steht am Aufruf und nennt den Weg

> Wo Lesen eingeschränkt ist, gilt: „der Fehler steht am Aufruf und nennt den Weg“, auch für „Listen, Strings und Events in einem GPU-Körper (9.2)“.

Die Zeile aus der Tabelle von kern 9.4, als Satz gefasst wie Z1.62 im Dokument, mit ihren Worten in Anführungszeichen ([[ADR-0058]]). Im Dokument liest `staerke` einen Port; Ports kennt das Modell nicht. Hier legt `summe` eine Liste an, und der Fehler steht am Aufruf in Zeile 2, nicht in Zeile 1:

```fuga finding=E-GPU-04@2 size=2x1
(defop summe [(x Float)] -> Float (fold x [0.5 1.0] (fn [s q] (+ s q))))
(generate (rel 1.0) (fn [p] (summe p.uv.x)))
```

Auf der CPU ergibt derselbe Aufruf einen Wert:

```fuga clean value=1.75
(defop summe [(x Float)] -> Float (fold x [0.5 1.0] (fn [s q] (+ s q))))
(summe 0.25)
```
