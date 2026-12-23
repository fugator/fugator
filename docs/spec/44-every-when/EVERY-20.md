---
type: rule
id: EVERY-20
title: "Wann ein every-when-Körper geändert ist"
status: decided
decisions:
  - "[[ADR-0074]]"
implementation: "`changed` ([[69-swap]]) vergleicht den Code des Körpers in beiden Fassungen, mit dem Code jedes `defop` und jeder `fn`, die er mit Namen aufruft, auch über diese (`called`); was nur ein Eingang wie `x` rechnet oder ein Name, den er nur liest, zählt nicht"
---
# EVERY-20 Wann ein every-when-Körper geändert ist

> Ein `every-when`-Körper ist nach einem Swap geändert, wenn der Swap seinen Code ändert: ihn selbst, seine Literale oder etwas, das er aufruft.

Aus F5, Antwort A ([[ADR-0074]], Satz N57), nach kern 7 Nr. 14 und 20. F5, Zeile A: Der Swap ändert den Code von `x`, nicht den des Körpers; der Körper läuft in Tick 3 nicht:

```fuga clean value=10,10,10,10,25,25
(let [t (+ (prev t 0) 1)
      x (* 10 t)
      h (every-when (= t 5) x)]
  h)
;; === swap 2
(let [t (+ (prev t 0) 1)
      x (* t t)
      h (every-when (= t 5) x)]
  h)
```

Ruft der Körper einen Operator, dessen Code sich ändert, ist er geändert, und er läuft in Tick 3:

```fuga clean value=20,20,30,30,50,50
(defop doppelt [(x Int)] -> Int (* 2 x))
(let [t (+ (prev t 0) 1)
      h (every-when (= t 5) (doppelt (* 10 t)))]
  h)
;; === swap 2
(defop doppelt [(x Int)] -> Int (* 1 x))
(let [t (+ (prev t 0) 1)
      h (every-when (= t 5) (doppelt (* 10 t)))]
  h)
```

Auch wo der Körper ein `|>` ist, zählen die Aufrufe darin ([[DEFOP-31]]):

```fuga clean value=3,3,3,13,13,13
(defop f [(a Int)] -> Int (* 2 a))
(let [t (+ (prev t 0) 1)
      v (every-when (= t 1) (|> 1 (f) (+ 1)))]
  v)
;; === swap 3
(defop f [(a Int)] -> Int (* 12 a))
(let [t (+ (prev t 0) 1)
      v (every-when (= t 1) (|> 1 (f) (+ 1)))]
  v)
```

Ebenso eine `fn`, die er mit ihrem Namen aufruft:

```fuga clean value=2,2,9,9,15,15
(let [t (+ (prev t 0) 1)
      f (fn [y] (* 2 y))
      h (every-when (= t 5) (f t))]
  h)
;; === swap 2
(let [t (+ (prev t 0) 1)
      f (fn [y] (* 3 y))
      h (every-when (= t 5) (f t))]
  h)
```

Liest der Körper den Namen einer `fn` nur, ruft er sie nicht auf, und er läuft in Tick 3 nicht:

```fuga clean value=1,1,1,1,5,5
(let [t (+ (prev t 0) 1)
      f (fn [y] (mod y 2))
      h (every-when (= t 5) (let [g f] t))]
  h)
;; === swap 2
(let [t (+ (prev t 0) 1)
      f (fn [y] (mod y 3))
      h (every-when (= t 5) (let [g f] t))]
  h)
```
