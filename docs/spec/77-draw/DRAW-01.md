---
type: rule
id: DRAW-01
title: "Die Kurve"
status: decided
decisions:
  - "[[ADR-0092]]"
---
# DRAW-01 Die Kurve

> Eine Kurve ist ein unveränderlicher Wert wechselnder Größe; ihr Typ nennt den Eckpunkt: `(Curve S)`.

Satz N1 ([[ADR-0092]], im Wortlaut des Nachtrags vom 19.12.2026, 12:20 UTC). Der Typ nennt den Eckpunkt, hier `Vec2`:

```fuga clean value=()
(defrecord Spur (k (Curve Vec2)) (breite Float))
(nothing)
```

Eine Kurve aus `Vec2` ist keine Kurve aus `Vec3`:

```fuga finding=E-TYP-09@2
(defop eins [(k (Curve Vec2))] -> Int 1)
(eins (curve [(vec3 0.0 0.0 0.0)]))
```

```fuga clean value=1
(defop eins [(k (Curve Vec2))] -> Int 1)
(eins (curve [(vec2 0.0 0.0) (vec2 1.0 1.0)]))
```

Wechselnder Größe: Kurven mit verschieden vielen Eckpunkten haben denselben Typ, und ein `if` kann beide geben:

```fuga clean
(let [t (+ (prev t 0) 1)]
  (if (= t 1) (curve [(vec2 0.0 0.0)]) (curve [(vec2 0.0 0.0) (vec2 1.0 1.0)])))
```

Im ersten Tick hat die Kurve einen Eckpunkt, im zweiten zwei:

```pycon
>>> [show_value(v) for v, _ in run_ticks(read('(let [t (+ (prev t 0) 1)] (if (= t 1) (curve [(vec2 0.0 0.0)]) (curve [(vec2 0.0 0.0) (vec2 1.0 1.0)])))'), 2)]
['curve[(0.0 0.0)]', 'curve[(0.0 0.0)|(1.0 1.0)]']
```

Ein Pool trägt Werte fester Größe ([[COLL-15]]), also keine Kurven:

```fuga finding=E-TYP-09@1
(count (pool (Curve Vec2) :capacity 2 :domain :cpu))
```

Unveränderlich: Keine Form ändert eine Kurve. Ob zwei Kurven gleich sind, sagt das Paket nicht; `=` an einer Kurve kennt nur die Bibliothek ([[IFACE-07]]), und dort hält das Modell an:

```fuga clean open=library
(let [k (curve [(vec2 0.0 0.0)])]
  (= k k))
```

## Modell

```python
WITH_ONE_TYPE.append(CURVE)
EQUALITY.append(lambda typ, node, t: ONLY_LIBRARY if typ.name == CURVE else None)
```
