---
type: rule
id: SWAP-57
title: "Ein is beim Swap"
status: proposed
decisions:
  - "[[ADR-0164]]"
implementation: "`side_of` in [[69-swap]] lässt ein `is` stehen, wie es geschrieben ist"
---
# SWAP-57 Ein is beim Swap

> Ein Swap nimmt ein `is` so, wie es dasteht, und nicht als das `match`, für das es steht.

Der Satz aus [[ADR-0164]]; er beantwortet [[NR-209]]. `(is x F)` ist nach [[LIB-56]] ein `match` mit zwei Zweigen, und [[REWRITE-02]] nennt es nicht unter den Umschreibungen, an deren Baum der Swap seine Stellen bildet. Welcher Zweig lief, merkt sich ein `is` deshalb nicht: In ihm kann niemand danach fragen, denn seine Zweige sind `true` und `false`. Eine Fassung mit dem `match` statt des `is` ist darum für einen Swap keine gleichbedeutende ([[ZS-26]]).

Den Fall darf man also in jedem Swap ändern, auch wo das, wonach das `is` fragt, selbst Zustand hat. `ablauf` zählt weiter, und nach dem dritten Tick leuchtet der Node im Intro statt im Drop:

```fuga clean value=0.0,1.0,1.0,1.0,1.0,0.0,0.0
(defenum Szene (Intro) (Drop))
(defop ablauf [] -> Szene
  (let [n (+ (prev n 0) 1)]
    (if (< (mod n 4) 2) (Intro) (Drop))))
(if (is (ablauf) Drop) 1.0 0.0)
;; === swap 3
(defenum Szene (Intro) (Drop))
(defop ablauf [] -> Szene
  (let [n (+ (prev n 0) 1)]
    (if (< (mod n 4) 2) (Intro) (Drop))))
(if (is (ablauf) Intro) 1.0 0.0)
```

An einem `match` hängt an jedem Zweig sein Bit ([[SWAP-09]]). Mit dem Zweig `(Drop)` ginge es verloren, und weil in dem `match` Zustand steht, wird der Swap abgelehnt ([[SWAP-14]], [[SWAP-34]]); der Node leuchtet weiter im Drop:

```fuga clean value=0.0,1.0,1.0,0.0,0.0,1.0,1.0
(defenum Szene (Intro) (Drop))
(defop ablauf [] -> Szene
  (let [n (+ (prev n 0) 1)]
    (if (< (mod n 4) 2) (Intro) (Drop))))
(if (match (ablauf) ((Drop) true) (_ false)) 1.0 0.0)
;; === swap 3
(defenum Szene (Intro) (Drop))
(defop ablauf [] -> Szene
  (let [n (+ (prev n 0) 1)]
    (if (< (mod n 4) 2) (Intro) (Drop))))
(if (match (ablauf) ((Intro) true) (_ false)) 1.0 0.0)
```

Darum lehnt der Swap auch ab, wenn aus dem `match` das `is` wird, das für dieses `match` steht: Das `is` übernimmt die Bits nicht. Der Node leuchtet weiter mit 1.0 statt mit 0.5:

```fuga clean value=0.0,1.0,1.0,0.0,0.0,1.0,1.0
(defenum Szene (Intro) (Drop))
(defop ablauf [] -> Szene
  (let [n (+ (prev n 0) 1)]
    (if (< (mod n 4) 2) (Intro) (Drop))))
(if (match (ablauf) ((Drop) true) (_ false)) 1.0 0.0)
;; === swap 3
(defenum Szene (Intro) (Drop))
(defop ablauf [] -> Szene
  (let [n (+ (prev n 0) 1)]
    (if (< (mod n 4) 2) (Intro) (Drop))))
(if (is (ablauf) Drop) 0.5 0.0)
```

Wird umgekehrt aus einem `is` ein `match`, sind dessen Zweige neu, und ein `(entered?)` in dem, der läuft, ist einmal wahr ([[ENTER-14]]):

```fuga clean value=true,true,true,true,false,false
(defenum Szene (Intro) (Drop))
(is (Intro) Intro)
;; === swap 3
(defenum Szene (Intro) (Drop))
(match (Intro) ((Intro) (entered?)) (_ false))
```

Steht das gleiche `match` schon dahinter, kann der Swap die beiden nicht unterscheiden, und das erste nimmt die Bits ([[SWAP-19]]). Neu ist dann das zweite, das niemand angefasst hat:

```fuga clean value=[true|true],[true|false],[true|false],[false|true],[false|false]
(defenum Szene (Intro) (Drop))
[(is (Intro) Intro) (match (Intro) ((Intro) (entered?)) (_ false))]
;; === swap 3
(defenum Szene (Intro) (Drop))
[(match (Intro) ((Intro) (entered?)) (_ false)) (match (Intro) ((Intro) (entered?)) (_ false))]
```

Vergleicht der Swap Text, ist der eines `is` ein anderer als der des `match`. Das `every-when` läuft nach dem Swap einmal ([[EVERY-16]]):

```fuga clean value=1,1,1,4,4
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (if (is (Intro) Intro) t 0)))
;; === swap 3
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1)]
  (every-when (= t 1) (if (match (Intro) ((Intro) true) (_ false)) t 0)))
```

Bekommt der Fall einen Teil in seiner Nutzlast dazu, stünde in dem `match` ein `_` mehr. Das `is` steht noch genauso da, und das `every-when` hält seinen Wert:

```fuga clean value=1,1,1,1,1
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1) s (Intro)]
  (every-when (= t 1) (if (is s Intro) t 0)))
;; === swap 3
(defenum Szene (Intro Int) (Drop))
(let [t (+ (prev t 0) 1) s (Intro 7)]
  (every-when (= t 1) (if (is s Intro) t 0)))
```

Steht in dem Körper Zustand oder ein `send`, wartet er auf seine Bedingung ([[EVERY-18]]), und das `is` fragt erst beim nächsten Lauf, hier in Tick 6, nach dem neuen Fall:

```fuga clean value=0,0,0,0,0,2,2
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1)]
  (every-when (= (mod t 5) 1) (let [c (+ (prev c 0) 1)] (if (is (Drop) Intro) c 0))))
;; === swap 3
(defenum Szene (Intro) (Drop))
(let [t (+ (prev t 0) 1)]
  (every-when (= (mod t 5) 1) (let [c (+ (prev c 0) 1)] (if (is (Drop) Drop) c 0))))
```
