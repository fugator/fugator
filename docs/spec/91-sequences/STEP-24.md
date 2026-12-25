---
type: rule
id: STEP-24
title: "Wiederholen"
status: decided
decisions:
  - "[[ADR-0134]]"
---
# STEP-24 Wiederholen

> `(repeat s …)` beginnt nach seinem letzten Schritt in demselben Tick wieder beim ersten; mit `:times n` geht er seine Schritte n-mal, mit dem Wert, den `n` bei der Ankunft hat.

S24 des Pakets ([[ADR-0134]], R2).

```fuga clean effects=1->p,-,-,2->p;1->p,-,-,2->p;1->p
(sequence (repeat (send 1 -> p) (wait 0.05) (send 2 -> p)))
```

```fuga clean effects=1->p,-,-,1->p,-,-,2->p,-
(sequence (repeat :times 2 (send 1 -> p) (wait 0.05)) (send 2 -> p))
```

Der Wert von `n` zählt bei der Ankunft; hier ist er 2 und fällt danach:

```fuga clean effects=0->p,1->p,9->p,-
(let [n (+ (prev n -1) 1)]
  (sequence (repeat :times (- 2 n) (send n -> p) (wait 0.0)) (send 9 -> p)))
```

Mit 0 oder weniger geht er gleich dahinter weiter:

```fuga clean effects=9->p,-
(sequence (repeat :times 0 (wait 1.0)) (send 9 -> p))
```

```fuga clean effects=9->p,-
(sequence (repeat :times -2 (wait 1.0)) (send 9 -> p))
```

Kommt der Ablauf wieder an dem `repeat` an, zählt er von neuem:

```fuga clean effects=1->p,1->p,2->p,1->p,1->p,2->p
(sequence (repeat (repeat :times 2 (send 1 -> p) (wait 0.0)) (stay (send 2 -> p) :for 0.0)))
```

`n` ist ein `Int`:

```fuga finding=E-TYP-09@1
(sequence (repeat :times 2.5 (wait 1.0)))
```

## Modell

```python
def go_repeat(node, ago, env, run):
    times, steps = repeat_parts(node)
    cell = (node.path, LEFT)
    left = run.cells.get(cell)
    if times is not None and left is None:                # it comes to the repeat now, or a swap wrote it around the step (STEP-35)
        written_around = ago is None and not still_in(times, run)
        end = go(times, ago, env, run)
        if isinstance(end, Stands) and written_around:   # how many rounds, nobody knows yet: it stays in this one
            left_behind(times.path, run)
            return through(steps, None, env, run)
        if isinstance(end, Stands):
            return end
        left, ago = end.answer - 1, None if written_around else end.ago
        if left < 0 and ago is not None:
            return Past(ago)
    while True:
        if times is not None:
            run.fresh[cell] = max(0, left)
        end = through(steps, ago, env, run)
        if isinstance(end, Stands) or times is not None and left <= 0:
            return end
        ago, left = end.ago, left and left - 1
```
