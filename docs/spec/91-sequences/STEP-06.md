---
type: rule
id: STEP-06
title: "Eine Handlung"
status: decided
decisions:
  - "[[ADR-0134]]"
---
# STEP-06 Eine Handlung

> Jeder andere Schritt ist eine Handlung vom Typ `Unit`; sie geschieht einmal, in dem Tick, in dem der Ablauf an ihr ankommt.

S6 des Pakets ([[ADR-0134]], R4). [[EFFECT-09]] bleibt wahr: Eine Wirkung geschieht in jedem Tick, in dem ihr Kontext läuft, und der Kontext einer Handlung ist ihr Schritt, der nur in diesem einen Tick läuft.

```fuga clean effects=1->p,-,2->p,-,-
(sequence (send 1 -> p) (wait 0.03) (send 2 -> p))
```

Gerechnet wird sie mit den Werten von da:

```fuga clean effects=0->p,-,-,3->p,-
(let [n (+ (prev n -1) 1)]
  (sequence (send n -> p) (wait 0.05) (send n -> p)))
```

Ein `if` ohne Schritt darin ist eine Handlung wie jede andere:

```fuga clean effects=5->p,-,-,6->p,-
(let [n (+ (prev n -1) 1)]
  (sequence (repeat :times 2 (if (< n 1) (send 5 -> p) (send 6 -> p)) (wait 0.05))))
```

Ein anderer Typ als `Unit` ist der Fehler eines Ausdrucks, dessen Wert niemand nimmt ([[LET-12]]):

```fuga finding=E-TYP-08@1
(sequence (+ 1 2) (wait 1.0))
```

## Modell

```python
def act(node, ago, env, run):
    """An action, or what a form asks: computed once, now. Where a hole leaves it unfinished, the sequence stays before it
    (STEP-31), and before what a form asks also where that fails (STEP-30): then nothing of it has happened."""
    context_of_step(node, run)
    effects, lost = len(run.effects), len(run.lost)
    value = tried(evaluate, node, env, run)
    asked = run.types.get(('role', written(node.path)), (None,))[0] == 'asked'
    lacks = [v for v in [value] + run.lost[lost:] if isinstance(v, NoValue) and (v.unfinished or asked and v is value)]
    if not lacks:
        return Past(ago, value)
    del run.effects[effects:]
    left_behind(node.path, run)
    run.fresh[(node.path, BEFORE)] = BEFORE
    return Stands(lacks[0])
```
