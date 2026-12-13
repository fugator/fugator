---
type: rule
id: PURE-23
title: "Ein Funktionsargument lässt eine Methode nicht lesen"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Das Modell kennt Interfaces und Instanzen nicht (Kasten `methods` in [[53-purity]])"
---
# PURE-23 Ein Funktionsargument lässt eine Methode nicht lesen

> Ein Funktionsargument lässt eine Methode nicht lesen.

Der zweite Satz von Z11 ([[ADR-0042]]). `nf-abschluss.md` Abschnitt 4 Punkt 7: „Drei Eigenschaften hängen nie an Typ- oder Funktionsargumenten: hat Zustand (W3 Regel 5; E2, E5), sendet, liest (eine Funktion liest an ihrem Ort, eine Methode gar nicht).“ Ruft eine Methode eine Funktion auf, die sie als Argument bekommt, liest die Funktion dort, wo sie steht ([[FN-04]], [[PURE-15]]); die Methode liest dadurch nichts.

Der `fn` liest `tick-dt` auf oberster Ebene, wo er steht. Die Methode `wende` ruft ihn auf und bleibt umgebungsfrei; die Instanz bekommt keinen Befund. Das Modell kennt Interfaces nicht:

```fuga clean open=library
(definterface Wende [t]
  (wende [(x t) (g (Fn [t] t))] -> t))
(instance Wende Float
  (wende [x g] (g x)))
(wende 1.0 (fn [y] (* y tick-dt)))
```
