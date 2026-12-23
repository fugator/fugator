---
type: rule
id: BYPASS-06
title: "`(entered?)` über einen Swap"
status: decided
decisions:
  - "[[ADR-0132]]"
implementation: "`(entered?)` liest durch den Zweig hindurch ([[BYPASS-09]]); `in_hull` in [[69-swap]]"
---
# BYPASS-06 `(entered?)` über einen Swap

> Legt ein Swap ein `bypass` um einen Ausdruck, übernimmt dessen Zweig das Bit für `(entered?)` vom Kontext darum; entfernt einer es, ist dieses Bit kein Verlust.

Satz S6 ([[ADR-0132]]), eine Ausnahme von [[ENTER-14]] („Neuer Kontext: Eintritt.“) und [[SWAP-12]]. Der Zweig, in dem der Aufruf jetzt steht, ist ein neuer Kontext; der Aufruf darin lief aber schon. Ein `bypass` mit `false`, das der Swap um ihn legt, ändert deshalb nichts. `frisch` beginnt bei jedem Eintritt neu, und hier tritt nichts ein:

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

Entfernt ein Swap das `bypass`, liest `(entered?)` wieder den Kontext darum. Das Bit des Zweigs verschwindet, und der Swap braucht dafür keine Bestätigung ([[SWAP-14]]):

```fuga clean value=true,false,false,false
(bypass false (= true (entered?)))
;; === swap 2
(= true (entered?))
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

Hier fehlt der Zweig des `if` in Tick 2 und tritt in Tick 3 wieder ein. Den Eintritt sieht der Körper in Tick 4, noch im `bypass`. Der Swap danach entfernt es, und in Tick 6 sieht der Körper ihn nicht noch einmal:

```fuga clean value=100,0,100,100,100,6
(let [t (+ (prev t 0) 1)]
  (if (= t 2) 0 (bypass false (+ 0 (every-when (= (mod t 2) 0) (if (entered?) 100 t))))))
;; === swap 4
(let [t (+ (prev t 0) 1)]
  (if (= t 2) 0 (+ 0 (every-when (= (mod t 2) 0) (if (entered?) 100 t)))))
```

## Modell

Der Zweig eines `bypass`, das ein Swap um einen Ausdruck legt, hat noch kein Bit, und ohne eines liest `(entered?)` durch ihn hindurch den Kontext darum ([[BYPASS-09]]). Entfernt ein Swap das `bypass`, findet das Bit keinen Platz; `in_hull` in [[69-swap]] nimmt es von den Verlusten aus.
