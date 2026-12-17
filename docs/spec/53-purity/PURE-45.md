---
type: rule
id: PURE-45
title: "Methoden sind umgebungsfrei"
status: decided
implementation: "`not_free_of_environment` in [[59-interfaces]] ([[PURE-22]]): Was eine Methode liest, ist E-FREI-01"
decisions:
  - "[[ADR-0080]]"
---
# PURE-45 Methoden sind umgebungsfrei

> Methoden von Interfaces sind umgebungsfrei.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Sie sind umgebungsfrei.“, mit der Quelle kern 3 Nr. 3 (Nachtrag vom 03.12.2026, NF Schritt 2; ändert W3 Regel 5). Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der Nachtrag vom 03.12.2026 zu `kern.md` 3 Nr. 3; „sie“ sind die Methoden von Interfaces ([[PURE-44]]). Umgebungsfrei heißt rein und ohne Lesen ([[PURE-38]]). Der Satz danach begründet es: Sonst hinge an der gewählten Instanz, was ein generischer Operator liest. [[PURE-22]] und [[PURE-23]] sagen, wo der Fehler steht und was für Funktionsargumente einer Methode gilt.

Eine Methode, die `(entered?)` liest, ist rein, aber nicht umgebungsfrei: Der Satz verlangt E-FREI-01 in Zeile 4, in der Instanz:

```fuga finding=E-FREI-01@4
(definterface Frisch [t]
  (frisch [(x t)] -> Bool))
(instance Frisch Int
  (frisch [x] (entered?)))
(frisch 1)
```
