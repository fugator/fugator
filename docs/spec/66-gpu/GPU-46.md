---
type: rule
id: GPU-46
title: "Über Raster ist :max Pflicht, wo die Schrittzahl kein Literal ist"
status: decided
source: "E10, Schleifen"
diagnostic: E-SCHLEIFE-02
decisions:
  - "[[ADR-0058]]"
---
# GPU-46 Über Raster ist :max Pflicht, wo die Schrittzahl kein Literal ist

> Schrittzahl darf ein CPU-Wert sein; ist sie kein Literal, ist `:max` Pflicht.

Der Satz aus E10, wörtlich ([[ADR-0058]], Z1.46). Auf der CPU ist `:max` freiwillig ([[COLL-44]]; ADR-0052 Karte 17: „Pflicht bleibt :max im Shader und über Raster“). `n` ist ein Wert der CPU, 2:

```fuga clean value=2x2[0.25;0.5|0.75;1.0] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))
      n 2]
  (iterate a n (fn [t i] (* t 0.5)) :max 8))
```

```fuga finding=E-SCHLEIFE-02@3 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))
      n 2]
  (iterate a n (fn [t i] (* t 0.5))))
```

```fuga clean value=4
(let [n 2]
  (iterate 1 n (fn [s i] (* s 2))))
```

Ebenso im Körper einer Instanz von `Lerp`, wo `mix` sie auf der CPU aufruft ([[GPU-07]]):

```fuga finding=E-SCHLEIFE-02@2 size=2x1
(defrecord Stufe (n Int))
(instance Lerp Stufe (lerp [a b w] (let [f (iterate (fill (rel 1.0) 1.0) a.n (fn [t i] (* t 0.5)))] b)))
(let [s (mix (Stufe :n 1) (Stufe :n 2) 0.5)] s.n)
```

Ein Aufruf, der eine Methode liftet, rechnet ihren Körper in einem GPU-Körper ([[GPU-05]]). Alle Fehler stehen an ihm, wie bei einem `defop`:

```fuga finding=E-GPU-04@3,E-SCHLEIFE-02@3 size=2x1
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell Float (hell [x] (let [f (iterate (fill (rel 1.0) 1.0) (int x) (fn [t i] (* t 0.5)))] x)))
(hell (generate (rel 1.0) (fn [p] p.uv.x)))
```

## Modell

```python
def raster_loops(facts):
    return [node for node in facts.notes.get('operations', []) if node.items[0].text in ('iterate', 'iterate-all', 'iterate-until')
            and call_parts(node)[0] and on_top(node, facts) and shows_raster(call_parts(node)[0][0], facts)]


@rule('GPU-46')
def raster_loops_bounded(facts):
    for node in raster_loops(facts):
        if not fixed_bound(node):
            yield Finding('E-SCHLEIFE-02', node.line, 'eine Schleife über Raster braucht eine Zahl im Text als Schrittzahl oder :max')


TYPED.append(lambda trees: dict.fromkeys((UNWRITTEN, node.path) for node in raster_loops(facts_of(trees)) if any(is_blank(n) for n in loop_bounds(node))))
```
