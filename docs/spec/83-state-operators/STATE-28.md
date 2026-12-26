---
type: rule
id: STATE-28
title: "`debounce`"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# STATE-28 `debounce`

> `(debounce x t)` ist x, wenn die Summe von `tick-dt` seit der letzten Änderung von x mindestens t Sekunden ist, sonst das Ergebnis der vorigen Aktivierung, und bei der ersten Aktivierung und nach einem Reset x.

Satz N28, die Antwort A auf Karte 6 ([[ADR-0113]]): Es schaltet um, wenn der neue Wert t Sekunden steht. „Geändert“ heißt wie bei `changed?` bitweise ([[STATE-06]]). Bei 60 Ticks in der Sekunde sind zwei Ticks nach der Änderung 0.033 Sekunden um:

```fuga clean value=0,0,0,0,1,1,1
(let [t (+ (prev t 0) 1)]
  (debounce (if (< t 3) 0 1) 0.03))
```

Ein Aussetzer, der kürzer ist, kommt nicht durch; x ist 0, 1, 0, 0, 1, 1, 1, 1:

```fuga clean value=0,0,0,0,0,0,1,1
(let [t (+ (prev t 0) 1)]
  (debounce (if (or (= t 2) (< 4 t)) 1 0) 0.03))
```

```fuga clean value=0,0,1,1,1,1,1
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3) (debounce (if (< t 3) 0 1) 0.03)))
```

Was sich in jedem Tick ändert, kommt nie zur Ruhe:

```fuga clean value=1,1,1,1,1
(let [t (+ (prev t 0) 1)]
  (debounce t 0.03))
```

Mit t höchstens 0 ist es immer x:

```fuga clean value=1,2,3
(let [t (+ (prev t 0) 1)]
  (debounce t 0.0))
```

```fuga clean value=1,2,3
(let [t (+ (prev t 0) 1)]
  (debounce t -1.0))
```

„Mindestens t Sekunden“ heißt genau gerechnet, mit der `Float`, die da steht. 0.05 ist in binary32 ein wenig mehr als 0.05, und drei Ticks sind genau 0.05 Sekunden; es schaltet im vierten:

```fuga clean value=0,0,0,0,0,1
(let [t (+ (prev t 0) 1)]
  (debounce (if (< t 2) 0 1) 0.05))
```

0.0625 trägt eine `Float` genau. In einer Island mit 48 Ticks in der Sekunde sind das drei Ticks, und dann schaltet es im dritten nach der Änderung um:

```pycon
>>> three = Duration(3 * SECOND // 48)
>>> at_least(three, 0.0625), at_least(three, 0.06250000745058060), at_least(NO_TIME, 0.0), at_least(NO_TIME, -1.0)
(True, False, True, True)
```

Pausiert der Kontext, steht die Zeit; im Körper eines `every-when` zählt sie auf einmal ([[EVERY-07]]). Hier läuft der Körper in den Ticks 1, 4 und 8, und x wird in Tick 2 zu 1; beim Lauf in Tick 4 ist die Änderung neu, beim nächsten sind vier Ticks um:

```fuga clean value=0,0,0,0,0,0,0,1
(let [t (+ (prev t 0) 1)]
  (every-when (= 0 (mod t 4)) (debounce (if (< t 2) 0 1) 0.05)))
```

```fuga finding=E-TYP-09@1
(debounce 1 (seconds 1))
```

```fuga finding=E-AUFRUF-01@1
(debounce true)
```

```fuga finding=E-FUNKTION-02@1
(debounce (fn [x] (+ x 1.0)) 1.0)
```

War das Ergebnis der vorigen Aktivierung keine endliche Zahl, gilt das letzte, das es war ([[STATE-43]]). `x` ist 1.0, NaN, NaN, 3.0, 3.0, und ein Tick dauert länger als 0.01 Sekunden: In Tick 3 steht das NaN lange genug und geht durch, in Tick 4 steht die 3.0 noch nicht lange genug.

```fuga clean value=1.0,1.0,NaN,1.0,3.0
(let [t (+ (prev t 0) 1)
      x (if (= t 1) 1.0 (if (< t 4) (/ 0.0 0.0) 3.0))]
  (debounce x 0.01))
```

## Modell

Die Zelle hält den vorigen Wert, wie er war, wie lange er schon steht, und das vorige Ergebnis wie eine Zelle ([[STATE-43]]).

```python
def at_least(span, t):
    """Is the span at least t seconds?"""
    return time_over(span.units, t)


@state_operator(Signature('debounce', [Con('a'), FLOAT], {}, Con('a'), {'a': Con('a')}, function='E-FUNKTION-02'),
                'hält den vorigen Wert und seit wann er steht')
def step_debounce(before, node, run, x, t):
    compared(x, node)
    last, stood, result = before or (x, NO_TIME, None)
    stood = longer(stood, node, run) if before and same_bits(last, x) else NO_TIME
    if nothing_held(result) or at_least(stood, t):
        return x, (x, stood, into_cell(x, result, run))
    result = refilled(result, lambda: x, run)
    return from_cell(result), (x, stood, result)
```
