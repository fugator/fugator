---
type: rule
id: FAIL-03
title: "Fehlt ein Argument, pausiert der Operator"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`call_defop` in [[52-defop]]"
---
# FAIL-03 Fehlt ein Argument, pausiert der Operator

> Fehlt einem Operator in einem Tick ein Argument, läuft seine Instanz in diesem Tick nicht, und ihre Zellen behalten ihren Wert: Pause wie in einem inaktiven Zweig (E14), die Zeit steht dort.

Satz S5c, Regel 2 in `ne-abschluss.md` 5.2b; das „Fehlt eines“ dort meint die Argumente des Operators. In Tick 3 fehlt `z` sein Argument. Der Zähler darin steht, und in Tick 4 geht er bei 3 weiter:

```fuga finding=W-HINWEIS-30@3 value=1,2,_,3,4
(defop z [(x Int)] -> Int (let [n (+ (prev n 0) 1)] (+ (* 10 x) n)))
(let [t (+ (prev t 0) 1)]
  (z (if (= t 3) (raise "x") 0)))
```

Auch die Zeit steht in ihm, wie in einem Zweig, der nicht läuft. Eine Uhr, die `tick-dt` zusammenzählt, zählt den Tick ohne Argument nicht mit:

```fuga finding=W-HINWEIS-30@3 value=1,2,_,3,4
(defop uhr [(x Int)] -> Int (let [n (+ (prev n 0) (round-int (* 60.0 (seconds tick-dt))))] (+ x n)))
(let [t (+ (prev t 0) 1)]
  (uhr (if (= t 3) (raise "x") 0)))
```

`(entered?)` in einem Operator gehört zu dem Zweig, in dem er aufgerufen wird ([[ENTER-02]]). Fehlt im Tick des Eintritts ein Argument, läuft der Operator erst danach zum ersten Mal, und der Eintritt ist vorbei (W3 in [[ADR-0125]]). Hier beginnt der Zweig in Tick 2, und dort fehlt die Farbe:

```fuga clean value=-1,_,3,4
(defop blende [(farbe Int)] -> Int (if (entered?) 0 farbe))
(let [t (+ (prev t 0) 1) an (< 1 t)]
  (if an (blende (if (= t 2) (raise "x") t)) -1))
```

Ebenso auf oberster Ebene, die im ersten Tick eintritt ([[ENTER-03]]):

```fuga clean value=_,2,3
(defop blende [(farbe Int)] -> Int (if (entered?) 0 farbe))
(let [t (+ (prev t 0) 1)]
  (blende (if (= t 1) (raise "x") t)))
```

Was in einem Aufruf hinter einem Argument ohne Wert steht, läuft trotzdem ([[FAIL-04]]); der Zähler rechts hat im dritten Tick schon 3:

```fuga clean value=_,_,3
(let [t (+ (prev t 0) 1)]
  (+ (if (< t 3) (raise "x") 0)
     (let [k (+ (prev k 0) 1)] k)))
```
