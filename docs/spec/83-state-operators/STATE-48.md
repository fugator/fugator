---
type: rule
id: STATE-48
title: "`time-scaled`"
status: proposed
decisions:
  - "[[ADR-0180]]"
---
# STATE-48 `time-scaled`

> `(time-scaled f)` ist bei der ersten Aktivierung und nach einem Reset die `ShowTime` null und sonst der vorige Wert plus `tick-dt` mal `f`.

Satz N1, die Antwort A auf Karte 1 ([[ADR-0180]]). Mit `f` gleich 2.0 läuft die Zeit doppelt so schnell wie die Show:

```fuga clean value=0.0,0.03333333507180214,0.06666667014360428,0.10000000149011612
(seconds (time-scaled 2.0))
```

Ändert sich `f`, geht sie von dort weiter, wo sie steht. Im dritten Tick steigt das Tempo von 2 auf 4 Schläge je Sekunde, und es zählt der Wert dieses Ticks:

```fuga clean value=0.0,0.03333333507180214,0.10000000149011612,0.1666666716337204
(let [t (+ (prev t 0) 1)]
  (seconds (time-scaled (if (< t 3) 2.0 4.0))))
```

Mal der Zeit gerechnet springt dieselbe Zahl, hier von 2/60 auf 8/60 statt auf 6/60; nach einer Stunde sind es 7200 Schläge:

```fuga clean value=0.0,0.03333333507180214,0.13333334028720856,0.20000000298023224
(let [t (+ (prev t 0) 1)]
  (* (if (< t 3) 2.0 4.0) (seconds now)))
```

Es ist eine Zeit wie `now`, und was mit `now` geht, geht mit ihr. `(cycle t (seconds 4.0))` ist die Stelle im Viererkreis; hier läuft er mit 60 Schlägen in der Sekunde in vier Ticks herum:

```fuga clean value=0.0,0.25,0.5,0.75,0.0
(cycle (time-scaled 60.0) (seconds 4.0))
```

```fuga clean value=true,true,true
(= (time-scaled 1.0) now)
```

```fuga finding=E-TYP-09@1
(* 2.0 (time-scaled 2.0))
```

```fuga finding=E-TYP-09@1
(time-scaled (seconds 2.0))
```

Auch wer live die Zahl im Text ändert, versetzt sie nicht:

```fuga clean value=0.0,0.03333333507180214,0.06666667014360428,0.13333334028720856
(let [takt (time-scaled 2.0)]
  (seconds takt))
;; === swap 3
(let [takt (time-scaled 4.0)]
  (seconds takt))
```

Mit einem negativen `f` läuft sie rückwärts, mit 0.0 steht sie:

```fuga clean value=0.0,0.01666666753590107,0.01666666753590107,0.0,-0.01666666753590107
(let [t (+ (prev t 0) 1)]
  (seconds (time-scaled (if (< t 3) 1.0 (if (= t 3) 0.0 -1.0)))))
```

In einem Zweig, der pausiert, steht sie ([[EVERY-13]]). Hier läuft er in den Ticks 1, 2, 4 und 5:

```fuga clean value=0.0,0.03333333507180214,-1.0,0.06666667014360428,0.10000000149011612
(let [t (+ (prev t 0) 1)]
  (if (= t 3) -1.0 (seconds (time-scaled 2.0))))
```

```fuga clean value=0.0,0.03333333507180214,0.0,0.03333333507180214
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3) (seconds (time-scaled 2.0))))
```

Im Körper eines `every-when` ist `tick-dt` die Summe seit dem letzten Lauf ([[EVERY-07]]), hier zwei Ticks; gerechnet wird sie mit dem `f` des Laufs:

```fuga clean value=0.0,0.0,0.06666667014360428,0.06666667014360428,0.13333334028720856
(let [t (+ (prev t 0) 1)]
  (every-when (= 1 (mod t 2)) (seconds (time-scaled 2.0))))
```

Ändert ein Swap nur den Text von `f`, geht sie weiter ([[SWAP-18]]):

```fuga clean value=0.0,0.03333333507180214,0.10000000149011612 ticks=3
(seconds (time-scaled 2.0))
;; === swap 2
(seconds (time-scaled 4.0))
```

## Modell

```python
@state_operator(Signature('time-scaled', [FLOAT], {}, SHOW_TIME, {}), 'hält, wie weit ihre Zeit ist')
def step_time_scaled(before, node, run, f):
    at = ShowTime(0) if before is None else time_counted(ShowTime, before.units + stretched(lapse(node.path, run).whole, f))
    return at, at


TIMED.append('time-scaled')
```
