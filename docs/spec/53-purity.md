---
type: chapter
title: "Reinheit"
status: draft
date: 2026-12-10
needs:
  - "[[00-foundations]]"
  - "[[10-reading]]"
  - "[[20-expressions]]"
  - "[[30-names]]"
  - "[[35-if]]"
  - "[[40-state]]"
  - "[[42-reset-when]]"
  - "[[44-every-when]]"
  - "[[46-entered]]"
  - "[[50-fn]]"
  - "[[52-defop]]"
---
# Reinheit

Was Zustand hat, was rein ist, wo Reinheit verlangt ist und welchen Code ein Befund dort hat, was `:pure` zusagt, wo umgebungsfrei verlangt ist und wann ein Operator rekursiv sein darf. Die Sätze stehen in `kern.md` 3 und 9.1 und in [[ADR-0042]]. Was ein `fn` liest und wann `check` den Hinweis gibt, steht in [[50-fn]], wann ein Operator Zustand hat, in [[52-defop]], was im Startwert eines `prev` gilt, in [[40-state]].

Das Modell leitet ab, ob ein Operator Zustand hat und was er an seiner Aufrufstelle liest ([[DEFOP-19]], [[DEFOP-17]]), prüft `:pure` am Körper ([[PURE-19]]) und meldet Rekursion mit Zustand ([[PURE-27]]); reine Rekursion rechnet es bis vier Aufrufe tief (Kasten `depth` unten). Es kennt noch keine Wirkungen, keine Methoden und die meisten Stellen nicht, an denen Reinheit verlangt ist; dort halten die Beispiele fest, wo es anhält, und der Text sagt, was der Satz verlangt. Ein Beispiel mit einem Befund und einem Halt zugleich steht als Python-Sitzung, die die Regel selbst fragt.

## Was Zustand hat

![[PURE-01]]

![[PURE-02]]

![[PURE-03]]

![[PURE-04]]

![[PURE-07]]

## Rein und umgebungsfrei

![[PURE-36]]

![[PURE-05]]

![[PURE-06]]

![[PURE-37]]

![[PURE-38]]

![[PURE-39]]

## Lesen

![[PURE-49]]

![[PURE-50]]

![[PURE-51]]

![[PURE-52]]

![[PURE-53]]

![[PURE-54]]

## Namen im Operator

![[PURE-14]]

## Funktions- und Typargumente

![[PURE-55]]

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

![[PURE-56]]

![[NR-72]]

![[PURE-33]]

![[PURE-34]]

![[PURE-10]]

![[PURE-57]]

## `:pure`

![[PURE-40]]

![[PURE-41]]

![[PURE-16]]

![[PURE-17]]

![[PURE-18]]

![[PURE-19]]

![[PURE-20]]

![[PURE-43]]

## Umgebungsfrei

![[PURE-42]]

![[PURE-21]]

![[PURE-44]]

![[PURE-45]]

![[PURE-22]]

![[PURE-23]]

## Rekursion

![[PURE-46]]

![[PURE-25]]

![[PURE-26]]

![[PURE-27]]

![[PURE-24]]

![[PURE-28]]

## Die Grenze der Tiefe

![[PURE-47]]

![[PURE-29]]

![[PURE-30]]

![[PURE-31]]

![[PURE-32]]

![[PURE-48]]

## Was das Modell noch nicht enthält

> [!missing] methods
> Methoden von Interfaces und ihre Instanzen. Eine Methode ist umgebungsfrei (`kern.md` 3 Nr. 3, Nachtrag vom 03.12.2026; [[PURE-22]], [[PURE-23]]), und ein Fehler in ihr steht in der Instanz ([[PURE-24]]). Das Modell kennt weder Interfaces noch Instanzen; sie kommen mit den Interfaces aus „Werte und Typen“ ([[ADR-0036]], Kasten `interfaces` in [[59-interfaces]]).

> [!missing] depth
> Die Grenze der Tiefe ([[PURE-29]] bis [[PURE-32]]): eine großzügige Vorgabe, die die Island ändern kann. Wie das Wort an der Island heißt und wo die Zahl steht, kommt mit den anderen Grenzen; bis dahin hat sie im Modell keine Schreibweise ([[ADR-0042]], Folgen). Das Modell rechnet Rekursion bis vier Aufrufe tief, denn so viele braucht `(hoch 3)` = 8 ([[PURE-26]]), und hält beim fünften Aufruf eines Operators an, der in einem Kreis liegt ([[PURE-30]], [[PURE-31]]). Ein Operator, der sich ohne Ende selbst aufruft, und zwei, die einander aufrufen:

```fuga clean open=depth
(defop f [(x Int)] -> Int (f x))
(f 1)
```

```fuga clean open=depth
(defop ping [(n Int)] -> Int (if (< n 1) 0 (pong (- n 1))))
(defop pong [(n Int)] -> Int (ping n))
(ping 3)
```

> [!missing] pure-places
> Stellen, an denen Reinheit oder Umgebungsfreiheit verlangt ist und die das Modell nicht kennt: Slots von `draw` ([[PURE-11]]), Ausdrücke und Delegates in Deklarationen ([[PURE-13]]), `Migrate`, `:else` an Feldern und an `Stored` und Delegates von `Test … :expect` ([[PURE-21]]). Bis sie im Modell sind, hält es an ihren Köpfen an wie an jedem, den es nicht kennt (Kasten `library` in [[20-expressions]]). Die Delegates von `filter`, `fold` und `iterate` und `:init` eines Pools kennt es ([[64-collections]]). Kommen Deklarationen ins Modell, hält es an [[NR-47]] an, wo eine Deklaration, die der Host außerhalb eines Ticks auswertet, etwas liest, Zustand oder eine Wirkung hat, bis die Frage beantwortet ist. Den `:default` eines `Control` kennt es ([[PORT-29]]); wo er liest, Zustand hat oder wirkt, hält es an der Frage [[NR-73]] an, wer ihn auswertet.

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert. Wie in [[52-defop]] steht ein `defop` vor einem Ausdruck, der ihn aufruft, und der Treiber füllt seinen Körper. Im ersten Block sagt der `defop` `:pure` zu. So entsteht etwa `(defop f [(x Int)] -> Int :pure (prev x 1)) (f 1)` mit E-REIN-06 ([[PURE-19]]):

```small top
(defop f [(x Int)] -> Int :pure {})
(f {})
```

Den Körper füllt der Treiber nur aus den Mustern ohne Definition, ein Aufruf des `defop` entsteht darin also nie. Im zweiten Block ruft der Körper sich deshalb selbst auf, im zweiten Zweig eines `if` ([[PURE-25]]). So entstehen `(defop f [(x Int)] -> Int (if true 1 (f x))) (f 1)` mit dem Wert 1, `(defop f [(x Int)] -> Int (if (not true) 1 (f x))) (f 1)`, das an der Grenze der Tiefe anhält ([[PURE-30]]), und `(defop f [(x Int)] -> Int (if true (prev x 1) (f x))) (f 1)` mit E-REKURSION-01 ([[PURE-27]]). Die Programme dieses Blocks brauchen mindestens 5 Knoten; deshalb trägt er nach [[ADR-0061]] die Zahl 6, so viel, wie ein Block ohne Zahl erlaubt:

```small top 6
(defop f [(x Int)] -> Int (if {} {} (f x)))
(f {})
```
