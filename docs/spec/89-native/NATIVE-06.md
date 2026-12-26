---
type: rule
id: NATIVE-06
title: "Der Wert, der am nächsten liegt"
status: decided
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-06 Der Wert, der am nächsten liegt

> `(delay x t)` ist der Wert, den `x` bei der Aktivierung hatte, deren Alter t Sekunden am nächsten ist, bei Gleichstand bei der älteren.

Satz N6, die Antwort A auf Karte 1 ([[ADR-0131]]): `delay` zählt Sekunden, nicht Ticks. `main` hat 60 Ticks in der Sekunde; 0.05 Sekunden sind drei davon. Bevor so viel Zeit vergangen ist, liegt der älteste Wert am nächsten, den es gibt (P1), wie bei `history` ([[STATE-30]]):

```fuga clean value=1,1,1,1,2,3,4,5
(let [t (+ (prev t 0) 1)]
  (delay t 0.05))
```

0.02 Sekunden sind 1.2 Ticks, 0.03 sind 1.8; am nächsten liegen einer und zwei:

```fuga clean value=1,1,2,3,4,5
(let [t (+ (prev t 0) 1)]
  (delay t 0.02))
```

```fuga clean value=1,1,1,2,3,4
(let [t (+ (prev t 0) 1)]
  (delay t 0.03))
```

Dieselbe Zeit in einer Island mit 120 Ticks in der Sekunde: Aus drei Ticks werden sechs. `main` liest den Port jeden zweiten Tick davon:

```fuga clean value=0,1,1,1,2,4,6,8
(defisland schnell :tick 120
  :out [(n Int :init 0)]
  (let [t (+ (prev t 0) 1)]
    (send (delay t 0.05) -> n)))
(port schnell n)
```

Mit t gleich 0 ist es x selbst, denn die jetzige Aktivierung hat das Alter 0:

```fuga clean value=1,2,3,4
(let [t (+ (prev t 0) 1)]
  (delay t 0.0))
```

```fuga clean value=1,2,3,4
(let [t (+ (prev t 0) 1)]
  (delay t 0))
```

Verglichen wird genau, mit der `Float`, die da steht, wie bei `debounce` ([[STATE-28]]): 0.05 ist in binary32 ein wenig mehr als 0.05, und trotzdem liegt der dritte Tick am nächsten. Ein Gleichstand entsteht nur, wo eine `Float` genau in der Mitte liegt. In einer Island mit 64 Ticks in der Sekunde liegt 0.0078125 genau zwischen der jetzigen Aktivierung und der vorigen, und die ältere gilt:

```pycon
>>> tick = Duration(SECOND // 64)
>>> held = ((3, Duration(2 * tick.units)), (4, tick), (5, NO_TIME))
>>> [held[nearest_age(held, t)][0] for t in (0.0078125, 0.007, 0.0234375, 1.0, 0.0, -1.0, math.inf, -math.inf)]
[4, 5, 3, 3, 5, 5, 3, 5]
```

Die Zeit ist eine Zahl in Sekunden, keine Dauer, wie bei `smooth` ([[STATE-24]]):

```fuga finding=E-FORM-03@1,E-TYP-09@1
(delay 1.0 (seconds 1))
```

```fuga finding=E-AUFRUF-01@1
(delay 1.0)
```

Verzögern lässt sich alles, was `prev` halten darf (P5), auch ein Bild als Ganzes; eine Funktion nicht ([[FN-27]]):

```fuga clean value=2x1[1.0;1.0],2x1[1.0;1.0],2x1[2.0;2.0],2x1[3.0;3.0] size=2x1
(let [t (+ (prev t 0.0) 1.0)]
  (delay (fill (rel 1.0) t) 0.02))
```

```fuga finding=E-FUNKTION-02@1
(delay (fn [x] (+ x 1.0)) 0.05)
```

## Modell

```python
def nearest_age(held, t):
    """The place of the activation whose age is nearest to t seconds, exactly, with the Float t as it is; held has the oldest
    first, so of two equally near ones it is the older. An infinite t is nearest to the oldest, one below 0 and NaN
    (NATIVE-11) to the one of now."""
    if not math.isfinite(t):
        return 0 if t == math.inf else len(held) - 1
    num, den = t.as_integer_ratio()
    return min(range(len(held)), key=lambda k: abs(held[k][1].units * den - num * SECOND))


@state_operator(Signature('delay', [Con('a'), FLOAT], {':max': (FLOAT, 'keine')}, Con('a'), {'a': Con('a')}, function='E-FUNKTION-02'),
                'hält die Werte, die es noch geben kann')
def step_delay(before, node, run, x, t, most=None):
    older = [(refilled(v, lambda: x, run), longer(age, node, run)) for v, age in before or () if not nothing_held(v)]     # NATIVE-07, NATIVE-10
    held = (*older, (into_cell(kept(x, node), older[-1][0] if older else None, run), NO_TIME))     # STATE-46
    t, most = (t, t) if most is None else (min(t, most), most)     # NATIVE-13
    k = nearest_age(held, t)
    return x if k == len(older) else from_cell(held[k][0]), held[nearest_age(held, most):]     # NATIVE-15
```
