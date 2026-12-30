---
type: rule
id: LAG-17
title: "Wann ein `wait` endet"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "`runs_out` in [[STEP-09]]"
---
# LAG-17 Wann ein `wait` endet

> Ein `wait` endet in dem ersten Tick, dem bis zu seinem Ende höchstens eine halbe Periode der Island fehlt.

Satz Z4 ([[ADR-0181]], Karte 2: „A: Wo sie ohne den Hänger wäre“). [[STEP-09]] sagt „höchstens ein halbes `tick-dt`“. Mit der ganzen Lücke endete ein `wait` bis zu einer Sekunde zu früh. Hier dauert er neun Ticks, und nach dem Hänger geht es mit Tick 7 weiter; dem fehlen zwei:

```fuga clean effects=-,-,-,1->p
(sequence (wait 0.15) (send 1 -> p))
;; @ 2 :stands 0.1
```

`:after`, `:timeout` und `stay … :for` folgen ihm ([[STATES-10]], [[STEP-13]], [[STEP-15]]):

```fuga clean value=1,1,1,2
(defenum Z (A) (B))
(match (states (A) ((A) (to (B) :after 0.15))) ((A) 1) ((B) 2))
;; @ 2 :stands 0.1
```

```fuga clean value=1,1,1,2
(sequence (stay 1 :for 0.15) (stay 2))
;; @ 2 :stands 0.1
```

Ohne Lücke ist beides dasselbe, solange die Periode nicht über `:max-dt` liegt. In einer Island mit 5 Hz dauert ein `stay` von 0,7 Sekunden drei Ticks und einen halben; dem Tick 3 fehlt genau eine halbe Periode:

```pycon
>>> island_values('(defisland a :tick 5 (sequence (stay 1 :for 0.7) (stay 2)))', 'a', 5)
[1, 1, 1, 2, 2]
```
