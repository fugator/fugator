---
type: rule
id: LINE-26
title: "Eine Marke"
status: decided
decisions:
  - "[[ADR-0145]]"
---
# LINE-26 Eine Marke

> `(passed? t.m k)` ist in einem Tick wahr, in dem die Marke `m` hinter der Stelle des vorigen Ticks und nicht hinter `k` liegt.

T20 des Pakets ([[ADR-0145]], Karte 9). Der Kopf spielt über die Marke bei Tick 3, einmal genau und einmal dazwischen:

```fuga clean value=[false|false],[false|false],[false|false],[true|false],[false|true],[false|false]
(Timeline stueck (Marker genau 0:00.05) (Marker dazwischen 0:00.06))
(let [k (playhead stueck)] [(passed? stueck.genau k) (passed? stueck.dazwischen k)])
```

Steht der Kopf auf der Marke, ist es nur einmal wahr:

```fuga clean value=false,false,true,false,false,false
(Timeline stueck (Marker m 0:00.033))
(let [n (+ (prev n -1) 1)] (passed? stueck.m (playhead stueck :run (< n 3))))
```

```fuga finding=E-AUFRUF-01@2,E-TYP-09@3
(Timeline stueck (Marker m 2:00))
(let [a (passed? stueck.m)
      b (passed? stueck.m 2.0)]
  1)
```

## Modell

```python
@form('passed?')
def eval_passed(node, env, run):
    cell, k, (name, part) = (node.path, PASSED), evaluate(node.items[2], env, run).units, named_in(node)
    marked = marker_of(timeline_named(name, run.island.islands.trees), part)
    passed = came_from(run.cells.get(cell), k, tick_dt(node.path, run)) < marked <= k
    run.fresh[cell] = k
    return passed
```
