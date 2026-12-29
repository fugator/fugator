---
type: rule
id: STEP-26
title: "Zugleich"
status: decided
decisions:
  - "[[ADR-0134]]"
---
# STEP-26 Zugleich

> `(together a b …)` beginnt alle seine Teile in demselben Tick und endet, wenn alle geendet haben; in jedem Tick kommen sie in der Folge im Text voran.

S26 des Pakets ([[ADR-0134]], P9).

```fuga clean effects=1->a;1->b,-,2->a,-,2->b;1->c,-
(sequence
  (together
    (do (send 1 -> a) (wait 0.03) (send 2 -> a))
    (do (send 1 -> b) (wait 0.0666) (send 2 -> b)))
  (send 1 -> c))
```

Die Folge im Text gilt auch, wo der zweite Teil länger schon läuft als der erste:

```fuga clean effects=-,-,-,1->p;2->p,-
(sequence (together (do (wait 0.03) (wait 0.0) (send 1 -> p)) (do (wait 0.05) (send 2 -> p))))
```

Ein Teil, der nicht wartet, hat gleich geendet; ohne Warteschritt in irgendeinem endet das `together` in demselben Tick:

```fuga clean effects=1->p,-,2->p,-
(sequence (together (send 1 -> p) (wait 0.03)) (send 2 -> p))
```

```fuga clean effects=1->p;2->p;3->p,-
(sequence (together (send 1 -> p) (send 2 -> p)) (send 3 -> p))
```

## Modell

```python
def go_together(node, ago, env, run):
    ends, now, still = [], False, False
    for part in node.items[1:]:
        cell = (part.path, ENDED)
        if cell in run.cells:                            # it ended in an earlier tick; its moment may be the latest (STEP-10)
            run.fresh[cell] = run.cells[cell] + lapse(node.path, run).whole
        else:                                            # a part that a swap added begins now (STEP-51)
            end = go(part, 0 if ago is None and not still_in(part, run) else ago, env, run)
            if isinstance(end, Stands):
                still = True
                continue
            run.fresh[cell], now = end.ago, True
        ends.append(run.fresh[cell])
    return Stands() if still else Past(min(ends) if now else 0)    # 0: the sequence had ended, and what comes behind it begins now (STEP-50)
```
