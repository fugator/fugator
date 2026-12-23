---
type: rule
id: LIB-33
title: "Rechnen je Komponente"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-33 Rechnen je Komponente

> `+`, `-`, `*`, `/`, `min`, `max`, `clamp`, `abs`, `floor`, `ceil`, `round`, `fract` und `sqrt` rechnen über Vektoren je Komponente, und eine Zahl neben einem Vektor rechnen sie mit jeder Komponente, auf welcher Seite sie auch steht.

Satz N33 zu W2 und P11 ([[ADR-0088]]). Die Tabelle der Bibliothek nennt, welche Typen diese Operatoren nehmen und was herauskommt (W2); was nicht in ihr steht, ist `E-TYP-09`. Über einen Typparameter rechnen sie nicht anders als vorher, denn ein Interface für sie gibt es nicht ([[IFACE-33]]). Über einen Typ des Programms rechnen `+`, `-`, `*` und `/`, was es für ihn festlegt ([[SIGN-05]]).

```fuga clean value=2.5
(let [v (+ (vec2 1.0 2.0) (vec2 0.5 0.5))] v.y)
```

```fuga clean value=4.0
(let [v (* 2.0 (vec2 1.0 2.0))] v.y)
```

```fuga clean value=1.5
(let [v (+ 1.0 (vec2 0.5 0.5))] v.x)
```

```fuga clean value=0.5
(let [v (/ (vec2 1.0 2.0) (vec2 2.0 4.0))] v.y)
```

```fuga clean value=1.0
(let [v (abs (vec2 -1.0 2.0))] v.x)
```

```fuga clean value=-1.0
(let [v (floor (vec2 1.5 -0.5))] v.y)
```

```fuga clean value=2.0
(let [v (min (vec2 1.0 5.0) (vec2 3.0 2.0))] v.y)
```

```fuga finding=E-TYP-09@1
(+ (vec2 1.0 2.0) (vec3 1.0 2.0 3.0))
```

```fuga finding=E-TYP-09@1
(+ (vec2 1.0 2.0) true)
```

Ist die Zahl neben dem Vektor falsch, steht der Befund an ihr, an welcher Stelle sie auch steht ([[TYPE-26]]):

```fuga finding=E-TYP-09@2
(+ (vec2 1.0 2.0)
   (count [1]))
```

```fuga finding=E-TYP-09@2
(+
  (count [1])
  (vec2 1.0 2.0))
```

Nach dem ersten Fehler rechnet der Prüfer von links nicht weiter ([[LIB-04]]):

```fuga finding=E-TYP-09@1
(+ (vec2 1.0 2.0) true 1.0)
```

Wo der Prüfer den Typ eines Vektors nicht kennt, wie bei `p.uvw`, vergleicht das Modell, was zusammenkommt, und hält bei zwei verschiedenen Typen an (Kasten `raster-signatures` in [[67-rasters]]); `p.uvw` ist ein `Vec3`:

```fuga clean open=raster-signatures
(generate (vox 2 1 1)
          (fn [p] (let [s (+ p.uvw (vec2 1.0 1.0))] s.x)))
```

```fuga clean open=raster-signatures
(generate (vox 2 1 1)
          (fn [p] (if (= p.uvw (vec2 1.0 1.0)) 1.0 0.0)))
```

```fuga clean value=2x1x1[1.25;1.75]
(generate (vox 2 1 1)
          (fn [p] (let [s (+ p.uvw (vec3 1.0 1.0 1.0))] s.x)))
```

## Modell

```python
PER_COMPONENT.extend(['+', '-', '*', '/', 'min', 'max', 'clamp', 'abs', 'floor', 'ceil', 'round', 'fract', 'sqrt'])


def vector_pair(head, a, b, node, t):
    """+ - * / min max over vectors: two of one type, or a number beside one, whose type is the type of its components
    (LIB-34)."""
    A, B = seen(a, t), seen(b, t)
    if head not in PER_COMPONENT or not any(isinstance(x, Con) and x.name in COMPONENTWISE for x in (A, B)):
        return None
    if A == B:
        return A
    whole, number, k = (A, b, 1) if isinstance(A, Con) and A.name in COMPONENTWISE else (B, a, 0)
    if not numeric(seen(number, t)):
        return None
    t.expect(COMPONENTWISE[whole.name][0], number, argument(node, k), f'eine Zahl neben {whole.name}')
    return whole


def vector_value(head, a, b):
    if head in PER_COMPONENT and (components(a) is not None or components(b) is not None):
        return per_component(head, a, b)
    return None


TYPE_PAIRS.append(vector_pair)
PAIRS.append(vector_value)
NEGATIONS.append(lambda x: like(x, [negated(c) for c in components(x)]) if components(x) is not None else None)
NEGATION_TYPES.append(lambda typ: typ.name in COMPONENTWISE)
```
