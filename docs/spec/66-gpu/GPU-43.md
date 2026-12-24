---
type: rule
id: GPU-43
title: "Jede Schleife im GPU-Körper braucht eine feste Grenze"
status: decided
diagnostic: E-SCHLEIFE-02
decisions:
  - "[[ADR-0058]]"
---
# GPU-43 Jede Schleife im GPU-Körper braucht eine feste Grenze

> In einem GPU-Körper braucht jede Schleife eine Grenze, die beim Übersetzen feststeht: eine Zahl im Text als Schrittzahl oder als `:max`, bei einer `Seq` eine Quelle mit einer solchen Zahl; sonst ist es `E-SCHLEIFE-02`.

Satz N29 zu P11 ([[ADR-0058]]). Ein Loch dort ist kein Fehler, sondern macht den ganzen Aufruf unfertig ([[HOLE-05]]). Ein Name ist keine Zahl im Text, auch wenn er an eine gebunden ist:

```fuga finding=E-SCHLEIFE-02@2 size=2x1
(let [n 3]
  (generate (rel 1.0) (fn [p] (fold 0.0 (range n) (fn [a i] (+ a 1.0))))))
```

```fuga clean value=2x1[3.0;3.0] size=2x1
(generate (rel 1.0) (fn [p] (fold 0.0 (range 3) (fn [a i] (+ a 1.0)))))
```

Eine Zahl hinter `:max` genügt ([[GPU-44]]), ebenso bei `iterate`:

```fuga clean value=2x1[3.0;3.0] size=2x1
(let [n 3]
  (generate (rel 1.0) (fn [p] (fold 0.0 (range n :max 4) (fn [a i] (+ a 1.0))))))
```

```fuga finding=E-SCHLEIFE-02@2 size=2x1
(let [n 2]
  (generate (rel 1.0) (fn [p] (iterate p.uv.x n (fn [x i] (* x 0.5))))))
```

```fuga clean value=2x1[0.0625;0.1875] size=2x1
(let [n 2]
  (generate (rel 1.0) (fn [p] (iterate p.uv.x n (fn [x i] (* x 0.5)) :max 4))))
```

`iterate-until` hat keine Schrittzahl und braucht immer eine Zahl hinter `:max`:

```fuga finding=E-SCHLEIFE-02@2 size=2x1
(let [m 4]
  (generate (rel 1.0) (fn [p] (iterate-until p.uv.x (fn [x i] (* x 0.5)) (fn [x] (< x 0.1)) :max m))))
```

```fuga clean value=2x1[0.0625;0.09375] size=2x1
(generate (rel 1.0) (fn [p] (iterate-until p.uv.x (fn [x i] (* x 0.5)) (fn [x] (< x 0.1)) :max 4)))
```

## Modell

```python
def literal(node):
    """A number written in the text, or a hole where one will stand; that it is an Int, the checker of the types sees to (GPU-69)."""
    return node is not None and (is_number(node) or is_blank(node))


def loop_bounds(node):
    """What stands where the loop at this call takes its number: :max, and its number of steps."""
    args, options = call_parts(node)
    return [options.get(':max'), *(a for k, a in enumerate(args) if k == COUNTS.get(node.items[0].text))]


def fixed_bound(node):
    """Does the text give the loop at this call a number?"""
    return any(literal(n) for n in loop_bounds(node))


@rule('GPU-43')
def bounded_loops(facts):
    bodies = gpu_bodies(facts)
    loops = [n for n in facts.notes.get('operations', []) if n.items[0].text in COUNTS or n.items[0].text == 'iterate-until']
    for line in sorted({line for node in loops if not fixed_bound(node) for line in reported(node, bodies)}):
        yield Finding('E-SCHLEIFE-02', line, 'eine Schleife im GPU-Körper braucht eine Zahl im Text als Grenze')
```
