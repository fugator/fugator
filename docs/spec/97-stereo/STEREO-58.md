---
type: rule
id: STEREO-58
title: "Rechnen mit Stereo"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# STEREO-58 Rechnen mit Stereo

> Mit `Stereo` rechnen die Operatoren aus [[LIB-33]] und `=` wie mit einem Vektor aus `left` und `right`.

Satz N58 zu P11 ([[ADR-0161]]).

```fuga clean value=true
(= (* 0.5 (stereo 0.5 0.25)) (stereo 0.25 0.125))
```

```fuga clean value=true
(= (+ (stereo 0.5 0.25) (stereo 0.25 -0.25) 1.0) (stereo 1.75 1.0))
```

```fuga clean value=true
(= (- (clamp (stereo 1.5 -0.25) -1.0 1.0)) (stereo -1.0 0.25))
```

```fuga clean value=true
(= (abs (stereo -1.0 0.25)) (max (stereo 1.0 -0.25) 0.25))
```

```fuga clean value=false
(= (stereo 0.5 0.5) (stereo 0.5 0.25))
```

Was daneben steht, darf erst der Aufruf festlegen:

```fuga clean value=true
(let [leiser (fn [x] (* x (stereo 0.5 0.25)))]
  (= (leiser (stereo 1.0 0.5)) (stereo 0.5 0.125)))
```

Neben einem Vektor steht er nicht, und was sonst einen Vektor nimmt, nimmt ihn nicht:

```fuga finding=E-TYP-09@1
(* (stereo 0.5 0.25) (vec2 1.0 0.0))
```

```fuga finding=E-TYP-09@1
(length (stereo 0.5 0.25))
```

```fuga finding=E-TYP-09@1
(hash (stereo 0.5 0.25))
```

Über Raster rechnet er nicht, denn er ist kein Texel ([[RASTER-90]]):

```fuga finding=E-TYP-09@1 size=2x1
(* (stereo 0.5 0.25) (generate (rel 1.0) (fn [p] 0.5)))
```

## Modell

```python
COMPONENTWISE['Stereo'] = (FLOAT, None)    # two sides, which no constructor of a vector counts (LIB-31)
ARITHMETIC.add('Stereo')
EQUAL.add('Stereo')


def stereo_pair(head, a, b, node, t):
    """A Stereo computes like a vector (vector_pair in LIB-33), but never beside a raster."""
    if SAMPLE not in (seen(a, t), seen(b, t)):
        return None
    no_raster_beside(node, t)
    return vector_pair(head, a, b, node, t)


TYPE_PAIRS.insert(0, stereo_pair)
```
