---
type: rule
id: STATES-17
title: "Was hinter einer Zeile rechnet"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`Tick.ask` in [[94-states]]"
---
# STATES-17 Was hinter einer Zeile rechnet

> Was hinter `:when` und `:after` einer Zeile ohne `:on` steht, rechnet in jedem Tick, in dem das Muster der Gruppe passt.

Der erste Teil von S15 des Pakets ([[ADR-0145]], P5, R8). Welcher Zustand in dem Tick eines Wechsels zählt, sagt [[STATES-30]]. Er rechnet also schon in dem Tick, in dem der Zustand beginnt, auch wenn dort noch keine Zeile zutrifft. Eine Kante wie `rising` sieht darum, was seit dem Beginn geschieht: In Tick 1 ist `c` falsch, in Tick 2 wahr:

```fuga clean value=1,2,3
(defenum Z (A) (B) (C))
(let [n (+ (prev n -1) 1)
      c (> n 1)]
  (match (states (A) ((A) (to (B) :when (= n 1))) ((B) (to (C) :when (rising c))))
    ((A) 1) ((B) 2) ((C) 3)))
```

Und er rechnet, auch wenn schon eine Zeile davor zutrifft. In Tick 1 sieht `rising` in der zweiten Zeile, dass `c` wahr wird; in Tick 2 ist keine Kante mehr:

```fuga clean value=1,1,1,1
(defenum Z (A) (B))
(let [n (+ (prev n -1) 1)
      c (> n 0)
      z (states (A) (_ (to (A) :after 0.0 :when (= n 1)) (to (B) :when (rising c))))]
  (match z ((A) 1) ((B) 2)))
```

Passt das Muster nicht, rechnet er nicht. In Tick 1 wechselt der Zustand, und beide Gruppen rechnen; ihre Wirkungen folgen dem Text ([[EFFECT-14]]):

```fuga clean value=(),(),(),() effects=0->p,11->p;1->p,12->p,13->p
(defenum Z (A) (B))
(let [n (+ (prev n -1) 1)
      z (states (A)
          ((B) (to (A) :when (do (send (+ n 10) -> p) false)))
          ((A) (to (B) :when (do (send n -> p) (= n 1)))))]
  (nothing))
```
