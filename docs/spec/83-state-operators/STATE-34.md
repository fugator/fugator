---
type: rule
id: STATE-34
title: "`pulse-rate`"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# STATE-34 `pulse-rate`

> `(pulse-rate hz)` ist wahr bei der ersten Aktivierung seines Kontexts und bei jeder, in der die Summe von `tick-dt` seither ein Vielfaches von 1/hz Sekunden erreicht oder überschreitet, mit `hz` als `Float` genau gerechnet.

Satz N36 zu P7 ([[ADR-0113]]). Gezählt wird in Dauern, also ohne Drift, und ohne deren Grenze ([[TIME-49]]); der Abstand der Pulse schwankt um einen Tick. `main` hat 60 Ticks in der Sekunde; bei 25 Pulsen in der Sekunde sind es die Ticks 1, 4, 6, 9 und 11:

```fuga clean value=true,false,false,true,false,true,false,false,true,false,true,false
(pulse-rate 25)
```

Ist hz höher als die Tickrate, ist es in jedem Tick wahr, und einmal, auch wenn mehrere Vielfache in einen Tick fallen:

```fuga clean value=true,true,true,true
(pulse-rate 120)
```

```fuga clean value=true,true,true
(pulse-rate 60.0)
```

Wird die Zahl im Text zu Unendlich gerundet ([[NUM-10]]), sind es Vielfache von 0 Sekunden, also jeder Tick:

```fuga clean value=true,true,true
(pulse-rate 400000000000000000000000000000000000000.0)
```

Über lange Zeit, als Nummern der Ticks:

```pycon
>>> def pulses(program, ticks):
...     return [k for k, (value, effects) in enumerate(run_ticks(read(program), ticks), 1) if value]
>>> pulses('(pulse-rate 25)', 30)
[1, 4, 6, 9, 11, 13, 16, 18, 21, 23, 25, 28, 30]
>>> pulses('(pulse-rate 0.5)', 250)
[1, 121, 241]
>>> pulses('(pulse-rate 0.7)', 610)
[1, 87, 173, 259, 344, 430, 516, 602]
```

0.7 ist in binary32 ein wenig kleiner als 0.7. Der siebte Puls nach dem ersten fiele mit 0.7 genau auf Tick 601; er kommt in Tick 602.

Beim ersten Puls ist noch keine Zeit vergangen:

```pycon
>>> step_pulse_rate(None, None, None, 30.0)
(True, ShowTime(units=0))
```

In einem Zweig, der pausiert, steht die Zeit ([[EVERY-13]]); hier fehlen die Ticks 2 und 3:

```fuga clean value=true,false,false,false,true,false,true
(let [t (+ (prev t 0) 1)]
  (if (or (= t 2) (= t 3)) false (pulse-rate 30)))
```

```fuga clean value=true,false,true,true,false,true
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 4) (pulse-rate 30)))
```

Als Bedingung gibt es einem Körper seinen Takt:

```fuga clean value=1,1,3,3,5,5
(let [t (+ (prev t 0) 1)]
  (every-when (pulse-rate 30) t))
```

## Modell

```python
def multiples(span, hz):
    """How many multiples of 1/hz seconds the span has reached, exactly; those of 0 seconds with every unit."""
    if hz == math.inf:
        return span.units
    num, den = hz.as_integer_ratio()
    return span.units * num // (den * SECOND)


@state_operator(Signature('pulse-rate', [FLOAT], {}, BOOL, {}), 'hält die Zeit seit der ersten Aktivierung')
def step_pulse_rate(before, node, run, hz):
    if before is None:
        return True, ShowTime(0)
    now = ShowTime(before.units + lapse(node.path, run).whole)      # not a Duration, whose bound it would reach (TIME-49)
    return multiples(now, hz) > multiples(before, hz), now
```
