---
type: rule
id: STATE-39
title: "Außerhalb von 0 bis 1"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# STATE-39 Außerhalb von 0 bis 1

> `ease-in`, `ease-out` und `ease-in-out` rechnen mit `(clamp x 0.0 1.0)` statt x.

Satz N47 zu P14 ([[ADR-0113]]); `clamp` steht in [[LIB-16]].

```fuga clean value=[1.0|1.0|1.0]
[(ease-in 1.5) (ease-out 1.5) (ease-in-out 1.5)]
```

```fuga clean value=[0.0|0.0|0.0]
[(ease-in -1.0) (ease-out -1.0) (ease-in-out -1.0)]
```

Sie nehmen einen `Float`:

```fuga finding=E-TYP-09@1
(ease-in true)
```

```fuga finding=E-AUFRUF-01@1
(ease-out 0.5 0.5)
```

Sie haben keinen Zustand und sind Texel-Operatoren ([[RASTER-31]]); über einem Raster hält das Modell an, bis das Paket „Rechnen mit Bildern“ die Namen der Bibliothek dort kennt, je Texel rechnen sie schon:

```fuga clean open=library size=2x1
(ease-in (generate (rel 1.0) (fn [p] p.uv.x)))
```

```fuga clean value=2x1[0.0625;0.5625] size=2x1
(generate (rel 1.0) (fn [p] (ease-in p.uv.x)))
```

## Modell

```python
def clamped(x):
    """(clamp x 0.0 1.0)."""
    return two('min')(two('max')(x, 0.0), 1.0)
```
