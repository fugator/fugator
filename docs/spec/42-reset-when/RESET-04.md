---
type: rule
id: RESET-04
title: "prev auf einen Namen außerhalb"
status: proposed
decisions:
  - "[[ADR-0028]]"
implementation: "eval_reset_when in RESET-02 lässt im Tick mit c wahr nur die Zellen weg, deren Ort im Körper liegt"
---
# RESET-04 `prev` auf einen Namen außerhalb

> Ein `prev` auf einen Namen, der außerhalb des Körpers eines `reset-when` gebunden ist, ist kein Zustand im Körper.

Die Zelle eines Namens gehört dem Ort, an dem er gebunden ist ([[PREV-02]]). Liegt der außerhalb des Körpers, erreicht sie der Neubeginn nach [[RESET-02]] nicht, und das `prev` liest auch im Tick mit `c` wahr ihren vorigen Wert. Dieser Zähler läuft weiter, obwohl im dritten Tick neu begonnen wird:

```fuga clean value=1,2,3,4
(let [t (+ (prev t 0) 1)
      n (reset-when (= t 3) (+ (prev n 0) 1))]
  n)
```

Ebenso, wenn `c` in jedem Tick wahr ist:

```fuga clean value=1,2,3
(let [n (reset-when true (+ (prev n 0) 1))]
  n)
```

Das gilt für jeden Leser im Körper, auch für einen in einem `let` darin. Im zweiten Tick liest `(prev t 0)` hier 1, den vorigen Wert, nicht den Startwert 0:

```fuga clean value=0,1,2
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 2)
    (let [m (prev t 0)] m)))
```

Außerhalb heißt: außerhalb des Körpers dieses `reset-when`. Hier ist `n` im Körper des äußeren gebunden und außerhalb des Körpers des inneren. Der innere löst im zweiten Tick aus und erreicht die Zelle nicht, der äußere im dritten schon:

```fuga clean value=1,2,1,2
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3)
    (let [n (reset-when (= t 2) (+ (prev n 0) 1))]
      n)))
```

Ist der Name im Körper gebunden, ist seine Zelle Zustand im Körper und beginnt neu ([[RESET-02]]). So schreibt man einen Zähler, der neu beginnen soll:

```fuga clean value=1,2,1,2
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3)
    (let [n (+ (prev n 0) 1)] n)))
```

Ein `prev` ohne Namen blickt auf keinen Namen; seine Zelle gehört dem Ort des `prev` (kern 4.1 Nr. 2), hier im Körper, und beginnt neu:

```fuga finding=W-ZUSTAND-03@3 value=0,10,0,30
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3)
    (prev (* t 10) 0)))
```
