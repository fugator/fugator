---
type: rule
id: FAIL-07
title: "Eine Zelle ohne neuen Wert"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`kept_in` in [[20-expressions]]"
---
# FAIL-07 Eine Zelle ohne neuen Wert

> Eine Zelle, deren neuer Wert fehlt, behält den alten.

Satz S5g, aus Regel 6 in `ne-abschluss.md` 5.2b. In Tick 3 fehlt `z` der neue Wert; die Summe geht danach bei 2 weiter:

```fuga finding=W-HINWEIS-30@2 value=1,2,_,3,4
(let [t (+ (prev t 0) 1)
      z (+ (prev z 0) (if (= t 3) (raise "x") 1))]
  z)
```

Auch was ein `every-when` hält, ist eine Zelle. Scheitert ein Lauf, hat die Form in diesem Tick keinen Wert und danach wieder den von vorher. Hier läuft der Körper in Tick 1, 3 und 5, und in Tick 3 scheitert er:

```fuga finding=W-HINWEIS-30@2 value=1,1,_,1,5
(let [t (+ (prev t 0) 1)]
  (every-when (= (mod t 2) 1) (if (= t 3) (raise "x") t)))
```

Wer den Tick ohne Wert nicht will, setzt das `try` in den Körper:

```fuga clean value=1,1,0,0,5
(let [t (+ (prev t 0) 1)]
  (every-when (= (mod t 2) 1) (try (if (= t 3) (raise "x") t) :else 0)))
```

Ein `fold` über Events, dessen Schritt scheitert, hat keinen Wert ([[COLL-35]]); die Events dieses Ticks sind für ihn verloren, und der alte Stand bleibt. Wer nur das eine Event verlieren will, fängt im Schritt. In Tick 2 kommt eine Zwei, an der der Schritt scheitert:

```fuga finding=W-HINWEIS-30@3 value=0,1,1,4,8
(defisland a :tick 60 :out [(e (Events Int))]
  (let [t (+ (prev t 0) 1)] (send t -> e)))
(let [s (fold (prev s 0) (port a e)
          (fn [s x]
            (+ s (if (= x 2) (raise "x") x))))]
  (try s :hold 0))
```

```fuga clean value=0,1,1,4,8
(defisland a :tick 60 :out [(e (Events Int))]
  (let [t (+ (prev t 0) 1)] (send t -> e)))
(let [s (fold (prev s 0) (port a e)
          (fn [s x]
            (try (+ s (if (= x 2) (raise "x") x)) :else s)))]
  s)
```
