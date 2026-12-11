---
type: rule
id: PURE-45
title: "Methoden sind umgebungsfrei"
status: proposed
source: "kern 3 Nr. 3 (Nachtrag vom 03.12.2026, NF Schritt 2; ändert W3 Regel 5)"
implementation: "noch keine: Das Modell kennt weder Interfaces noch Instanzen (Kasten `methods` in [[53-purity]])"
---
# PURE-45 Methoden sind umgebungsfrei

> Sie sind umgebungsfrei.

Der Nachtrag vom 03.12.2026 zu `kern.md` 3 Nr. 3; „sie“ sind die Methoden von Interfaces ([[PURE-44]]). Umgebungsfrei heißt rein und ohne Lesen ([[PURE-38]]). Der Satz danach begründet es: Sonst hinge an der gewählten Instanz, was ein generischer Operator liest. [[PURE-22]] und [[PURE-23]] sagen, wo der Fehler steht und was für Funktionsargumente einer Methode gilt.

Eine Methode, die `(entered?)` liest, ist rein, aber nicht umgebungsfrei: Der Satz verlangt E-FREI-01 in Zeile 4, in der Instanz. Das Modell kennt Interfaces nicht:

```fuga open=library
(definterface Frisch [t]
  (frisch [(x t)] -> Bool))
(instance Frisch Int
  (frisch [x] (entered?)))
(frisch 1)
```
