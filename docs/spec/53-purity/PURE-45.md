---
type: rule
id: PURE-45
title: "Methoden sind umgebungsfrei"
status: proposed
source: "kern 3 Nr. 3 (Nachtrag vom 03.12.2026, NF Schritt 2; ändert W3 Regel 5)"
implementation: "`not_free_of_environment` in [[59-interfaces]] ([[PURE-22]]): Was eine Methode liest, ist E-FREI-01"
---
# PURE-45 Methoden sind umgebungsfrei

> Sie sind umgebungsfrei.

Der Nachtrag vom 03.12.2026 zu `kern.md` 3 Nr. 3; „sie“ sind die Methoden von Interfaces ([[PURE-44]]). Umgebungsfrei heißt rein und ohne Lesen ([[PURE-38]]). Der Satz danach begründet es: Sonst hinge an der gewählten Instanz, was ein generischer Operator liest. [[PURE-22]] und [[PURE-23]] sagen, wo der Fehler steht und was für Funktionsargumente einer Methode gilt.

Eine Methode, die `(entered?)` liest, ist rein, aber nicht umgebungsfrei: Der Satz verlangt E-FREI-01 in Zeile 4, in der Instanz:

```fuga finding=E-FREI-01@4
(definterface Frisch [t]
  (frisch [(x t)] -> Bool))
(instance Frisch Int
  (frisch [x] (entered?)))
(frisch 1)
```
