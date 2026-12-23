---
type: rule
id: MATH-48
title: "Wie `gradient-map` mischt"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-48 Wie `gradient-map` mischt

> Mit den n Farben c₀ bis cₙ₋₁ und s = `(* (clamp x 0.0 1.0) (float (- n 1)))` ist `(gradient-map x …)` gleich `(lerp cᵢ cᵢ₊₁ (- s (float i)))`, mit i der größten ganzen Zahl nicht über s, höchstens n − 2.

Satz N44 zu P15 ([[ADR-0107]]), wie der Nachtrag vom 22.12.2026 ihn unter der Antwort A der Karte 4 stehen lässt. Die Farben stehen in gleichen Abständen; zwischen zweien mischt `lerp` nach [[LIB-40]] je Kanal wie auf `Float` ([[FADE-18]]). `x` wird auf 0 bis 1 begrenzt; ein NaN gäbe nach [[LIB-15]] und [[LIB-14]] die erste Farbe, aber das Modell bildet kein NaN.

Mit den Farben, die das Dokument für `:coral` vorschlug:

```fuga clean value=[1.0|0.6000000238418579|0.5249999761581421|1.0]
(let [c (gradient-map 0.75 (rgb 0.0 0.1 0.15) (rgb 1.0 0.35 0.3) (rgb 1.0 0.85 0.75))] [c.r c.g c.b c.a])
```

```fuga clean value=[0.20000000298023224|0.0|0.0|1.0]
(let [c (gradient-map 0.1 (rgb 0 0 0) (rgb 0.5 0 0) (rgb 1 0.35 0) (rgb 1 0.9 0.2) (rgb 1 1 1))] [c.r c.g c.b c.a])
```

Außerhalb von 0 bis 1 gibt es die erste oder die letzte Farbe; bei x = 1 ist i nicht n − 1, sondern n − 2, und das Gewicht 1:

```fuga clean value=[0.0|0.0|0.0|1.0]
(let [c (gradient-map -1.0 (rgb 0 0 0) (rgb 1 1 1))] [c.r c.g c.b c.a])
```

```fuga clean value=[1.0|1.0|1.0|1.0]
(let [c (gradient-map 1.0 (rgb 0 0 0) (rgb 0.5 0 0) (rgb 1 1 1))] [c.r c.g c.b c.a])
```

## Modell

```python
def gradient_at(x, colors):
    n = len(colors)
    s = f_times(f_clamp(x, 0.0, 1.0), float(n - 1))
    i = min(int(SCALAR['floor'](s)), n - 2)
    w = f_minus(s, float(i))
    return Color(tuple(mix_floats(a, b, w) for a, b in zip(colors[i].channels, colors[i + 1].channels)))


@form('gradient-map')
def eval_gradient_map(node, env, run):
    x, *colors = library_values('gradient-map', node, env, run)
    one_kind('gradient-map', colors, ('Color',))
    return gradient_at(x, colors)
```
