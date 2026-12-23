---
type: rule
id: BYPASS-06
title: "`(entered?)` über einen Swap"
status: decided
decisions:
  - "[[ADR-0132]]"
implementation: "`(entered?)` liest durch den Zweig hindurch ([[BYPASS-09]]); `outermost` in [[69-swap]]"
---
# BYPASS-06 `(entered?)` über einen Swap

> Legt ein Swap ein `bypass` um einen Ausdruck, übernimmt dessen Zweig das Bit für `(entered?)` vom Kontext darum.

Satz S6 ([[ADR-0132]]), eine Ausnahme von [[ENTER-14]] („Neuer Kontext: Eintritt.“). Was beim Entfernen gilt, sagt [[BYPASS-10]]. Der Zweig, in dem der Aufruf jetzt steht, ist ein neuer Kontext; der Aufruf darin lief aber schon. Ein `bypass` mit `false`, das der Swap um ihn legt, ändert deshalb nichts. `frisch` beginnt bei jedem Eintritt neu, und hier tritt nichts ein:

```fuga clean value=8.0,4.0,2.0,1.0,0.5
(defop frisch [(x Float)] -> Float
  (reset-when (entered?)
    (let [s (max x (* 0.5 (prev s 0.0)))] s)))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (frisch ton))
;; === swap 2
(defop frisch [(x Float)] -> Float
  (reset-when (entered?)
    (let [s (max x (* 0.5 (prev s 0.0)))] s)))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (bypass false (frisch ton)))
```

Mit dem `if`, für das es steht, wäre es ein Eintritt, und der Zustand hätte eine andere Stelle:

```fuga clean value=8.0,4.0,0.0,0.0,0.0
(defop frisch [(x Float)] -> Float
  (reset-when (entered?)
    (let [s (max x (* 0.5 (prev s 0.0)))] s)))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (frisch ton))
;; === swap 2 confirm
(defop frisch [(x Float)] -> Float
  (reset-when (entered?)
    (let [s (max x (* 0.5 (prev s 0.0)))] s)))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (let [x ton] (if false x (frisch x))))
```

Schaltet man wieder ein, was überbrückt war, tritt der Zweig ein, weil er dazwischen nicht lief ([[ENTER-01]]):

```fuga clean value=8.0,4.0,0.0,0.0,0.0,0.0
(defop frisch [(x Float)] -> Float
  (reset-when (entered?)
    (let [s (max x (* 0.5 (prev s 0.0)))] s)))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (frisch ton))
;; === swap 2
(defop frisch [(x Float)] -> Float
  (reset-when (entered?)
    (let [s (max x (* 0.5 (prev s 0.0)))] s)))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (bypass true (frisch ton)))
;; === swap 4
(defop frisch [(x Float)] -> Float
  (reset-when (entered?)
    (let [s (max x (* 0.5 (prev s 0.0)))] s)))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (bypass false (frisch ton)))
```

Ob ein `bypass` neu ist, entscheidet der Aufruf, um den es steht, und den ordnet der Swap zu wie eine Instanz ([[SWAP-04]], [[SWAP-05]]). Hier war in der Kette `(+ 1.0)` überbrückt, und der Swap legt das `bypass` um `frisch`. Es ist dort neu, und nichts tritt ein:

```fuga clean value=8.0,4.0,3.0,2.0,1.5
(defop frisch [(x Float)] -> Float
  (reset-when (entered?)
    (let [s (max x (* 0.5 (prev s 0.0)))] s)))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (|> (frisch ton) (bypass true (+ 1.0))))
;; === swap 2
(defop frisch [(x Float)] -> Float
  (reset-when (entered?)
    (let [s (max x (* 0.5 (prev s 0.0)))] s)))
(let [t (+ (prev t 0) 1)
      ton (if (= t 1) 8.0 0.0)]
  (|> ton (bypass false (frisch)) (+ 1.0)))
```

Ebenso neben einem gleichen Aufruf, der schon überbrückt ist. Der erste bekommt ein `bypass` mit `false`, und nichts tritt ein; schaltet der Swap dabei den zweiten ein, tritt nur der ein ([[BYPASS-09]]):

```fuga clean value=1,0,0,0
(+ (+ 0 (if (entered?) 1 0)) (bypass true (+ 0 (if (entered?) 1 0))))
;; === swap 2
(+ (bypass false (+ 0 (if (entered?) 1 0))) (bypass true (+ 0 (if (entered?) 1 0))))
```

```fuga clean value=1,0,1,0
(+ (+ 0 (if (entered?) 1 0)) (bypass true (+ 0 (if (entered?) 1 0))))
;; === swap 2
(+ (bypass true (+ 0 (if (entered?) 1 0))) (bypass false (+ 0 (if (entered?) 1 0))))
```

Stehen mehrere `bypass` um einen Aufruf, zählt, ob eines ihn überbrückt hat. Hier fällt das innere weg, das es tat, und der Aufruf tritt ein:

```fuga clean value=0,0,1,0
(bypass false (bypass true (+ 0 (if (entered?) 1 0))))
;; === swap 2
(bypass false (+ 0 (if (entered?) 1 0)))
```

Dasselbe gilt für ein `(entered?)` im Körper eines `every-when`, der den Eintritt bis zu seinem nächsten Lauf behält ([[ENTER-08]]). Der Körper läuft hier in Tick 1, mit dem Eintritt, und dann in Tick 4 ohne einen, auch wenn der Swap nach Tick 2 das `bypass` um ihn legt:

```fuga clean value=100,100,100,4,4
(let [t (+ (prev t 0) 1)]
  (bypass false (+ 0 (every-when (= t 4) (if (entered?) 100 t)))))
```

```fuga clean value=100,100,100,4,4
(let [t (+ (prev t 0) 1)]
  (if (< 0 t) (+ 0 (every-when (= t 4) (if (entered?) 100 t))) 0))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (if (< 0 t) (bypass false (+ 0 (every-when (= t 4) (if (entered?) 100 t)))) 0))
```

Stehen zwei `bypass` um den Aufruf, bleibt über den Swap auch der Eintritt, den der Körper noch nicht gesehen hat. Hier war der Aufruf in Tick 2 vom inneren und in Tick 4 vom äußeren überbrückt; der Swap nach Tick 5 lässt nur eines stehen, und der Körper sieht den Eintritt aus Tick 5 in Tick 6:

```fuga clean value=100,0,100,0,100,100
(let [t (+ (prev t 0) 1)]
  (bypass (= t 4) (bypass (= t 2) (+ 0 (every-when (or (= t 3) (= t 6)) (if (entered?) 100 t))))))
;; === swap 5
(let [t (+ (prev t 0) 1)]
  (bypass false (+ 0 (every-when (or (= t 3) (= t 6)) (if (entered?) 100 t)))))
```

## Modell

Der Zweig eines `bypass`, das ein Swap um einen Ausdruck legt, hat noch kein Bit, und ohne eines liest `(entered?)` durch ihn hindurch den Kontext darum ([[BYPASS-09]]). Hatte der Aufruf in Fassung A schon ein `bypass`, geht dessen Bit an das äußerste um denselben Aufruf in Fassung B (`outermost` in [[69-swap]]).
