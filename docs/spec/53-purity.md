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

## Namen im Operator

![[PURE-14]]

## Funktions- und Typargumente

![[PURE-15]]

## Wo Reinheit verlangt ist

`kern.md` 9.1 zählt die Stellen auf. Die Regeln für den Startwert eines `prev` stehen in [[40-state]], die für einen `fn` in [[50-fn]], die für `:pure`, umgebungsfreie Stellen und Rekursion weiter unten. Hier stehen die übrigen Stellen und was über einen Aufruf gilt.

![[PURE-35]]

![[PURE-13]]

![[NR-47]]

![[PURE-58]]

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

Wie [[TICK-01]] einen Tick rechnet, sieht das Programm nur über seine Definitionen; ob ein Aufruf in einem Kreis liegt, sagt erst das ganze Programm. Jeder Tick legt es deshalb unter einen Namen, den kein Wort tragen kann ([[READ-01]]).

```python
PROGRAM = '{program}'         # no word carries a curly bracket (READ-01)


def keep_program(trees, env):
    env.values[PROGRAM] = trees


DEFINED.append(keep_program)
```

![[PURE-30]]

![[PURE-31]]

![[PURE-59]]

![[PURE-32]]

![[PURE-48]]

## Was das Modell noch nicht enthält

> [!missing] depth
> Die Grenze der Tiefe liegt bei 1000 Aufrufen, wenn die Island nichts anderes sagt ([[PURE-59]]). So tief rechnet das Modell nicht: Für jeden Aufruf baut es den Körper unter dessen Ort noch einmal auf ([[DEFOP-03]]), und für tausend ineinander reicht Pythons Stapel nicht. Es rechnet zwanzig Aufrufe ineinander und hält beim einundzwanzigsten Aufruf eines Operators an, der in einem Kreis liegt ([[PURE-30]], [[PURE-31]]). Bis zur Grenze ist der Wert trotzdem bestimmt, und darüber scheitert der Aufruf ([[PURE-29]]). Wie das Wort heißt, mit dem die Island die Zahl ändert, kommt mit den anderen Grenzen; bis dahin hat es keine Schreibweise ([[ADR-0042]], Folgen). Ein Operator, der sich ohne Ende selbst aufruft, und zwei, die einander aufrufen, erreichen die Grenze immer:

```fuga clean open=depth
(defop f [(x Int)] -> Int (f x))
(f 1)
```

```fuga clean open=depth
(defop ping [(n Int)] -> Int (if (< n 1) 0 (pong (- n 1))))
(defop pong [(n Int)] -> Int (ping (+ n 1)))
(ping 3)
```

> [!missing] pure-places
> Stellen, an denen Reinheit oder Umgebungsfreiheit verlangt ist und die das Modell nicht kennt: Slots von `draw` ([[PURE-11]]), Ausdrücke und Delegates in Deklarationen ([[PURE-13]]), `Migrate`, `:else` an Feldern und Delegates von `Test … :expect` ([[PURE-21]]); `:else` an `Stored` kennt es ([[65-stored]]). Bis sie im Modell sind, hält es an ihren Köpfen an wie an jedem, den es nicht kennt (Kasten `library` in [[20-expressions]]). Die Delegates von `filter`, `fold` und `iterate` und `:init` eines Pools kennt es ([[64-collections]]). Kommen Deklarationen ins Modell, meldet der Prüfer mit `E-FREI-01`, wo eine Deklaration, die der Host außerhalb eines Ticks auswertet, etwas liest, Zustand oder eine Wirkung hat ([[PURE-58]]); am `:else` eines `Stored` tut er das schon ([[65-stored]]). Den `:default`, die Grenzen und `:slew` eines `Control` kennt es ([[PORT-29]]); sie wertet der Host aus, und dort meldet der Prüfer `E-FREI-01` ([[PORT-37]] bis [[PORT-39]]).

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
