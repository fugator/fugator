---
type: rule
id: PURE-15
title: "Eigenschaften hängen nie an Typ- oder Funktionsargumenten"
status: proposed
decisions:
  - "[[ADR-0042]]"
implementation: "kein eigener Code: Der Aufruf eines Funktionsparameters ist kein Aufruf eines Operators, und was ein Operator hat und liest, leitet der Prüfer an seinem Text ab ([[DEFOP-19]], [[DEFOP-17]]), gleich mit welchen Typen er aufgerufen wird"
---
# PURE-15 Eigenschaften hängen nie an Typ- oder Funktionsargumenten

> Hat Zustand, sendet und liest hängen nie an Typ- oder Funktionsargumenten: Ruft ein Operator einen Funktionsparameter auf, bekommt er davon nichts, und ein generischer Operator hat für jede Instanz dieselben Eigenschaften.

Z15 ([[ADR-0042]]). `kern.md` 3 Nr. 8: „Hat Zustand, sendet und liest hängen nie an Typ- oder Funktionsargumenten“; `nf-abschluss.md` Abschnitt 4 Punkt 7 fügt an: „eine Funktion liest an ihrem Ort, eine Methode gar nicht“. Was eine übergebene Funktion liest, liest sie dort, wo sie steht ([[FN-04]]), und einen Operator mit Zustand kann man nicht übergeben ([[FN-15]]).

`wende` ruft seinen Funktionsparameter auf und hat trotzdem keinen Zustand; ein `fn` darf ihn aufrufen. Das ergibt 1:

```fuga clean value=1
(defop wende [(g (Fn [] Int))] -> Int (g))
(let [f (fn [] (wende (fn [] 1)))]
  (f))
```

`mische` ist generisch und hat für jede Instanz von `Mischen` dieselben Eigenschaften, hier keinen Zustand: Ein `fn` darf ihn aufrufen, und das ergibt 2.0. `Lerp` hieße hier ein Interface der Bibliothek ([[REC-14]]); das Beispiel nennt sein eigenes `Mischen`:

```fuga clean value=2.0
(definterface Mischen [t]
  (mischen [(a t) (b t) (w Float)] -> t))
(instance Mischen Float
  (mischen [a b w] (+ a (* (- b a) w))))
(defop mische [(a t) (b t)] -> t
  :where [(Mischen t)]
  (mischen a b 0.5))
(let [f (fn [] (mische 1.0 3.0))]
  (f))
```
