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

## Modell

```python
@rule('GPU-46')
def raster_loops(facts):
    bodies = gpu_bodies(facts)
    for node in facts.notes.get('operations', []):
        args = call_parts(node)[0]
        if (node.items[0].text in ('iterate', 'iterate-all', 'iterate-until') and args and on_top(node, bodies)
                and shows_raster(args[0], facts) and not fixed_bound(node)):
            yield Finding('E-SCHLEIFE-02', node.line, 'eine Schleife über Raster braucht eine Zahl im Text als Schrittzahl oder :max')
```
