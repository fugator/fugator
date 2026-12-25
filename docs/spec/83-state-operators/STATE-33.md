---
type: rule
id: STATE-33
title: "`gather`"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# STATE-33 `gather`

> `(gather c events)` ist die Liste der Events, die bei dieser Aktivierung und bei den vorigen nach der letzten mit wahrem `c` in `events` waren, in ihrer Folge.

Satz N33 zu P5 ([[ADR-0113]]), aus E14: „Liste aller Events seit dem letzten `c`“. Im Tick mit wahrem `c` ist die Liste voll, im nächsten beginnt sie neu. In den Beispielen schickt die Island `ohr` in jedem ihrer Ticks ein Event mit der Nummer des Ticks; in `main` kommt es im Tick danach an, in Tick 2 also die 1. Hier ist `c` in geraden Ticks wahr:

```fuga clean value=[],[1],[2],[2|3],[4]
(defisland ohr :tick 60 :out [(beat (Events Int))] (let [n (+ (prev n 0) 1)] (send n -> beat)))
(let [t (+ (prev t 0) 1)]
  (gather (= 0 (mod t 2)) (port ohr beat)))
```

So kommt in den Körper eines `every-when`, was zwischen zwei Läufen kam ([[EVERY-09]]):

```fuga clean value=[],[1],[1],[2|3],[2|3],[4|5]
(defisland ohr :tick 60 :out [(beat (Events Int))] (let [n (+ (prev n 0) 1)] (send n -> beat)))
(let [t (+ (prev t 0) 1)
      c (= 0 (mod t 2))
      g (gather c (port ohr beat))]
  (every-when c g))
```

Kommen in einem Tick mehrere, stehen sie in ihrer Folge ([[PORT-05]]):

```fuga clean value=[],[1|2],[1|2|3|4],[5|6]
(defisland ohr :tick 120 :out [(beat (Events Int))] (let [n (+ (prev n 0) 1)] (send n -> beat)))
(let [t (+ (prev t 0) 1)]
  (gather (= t 3) (port ohr beat)))
```

Der Körper eines `every-when` läuft auch bei der ersten Aktivierung ([[EVERY-02]]). Ist `c` da noch falsch, sieht er deren Events zweimal; hier beginnt der Zweig in Tick 2, `c` ist in ungeraden Ticks wahr, und die 1 kommt in den Ticks 2 und 3 vor:

```fuga clean value=[0],[1],[1|2],[1|2],[3|4]
(defisland ohr :tick 60 :out [(beat (Events Int))] (let [n (+ (prev n 0) 1)] (send n -> beat)))
(let [t (+ (prev t 0) 1)]
  (if (< t 2) [0]
    (let [c (= 1 (mod t 2))
          g (gather c (port ohr beat))]
      (every-when c g))))
```

Mit derselben Bedingung für beide, `(or (entered?) c)`, sieht er jedes Event einmal:

```fuga clean value=[0],[1],[2],[2],[3|4]
(defisland ohr :tick 60 :out [(beat (Events Int))] (let [n (+ (prev n 0) 1)] (send n -> beat)))
(let [t (+ (prev t 0) 1)]
  (if (< t 2) [0]
    (let [d (or (entered?) (= 1 (mod t 2)))
          g (gather d (port ohr beat))]
      (every-when d g))))
```

Pausiert der Kontext, liest dort niemand den Port, und was in der Pause kam, fehlt; hier sind es die 2 und die 3. Wird `c` nie wahr, wächst die Liste weiter.

```fuga clean value=[],[1],[],[],[1|4],[1|4|5]
(defisland ohr :tick 60 :out [(beat (Events Int))] (let [n (+ (prev n 0) 1)] (send n -> beat)))
(let [t (+ (prev t 0) 1)]
  (if (or (= t 3) (= t 4)) (list Int) (gather false (port ohr beat))))
```

Ein Reset leert die Liste ([[RESET-02]]):

```fuga clean value=[],[1],[1|2],[3],[3|4]
(defisland ohr :tick 60 :out [(beat (Events Int))] (let [n (+ (prev n 0) 1)] (send n -> beat)))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 4) (gather false (port ohr beat))))
```

Im Körper selbst gelesen, wären die Events dort `E-TAKT-01` ([[EVERY-11]]):

```fuga finding=E-TAKT-01@2
(defisland ohr :tick 60 :out [(beat (Events Int))] (let [n (+ (prev n 0) 1)] (send n -> beat)))
(every 2 (count (gather true (port ohr beat))))
```

Es nimmt Events. Ob eine Liste an ihre Stelle passt, sagt kein entschiedener Text (Kasten `signatures` in [[20-expressions]]), und etwas anderes passt nicht:

```fuga clean open=signatures
(gather true [1 2])
```

```fuga finding=E-TYP-09@4
(defisland ohr :tick 60
  :out [(n Int :init 0)]
  (send 1 -> n))
(gather true (port ohr n))
```

```fuga finding=E-AUFRUF-01@2
(defisland ohr :tick 60 :out [(beat (Events Int))] (let [n (+ (prev n 0) 1)] (send n -> beat)))
(gather (port ohr beat))
```

## Modell

```python
GATHER = Signature('gather', [BOOL, Con('Events', (Con('a'),))], {}, list_type(Con('a')), {'a': Con('a')})


@state_operator(GATHER, 'hält die gesammelten Events')
def step_gather(before, node, run, c, events):
    def lasting(events):                                  # STATE-47
        return tuple(e for e in events if GUARD['lasts'](e, run))
    so_far = lasting(before or ()) + tuple(events)
    return Items(so_far), () if c else lasting(so_far)
```
