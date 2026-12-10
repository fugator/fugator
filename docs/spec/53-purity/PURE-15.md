---
type: rule
id: PURE-15
title: "Eigenschaften hängen nie an Typ- oder Funktionsargumenten"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "noch keine: Das Modell kennt Funktionen als Argument nicht (Kasten `function-values` in [[50-fn]]) und keine Typparameter (Kasten `options` in [[52-defop]])"
---
# PURE-15 Eigenschaften hängen nie an Typ- oder Funktionsargumenten

> Hat Zustand, sendet und liest hängen nie an Typ- oder Funktionsargumenten: Ruft ein Operator einen Funktionsparameter auf, bekommt er davon nichts, und ein generischer Operator hat für jede Instanz dieselben Eigenschaften.

Z15 ([[ADR-0042]]). `kern.md` 3 Nr. 8: „Hat Zustand, sendet und liest hängen nie an Typ- oder Funktionsargumenten“; `nf-abschluss.md` Abschnitt 4 Punkt 7 fügt an: „eine Funktion liest an ihrem Ort, eine Methode gar nicht“. Was eine übergebene Funktion liest, liest sie dort, wo sie steht ([[FN-04]]), und einen Operator mit Zustand kann man nicht übergeben ([[FN-15]]).

`wende` ruft seinen Funktionsparameter auf und hat trotzdem keinen Zustand; ein `fn` darf ihn aufrufen. Das ergibt 1. Das Modell kennt eine Funktion als Argument nicht:

```fuga clean open=function-values
(defop wende [(g (Fn [] Int))] -> Int (g))
(let [f (fn [] (wende (fn [] 1)))]
  (f))
```
