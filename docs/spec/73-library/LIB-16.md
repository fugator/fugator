---
type: rule
id: LIB-16
title: "`clamp`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-16 `clamp`

> `(clamp x lo hi)` ist `(min (max x lo) hi)`.

Satz N16 zu P5 ([[ADR-0088]]), wie WGSL `clamp` beschreibt. Ist `lo` größer als `hi`, kommt `hi` heraus.

```fuga clean value=1.0
(clamp 1.5 0.0 1.0)
```

```fuga clean value=0
(clamp -3 0 10)
```

```fuga clean value=0.0
(clamp 0.5 1.0 0.0)
```

```fuga clean value=[0.0|1.0]
[(clamp (/ 0.0 0.0) 0.0 1.0) (clamp (/ 1.0 0.0) 0.0 1.0)]
```

```fuga finding=E-AUFRUF-01@1
(clamp 1 2)
```

```fuga finding=E-AUFRUF-01@1
(clamp 1 0 2 3)
```

In einem `fn` warten die drei Werte zusammen, bis feststeht, ob ein Vektor darunter ist ([[LIB-14]], [[LIB-34]]). Ist schon einer da, warten sie auf die anderen:

```fuga clean value=0.25
(let [f (fn [x lo hi] (clamp x lo hi))
      v (f 0.5 0 (vec2 0.25 1.0))]
  v.x)
```

```fuga clean value=1x1x1[0.5]
(generate (vox 1 1 1) (fn [p] (let [q (clamp p.uvw 0.0 (vec3 1.0 0.5 0.25))] q.y)))
```

```fuga clean value=1x1x1[0.75]
(let [f (fn [lo] (generate (vox 1 1 1) (fn [p] (let [q (clamp p.uvw lo 1.0)] q.z))))]
  (f (vec3 0.0 0.5 0.75)))
```

Passt einer nicht zu den anderen, ist es auch hier ein einziger Befund:

```fuga finding=E-TYP-09@1
(let [f (fn [x] (clamp x 0 true))]
  (f 1))
```

```fuga finding=E-TYP-09@1
(let [f (fn [x] (clamp x "a" (vec2 1.0 2.0)))]
  1)
```

```fuga finding=E-TYP-09@1
(let [f (fn [x] (match (at [] 0) ((Some y) (clamp x y 1)) ((None) x)))]
  (f "a"))
```

## Modell

```python
@typer('clamp')
def type_clamp(node, t):
    return library_typed('clamp', node, t, 3, 3, lambda args: number_or_vector(args, node, t, lambda: clamped_type(*args, node, t)))


def clamped_type(x, lo, hi, node, t):
    """(clamp x lo hi) is (min (max x lo) hi); a finding names the arguments of these calls."""
    head, value, low, high = node.items
    inner = Seq('(', (head, value, low), node.line, node.path)
    return smaller_or_larger('min', smaller_or_larger('max', x, lo, inner, t), hi, Seq('(', (head, inner, high), node.line, node.path), t)


@form('clamp')
def eval_clamp(node, env, run):
    x, lo, hi = library_values(node, env, run)
    return two('min')(two('max')(x, lo), hi)
```
