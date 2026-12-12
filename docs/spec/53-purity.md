---
type: chapter
title: "Reinheit"
status: draft
date: 2026-12-10
needs:
  - "[[00-foundations]]"
  - "[[20-expressions]]"
---
# Reinheit

Was Zustand hat, was rein ist, wo Reinheit verlangt ist und welchen Code ein Befund dort hat, was `:pure` zusagt, wo umgebungsfrei verlangt ist und wann ein Operator rekursiv sein darf. Die Sätze stehen in `kern.md` 3 und 9.1 und in [[ADR-0042]]. Was ein `fn` liest und wann `check` den Hinweis gibt, steht in [[50-fn]], wann ein Operator Zustand hat, in [[52-defop]], was im Startwert eines `prev` gilt, in [[40-state]].

Das Kapitel ist noch eine Karte. Das Modell leitet nicht ab, ob ein Operator Zustand hat (Kasten `derived` in [[52-defop]]), kennt `:pure` nicht (Kasten `options`), hält an jeder Rekursion an (Kasten `recursion`) und kennt weder Methoden noch die meisten Stellen, an denen Reinheit verlangt ist; die Regeln hier haben deshalb noch keinen Code. Ihre Beispiele halten fest, wo das Modell heute anhält, und ihr Text sagt, was der Satz verlangt. Wo das Modell schon rechnet, stehen die Werte und Befunde da.

## Was Zustand hat

![[PURE-01]]

![[PURE-02]]

![[PURE-03]]

![[PURE-04]]

![[PURE-07]]

## Rein

![[PURE-05]]

![[PURE-06]]

## Namen im Operator

![[PURE-14]]

## Funktions- und Typargumente

![[PURE-15]]

## Wo Reinheit verlangt ist

`kern.md` 9.1 zählt die Stellen auf. Die Regeln für den Startwert eines `prev` stehen in [[40-state]], die für einen `fn` in [[50-fn]], die für `:pure`, umgebungsfreie Stellen und Rekursion weiter unten. Hier stehen die übrigen Stellen und was über einen Aufruf gilt.

![[PURE-35]]

![[PURE-13]]

![[NR-47]]

![[PURE-11]]

![[PURE-12]]

![[PURE-08]]

![[PURE-09]]

![[PURE-33]]

![[PURE-34]]

![[PURE-10]]

## `:pure`

![[PURE-16]]

![[PURE-17]]

![[PURE-18]]

![[PURE-19]]

![[PURE-20]]

## Umgebungsfrei

![[PURE-21]]

![[PURE-22]]

![[PURE-23]]

## Rekursion

![[PURE-25]]

![[PURE-26]]

![[PURE-27]]

![[PURE-24]]

![[PURE-28]]

## Die Grenze der Tiefe

![[PURE-29]]

![[PURE-30]]

![[PURE-31]]

![[PURE-32]]

## Was das Modell noch nicht enthält

> [!missing] methods
> Methoden von Interfaces und ihre Instanzen. Eine Methode ist umgebungsfrei (`kern.md` 3 Nr. 3, Nachtrag vom 03.12.2026; [[PURE-22]], [[PURE-23]]), und ein Fehler in ihr steht in der Instanz ([[PURE-24]]). Das Modell kennt weder Interfaces noch Instanzen; sie kommen mit den Interfaces aus „Werte und Typen“ ([[ADR-0036]], Kasten `interfaces` in [[59-interfaces]]).

> [!missing] pure-places
> Stellen, an denen Reinheit oder Umgebungsfreiheit verlangt ist und die das Modell nicht kennt: Slots von `draw` ([[PURE-11]]), Ausdrücke und Delegates in Deklarationen ([[PURE-13]]), `Migrate`, `:else` an Feldern und an `Stored` und Delegates von `Test … :expect` ([[PURE-21]]). Bis sie im Modell sind, hält es an ihren Köpfen an wie an jedem, den es nicht kennt (Kasten `library` in [[20-expressions]]). Die Delegates von `filter`, `fold` und `iterate` und `:init` eines Pools kennt es ([[64-collections]]). Kommen Deklarationen ins Modell, hält es an [[NR-47]] an, wo eine Deklaration, die der Host außerhalb eines Ticks auswertet, etwas liest, Zustand oder eine Wirkung hat, bis die Frage beantwortet ist. Den `:default` eines `Control` kennt es ([[PORT-29]]); wo er liest, Zustand hat oder wirkt, hält es an der Frage [[NR-73]] an, wer ihn auswertet.
