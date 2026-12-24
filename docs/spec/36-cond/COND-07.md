---
type: rule
id: COND-07
title: "Stellen und Aufrufstellen"
status: decided
decisions:
  - "[[ADR-0135]]"
implementation: "`staircase` in [[36-cond]]; `side_by_side` in [[69-swap]]"
---
# COND-07 Stellen und Aufrufstellen

> Stellen und Aufrufstellen in einem `cond` sind die der Treppe, für die es steht.

S7 des Pakets ([[ADR-0135]], Punkt P5), [[REWRITE-02]] für `cond`. Die Stelle sagt dem Swap, welcher Zustand in der neuen Fassung wohin gehört ([[SWAP-08]]). Schreibt jemand während der Show eine Treppe in ein `cond` um, läuft jeder Zähler weiter, auch wenn zwei denselben Namen tragen:

```fuga clean value=1,102,1,2,103,2,3,104
(let [t (+ (prev t 0) 1)
      s (mod t 3)]
  (if (= s 1)
    (let [n (+ (prev n 0) 1)] n)
    (if (= s 2)
      (let [n (+ (prev n 101) 1)] n)
      (let [n (+ (prev n 0) 1)] n))))
;; === swap 4
(let [t (+ (prev t 0) 1)
      s (mod t 3)]
  (cond ((= s 1) (let [n (+ (prev n 0) 1)] n))
        ((= s 2) (let [n (+ (prev n 101) 1)] n))
        :else    (let [n (+ (prev n 0) 1)] n)))
```

Und nichts beginnt dabei neu ([[ENTER-13]]); Szene 2 zählt in Tick 3 weiter:

```fuga clean value=1,2,3,4
(let [szene 2]
  (if (= szene 1)
    10
    (if (= szene 2)
      (let [n (if (entered?) 1 (+ (prev n 0) 1))] n)
      30)))
;; === swap 3
(let [szene 2]
  (cond ((= szene 1) 10)
        ((= szene 2) (let [n (if (entered?) 1 (+ (prev n 0) 1))] n))
        :else        30))
```

Danach gilt [[COND-03]]. Geschieht das Umschreiben in einer Pause, die als erster Fall dasteht, beginnt Szene 2 nach ihr neu; in der Treppe wäre sie weitergelaufen. Hier dauert die Pause Tick 2 und 3:

```fuga clean value=1,10,10,1,2
(let [t (+ (prev t 0) 1)]
  (if (= (/ t 2) 1)
    10
    (if (< t 9)
      (let [n (if (entered?) 1 (+ (prev n 0) 1))] n)
      30)))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (cond ((= (/ t 2) 1) 10)
        ((< t 9)       (let [n (if (entered?) 1 (+ (prev n 0) 1))] n))
        :else          30))
```

Ebenso, wenn der Swap in ihrem letzten Tick geschieht:

```fuga clean value=1,10,10,1,2
(let [t (+ (prev t 0) 1)]
  (if (= (/ t 2) 1)
    10
    (if (< t 9)
      (let [n (if (entered?) 1 (+ (prev n 0) 1))] n)
      30)))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (cond ((= (/ t 2) 1) 10)
        ((< t 9)       (let [n (if (entered?) 1 (+ (prev n 0) 1))] n))
        :else          30))
```

Auch was ein `every-when` in einer Bedingung von den Eintritten weiß ([[ENTER-08]]), geht mit. Hat sein Körper den Eintritt schon gesehen, sieht er ihn nach dem Umschreiben nicht noch einmal:

```fuga clean value=1,1,1,2,2
(let [t (+ (prev t 0) 1)]
  (if (= t 9) 0
    (if (every-when (= t 4) (entered?)) 1 2)))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (cond ((= t 9)                         0)
        ((every-when (= t 4) (entered?)) 1)
        :else                            2))
```

Wartet er noch darauf, sieht er ihn beim nächsten Lauf wie in der Treppe. Hier trat der Zweig in Tick 3 wieder ein, und der Körper läuft in Tick 4:

```fuga clean value=1,0,1,1,1,2
(let [t (+ (prev t 0) 1)]
  (if (= t 2) 0
    (if (every-when (or (= t 4) (= t 6)) (entered?)) 1 2)))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (cond ((= t 2)                                      0)
        ((every-when (or (= t 4) (= t 6)) (entered?)) 1)
        :else                                         2))
```

Der Zweig, in dem das `cond` steht, tritt dabei auch nicht ein:

```fuga clean value=9,1,1,2,2
(let [t (+ (prev t 0) 1)]
  (if (< t 2) 9
    (if (= t 9) 0
      (if (every-when (= t 4) (entered?)) 1 2))))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (if (< t 2) 9
    (cond ((= t 9)                         0)
          ((every-when (= t 4) (entered?)) 1)
          :else                            2)))
```

Wird umgekehrt aus einem `cond` eine Treppe, laufen die Zähler und die Fälle ebenso weiter. Eine Bedingung nach der ersten liegt danach aber in einem Zweig, den es im `cond` nicht gab, und ein neuer Kontext tritt ein ([[ENTER-14]]):

```fuga clean value=2,3,4,5
(let [t (+ (prev t 0) 1)]
  (cond ((= t 9) 0)
        :else    (let [n (if (entered?) 2 (+ (prev n 0) 1))] n)))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (if (= t 9)
    0
    (let [n (if (entered?) 2 (+ (prev n 0) 1))] n)))
```

```fuga clean value=1,2,1,2
(let [t (+ (prev t 0) 1)]
  (cond ((= t 9)    0)
        ((entered?) 1)
        :else       2))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (if (= t 9) 0
    (if (entered?) 1 2)))
```

Kommt oben ein Fall dazu, rücken die Stellen darunter. Ein Zähler, dessen Name im Körper nur einmal vorkommt, läuft trotzdem weiter ([[SWAP-10]]):

```fuga clean value=1,2,3,4
(let [szene 2]
  (cond ((= szene 1) 10)
        :else        (let [n (+ (prev n 0) 1)] n)))
;; === swap 3
(let [szene 2]
  (cond ((= szene 3) 30)
        ((= szene 1) 10)
        :else        (let [n (+ (prev n 0) 1)] n)))
```

Steht `(entered?)` in einem Fall darunter, hat sein Bit in der neuen Fassung keine Stelle mehr, und das ist ein Verlust. Ohne `confirm` läuft die alte Fassung weiter, mit `confirm` beginnt der Fall neu:

```fuga clean value=1,2,3,4
(let [szene 2]
  (cond ((= szene 1) 10)
        :else        (let [n (if (entered?) 1 (+ (prev n 0) 1))] n)))
;; === swap 3
(let [szene 2]
  (cond ((= szene 3) 30)
        ((= szene 1) 10)
        :else        (let [n (if (entered?) 1 (+ (prev n 0) 1))] n)))
```

```fuga clean value=1,2,3,1
(let [szene 2]
  (cond ((= szene 1) 10)
        :else        (let [n (if (entered?) 1 (+ (prev n 0) 1))] n)))
;; === swap 3 confirm
(let [szene 2]
  (cond ((= szene 3) 30)
        ((= szene 1) 10)
        :else        (let [n (if (entered?) 1 (+ (prev n 0) 1))] n)))
```

Löscht ein Swap einen Fall ohne Zustand und ohne `(entered?)`, gilt er sofort ([[SWAP-34]]):

```fuga clean value=1,2,30,40
(let [t (+ (prev t 0) 1)]
  (cond (true  t)
        (false 2)
        :else  3))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (cond (true (* 10 t))
        :else 3))
```

Hält der Fall Zustand, braucht das eine Bestätigung wie bei einem Zweig eines `match`, auch wenn er nie drankam. Ebenso, wenn in einem Fall darunter Zustand steht, denn der rückt nach. In einer Treppe, die nie bis dorthin kam, bräuchte es keine:

```fuga clean value=1,2,3,4
(let [t (+ (prev t 0) 1)]
  (cond (true  t)
        (false (let [n (+ (prev n 0) 1)] n))
        :else  3))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (cond (true (* 10 t))
        :else 3))
```

```fuga clean value=1,2,30,40
(let [t (+ (prev t 0) 1)]
  (if true t
    (if false (let [n (+ (prev n 0) 1)] n)
      3)))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (if true (* 10 t)
    3))
```

Ein Zug aus `random` hängt an seiner Stelle ([[RAND-02]]); im `cond` ist es der der Treppe, auf das Bit:

```pycon
>>> run_ticks(read('(cond (false 0.5) ((< 1 2) (random 1.0)) :else (random 1.0))'), 1) == run_ticks(read('(if false 0.5 (if (< 1 2) (random 1.0) (random 1.0)))'), 1)
True
```
