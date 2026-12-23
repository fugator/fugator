---
type: rule
id: EVERY-23
title: "`:phase` an `pulse-every`"
status: decided
decisions:
  - "[[ADR-0113]]"
implementation: "`eval_pulse_every` in [[EVERY-14]]"
---
# EVERY-23 `:phase` an `pulse-every`

> `(pulse-every n :phase k)` ist wahr, wenn die Zahl der Aktivierungen seines Kontexts weniger 1 und weniger k durch n teilbar ist.

Satz N34 zu P6 ([[ADR-0113]]). `:phase` verschiebt die Pulse um k Aktivierungen; ohne die Angabe ist k 0 ([[EVERY-14]]):

```fuga clean value=true,false,false,true,false,false
(pulse-every 3 :phase 0)
```

```fuga clean value=false,true,false,false,true,false
(pulse-every 3 :phase 1)
```

```fuga clean value=false,false,true,false,false,true
(pulse-every 3 :phase 2)
```

Es zählt nur der Rest von k durch n: `:phase 4` ist hier wie `:phase 1`, und es gibt keine Wartezeit am Anfang.

```fuga clean value=false,true,false,false,true,false
(pulse-every 3 :phase 4)
```

So wechseln sich zwei teure Teile ab:

```fuga clean value=[1|0],[1|2],[3|2],[3|4]
(let [t (+ (prev t 0) 1)]
  [(every-when (pulse-every 2) t)
   (hold-when (pulse-every 2 :phase 1) t :init 0)])
```

Der Körper eines `every-when` läuft beim ersten Mal in jedem Fall ([[EVERY-05]]), auch wenn der Puls noch nicht da ist:

```fuga clean value=1,2,2,4,4,6
(let [t (+ (prev t 0) 1)]
  (every-when (pulse-every 2 :phase 1) t))
```

Eine Pause zählt auch hier nicht mit. Der Zweig läuft in den Ticks 1, 3 und 4, und die zweite Aktivierung ist Tick 3:

```fuga clean value=false,false,true,false
(let [t (+ (prev t 0) 1)]
  (if (= t 2) false (pulse-every 2 :phase 1)))
```

Das Modell rechnet es in `eval_pulse_every` ([[EVERY-14]]).
