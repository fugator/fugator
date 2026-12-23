---
type: rule
id: SWAP-09
title: "Der Zweig in der Stelle"
status: decided
decisions:
  - "[[ADR-0074]]"
source: "Schritt 4"
implementation: "`walk` ([[69-swap]]) gibt jedem Knoten die Zweige zu ihm: den Zweig eines `if` oder `when` mit seiner Position, den eines `match` mit seinem Fall (`branch_label` in [[69-swap]]); `stelle` setzt die Stelle daraus, aus der äußersten Bindung und dem Namen zusammen"
---
# SWAP-09 Der Zweig in der Stelle

> Die Stelle enthält den Zweig immer; der Zweig eines `match` ist sein Fall, nicht seine Position.

Aus Schritt 4, Satz 2 ([[ADR-0074]], Satz N40). Z7, *Zweig eines `match`*: Im Fall `Hell` zählt `h`, im Fall `Dunkel` `d`; Fassung B vertauscht die Zweige, und beide zählen weiter, wo sie standen:

```fuga clean value=10,1,20,2,30,3
(defenum Licht (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< (mod t 2) 1) (Hell) (Dunkel))]
  (match l
    ((Hell) (let [h (+ (prev h 0) 1)] h))
    ((Dunkel) (let [d (+ (prev d 0) 10)] d))))
;; === swap 4
(defenum Licht (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< (mod t 2) 1) (Hell) (Dunkel))]
  (match l
    ((Dunkel) (let [d (+ (prev d 0) 10)] d))
    ((Hell) (let [h (+ (prev h 0) 1)] h))))
```

Ein Zweig, dessen Muster geschachtelt oder ein Name ist, hat keinen Fall, der ihn allein nennt; dann nennt ihn sein ganzes Muster ([[SWAP-21]]), und `n` zählt in Zweierschritten weiter:

```fuga clean value=1,2,4,6
(defenum Befehl (Leeren) (Weg (id Int)))
(defenum Eingang (Stift (x Float)) (Kommando Befehl))
(match (Kommando (Leeren))
  ((Kommando (Leeren)) (let [n (+ (prev n 0) 1)] n))
  (_ 0))
;; === swap 2
(defenum Befehl (Leeren) (Weg (id Int)))
(defenum Eingang (Stift (x Float)) (Kommando Befehl))
(match (Kommando (Leeren))
  ((Kommando (Leeren)) (let [n (+ (prev n 0) 2)] n))
  (_ 0))
```

Auch ein Zweig, der ein `|>` ist, findet sein Bit wieder ([[DEFOP-31]]), und es bleibt, wenn der Swap einen Zweig als `|>` schreibt:

```fuga clean value=2,2,2,3,3,3
(if true (|> 1 (+ 1)) 0)
;; === swap 3
(if true (|> 1 (+ 2)) 0)
```

```fuga clean value=5,1,1,1
(if true (+ (if (entered?) 5 1) 0) 0)
;; === swap 2
(if true (|> (if (entered?) 5 1) (+ 0)) 0)
```

Ebenso, wo er schon in Fassung A ein `|>` ist; der Zweig tritt nach dem Swap nicht noch einmal ein:

```fuga clean value=5,1,10,10
(if true (|> (if (entered?) 5 1) (+ 0)) 0)
;; === swap 2
(* 10 (if true (|> (if (entered?) 5 1) (+ 0)) 0))
```

Zwei Zweige an derselben Stelle, etwa die Zweige zweier `if` nebeneinander, unterscheidet die Stelle nicht; das Bit jedes Zweigs ist eine Zelle ([[ENTER-12]]), und jedes folgt seinem `if`, das [[SWAP-19]] zuordnet ([[SWAP-20]]):

```fuga clean value=4,5,6,7
(let [t (+ (prev t 0) 1)]
  (+ (if (< t 2) 1 2) (if (< t 3) 3 4)))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (+ (if (< t 2) 1 2) (if (< t 3) 3 5)))
```

Fehlt in Fassung B eines der beiden `if`, hat sein Bit dort keinen Platz. Weil in ihm weder Zustand noch `(entered?)` steht, ist das kein Verlust, und der Swap gilt ohne `confirm` ([[SWAP-34]]); hier gibt Fassung B dieselben Werte wie A:

```fuga clean value=4,5,6,6
(let [t (+ (prev t 0) 1)]
  (+ (if (< t 2) 1 2) (if (< t 3) 3 4)))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (+ (if (< t 2) 1 2) 4))
```

Kommt in Fassung B eines dazu, tritt sein Zweig neu ein ([[ENTER-14]]), und das andere hält sein Bit:

```fuga clean value=5,6,6,6
(let [t (+ (prev t 0) 1)]
  (+ (if (< t 2) 1 2) 4))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (+ (if (< t 2) 1 2) (if (< t 3) 3 4)))
```

Der Zweig eines `if` ist seine Position. Tauschen zwei Zweige mit einer Zelle desselben Namens ihren Code, bleibt jede Zelle an ihrer Position: `x` im ersten Zweig hält 3 und zählt mit dem Code, der jetzt dort steht:

```fuga clean value=1,2,3,13,23,33
(let [t (+ (prev t 0) 1)]
  (if (< 0 t) (let [x (+ (prev x 0) 1)] x) (let [x (+ (prev x 0) 10)] x)))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (< 0 t) (let [x (+ (prev x 0) 10)] x) (let [x (+ (prev x 0) 1)] x)))
```
