---
type: rule
id: PURE-23
title: "Ein Funktionsargument lässt eine Methode nicht lesen"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "kein eigener Code: Der Aufruf eines Funktionsparameters ist kein Aufruf eines Operators, und was der `fn` liest, liest er dort, wo er steht ([[FN-04]]); `not_free_of_environment` in [[59-interfaces]] findet in der Methode deshalb nichts"
---
# PURE-23 Ein Funktionsargument lässt eine Methode nicht lesen

> Ein Funktionsargument lässt eine Methode nicht lesen.

Der zweite Satz von Z11 ([[ADR-0042]]). `nf-abschluss.md` Abschnitt 4 Punkt 7: „Drei Eigenschaften hängen nie an Typ- oder Funktionsargumenten: hat Zustand (W3 Regel 5; E2, E5), sendet, liest (eine Funktion liest an ihrem Ort, eine Methode gar nicht).“ Ruft eine Methode eine Funktion auf, die sie als Argument bekommt, liest die Funktion dort, wo sie steht ([[FN-04]], [[PURE-15]]); die Methode liest dadurch nichts.

Der `fn` liest `tick-dt` auf oberster Ebene, wo er steht. Die Methode `wende` ruft ihn auf und bleibt umgebungsfrei; die Instanz bekommt keinen Befund. `tick-dt` ist eine `Duration` ([[TIME-04]]); `seconds` macht daraus eine `Float` ([[TIME-10]]):

```fuga clean value=0.01666666753590107
(definterface Wende [t]
  (wende [(x t) (g (Fn [t] t))] -> t))
(instance Wende Float
  (wende [x g] (g x)))
(wende 1.0 (fn [y] (* y (seconds tick-dt))))
```

Ebenso mit `(entered?)`: Der `fn` liest es auf oberster Ebene, wo er steht, in der Bedingung eines `if` und in keinem eigenen Zweig ([[FN-04]]). Die Instanz bekommt keinen Befund, und `(wende 1 …)` ergibt im ersten Tick 1, danach 0:

```fuga clean value=1,0,0
(definterface Wende [t]
  (wende [(x t) (g (Fn [t] t))] -> t))
(instance Wende Int
  (wende [x g] (g x)))
(wende 1 (fn [y] (if (entered?) y 0)))
```
