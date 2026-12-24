---
type: rule
id: LINE-12
title: "Zwischen zwei Keys"
status: decided
decisions:
  - "[[ADR-0145]]"
---
# LINE-12 Zwischen zwei Keys

> Zwischen zwei `Key` geht ein Wert aus `Float`, Vektoren und `Color` in einer geraden Linie vom ersten zum zweiten; jeder andere bleibt bis zum zweiten der des ersten.

T7 des Pakets ([[ADR-0145]], P11).

```fuga clean value=[0.25|0.5|0.75]
(Timeline stueck (Track wind (Key 0:02 0.0) (Key 0:04 1.0)))
(let [w (fn [s] (track stueck.wind (seconds s)))] [(w 2.5) (w 3.0) (w 3.5)])
```

```fuga clean value=[0.5|2.0|0.25]
(Timeline stueck
  (Track ort (Key 0:00 (vec2 0.0 0.0)) (Key 0:02 (vec2 1.0 4.0)))
  (Track farbe (Key 0:00 (rgb 0.0 0.0 0.0)) (Key 0:04 (rgb 1.0 1.0 1.0))))
(let [k (seconds 1.0) o (track stueck.ort k) c (track stueck.farbe k)] [o.x o.y c.r])
```

Ein Enum springt am `Key`, ebenso ein `Int`, ein Text und ein Record, auch wenn er einen `Float` hält:

```fuga clean value=["vorlauf"|"haupt"]
(defenum Teil (Vorlauf) (Haupt))
(Timeline stueck (Track teil (Key 0:00 (Vorlauf)) (Key 0:20 (Haupt))))
(let [name (fn [s] (match (track stueck.teil (seconds s)) ((Vorlauf) "vorlauf") ((Haupt) "haupt")))]
  [(name 19.9) (name 20.0)])
```

```fuga clean value=[1.0|0.5|1.5]
(defrecord Lage (hell Float))
(Timeline stueck
  (Track n (Key 0:00 1) (Key 0:02 3))
  (Track lage (Key 0:00 (Lage :hell 0.5)) (Key 0:02 (Lage :hell 1.5))))
(let [k (seconds 1.0) a (track stueck.lage k) b (track stueck.lage (seconds 2.0))]
  [(float (track stueck.n k)) a.hell b.hell])
```

## Modell

```python
def between(a, b, k, node, run):
    """What holds from the Key a to the Key b, at k."""
    x, y = key_value(a, node, run), key_value(b, node, run)
    if not along(x):
        return x
    u = share(k - at(a), at(b) - at(a))
    w = curved(b, u)
    return apply_operator('+', [apply_operator('*', [apply_operator('-', [1.0, w]), x]), apply_operator('*', [w, y])])    # as lerp (FADE-18)
```
