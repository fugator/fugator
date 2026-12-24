---
type: rule
id: NATIVE-21
title: "Hinweis: `delay` im Körper eines `every-when`"
status: decided
diagnostic: W-HINWEIS-22
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-21 Hinweis: `delay` im Körper eines `every-when`

> Steht `delay` im Körper eines `every-when` auf einem Namen, der außerhalb gebunden ist, gibt `check` den Hinweis `W-HINWEIS-22`.

Satz N21 zu Z4 ([[ADR-0131]]), aus E14: „Lint: `history` oder `delay` im Körper auf einem äußeren Namen.“ Für `history` steht es in [[STATE-32]]. Im Körper sieht `delay` nur die Ticks, in denen er läuft; im vierten ist der vorige Wert, den es kennt, die 2:

```fuga finding=W-HINWEIS-22@2 value=1,1,1,2,2,4,4
(let [t (+ (prev t 0) 1)]
  (every-when (= 0 (mod t 2)) (delay t 0.02)))
```

Neben dem Namen gebunden, sieht es jeden Tick, und einen Tick vor dem vierten war `t` 3:

```fuga clean value=1,1,1,3,3,5,5
(let [t (+ (prev t 0) 1)
      d (delay t 0.02)]
  (every-when (= 0 (mod t 2)) d))
```

Kein Hinweis an einem Namen, den der Körper selbst bindet, und in der Bedingung:

```fuga clean value=2,2,2,2,6
(let [t (+ (prev t 0) 1)]
  (every 2 (let [d (* 2 t)] (delay d 0.03))))
```

```fuga clean value=1,1,1
(let [t (+ (prev t 0) 1)]
  (every-when (= 9 (delay t 0.03)) t))
```

## Modell

```python
@rule('NATIVE-21')
def delay_of_an_outer_name(facts):
    return seen_while_it_runs(facts, 'delay')
```
