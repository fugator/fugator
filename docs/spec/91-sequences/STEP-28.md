---
type: rule
id: STEP-28
title: "Ein Schritt, der dauert"
status: decided
decisions:
  - "[[ADR-0134]]"
---
# STEP-28 Ein Schritt, der dauert

> Ein Schritt, der dauert, läuft in jedem Tick, bis sein Ablauf geendet hat; dann geht der äußere weiter, als stünden dessen Schritte an seiner Stelle.

S28 des Pakets ([[ADR-0134]], Karte 7). Dreimal blinken, dann geht die Tür auf; das Licht und die Tür sind hier Werte an einem Port:

```fuga clean effects=1->p,-,0->p,-,1->p,-,0->p,-,1->p,-,0->p,-,9->p
(sequence
  (repeat :times 3
    (sequence (send 1 -> p) (wait 0.0333) (send 0 -> p) (wait 0.0333)))
  (send 9 -> p))
```

„Als stünden dessen Schritte an seiner Stelle“ gilt auch für die Zeit: Der äußere geht an dem Zeitpunkt weiter, an dem der innere endete ([[STEP-10]]), und der innere beginnt, wo der äußere war:

```pycon
>>> def ticks_mit(text, ticks=40):
...     return [k for k, (wert, wirkungen) in enumerate(run_ticks(read(text), ticks)) if wirkungen]
>>> pause = '(defop pause [(t Float)] -> Unit (sequence (wait t)))\n'
>>> ticks_mit(pause + '(sequence (repeat (send 1 -> p) (pause 0.125)))')
[0, 7, 15, 22, 30, 37]
>>> ticks_mit(pause + '(sequence (repeat (send 1 -> p) (pause 0.0625) (wait 0.0625)))')
[0, 7, 15, 22, 30, 37]
```

Weil er in jedem Tick läuft, sieht ein `reset-when` um ihn jedes Mal seine Bedingung, und die Argumente des Aufrufs sind lebendig ([[STEP-11]]):

```fuga clean effects=1->p,-,1->p,-,-,2->p,-
(let [n (+ (prev n -1) 1)]
  (sequence
    (reset-when (= n 2) (sequence (send 1 -> p) (wait 0.05)))
    (send 2 -> p)))
```

```fuga clean effects=-,-,2->p,-
(defop pause [(t Float)] -> Unit
  (sequence (wait t)))
(let [n (+ (prev n -1) 1)]
  (sequence (pause (if (< n 2) 1.0 0.0)) (send 2 -> p)))
```

## Modell

```python
def go_on(node, sequence, ago, env, run):
    """A step that lasts: it runs in this tick like any expression, and ends with its sequence, which stands at this place."""
    context_of_step(node, run)
    run.fresh[(node.path, STANDS)] = RUNNING_ON
    if ago is not None:
        run.fresh[(sequence, FROM)] = ago
    tried(evaluate, node, env, run)
    run.fresh.pop((sequence, FROM), None)
    now = run.fresh.get((sequence, PLACE), RUNNING_ON)    # without its arguments the operator does not compute, and it goes on later (FAIL-03)
    return Stands() if now == RUNNING_ON else Past(now)


GOES = {'waits': wait_on, 'let': go_let, 'do': go_do,
        'if': go_if, 'when': go_if, 'match': go_match, 'repeat': go_repeat, 'together': go_together}
```
