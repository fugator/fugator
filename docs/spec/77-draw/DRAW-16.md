---
type: rule
id: DRAW-16
title: "Das Mesh"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-16 Das Mesh

> Ein Mesh ist ein unveränderlicher Wert wechselnder Größe; sein Typ nennt den Eckpunkt: `(Mesh V)`.

Satz N10, aus N1 von [[ADR-0092]] ([[ADR-0094]], P1). Der Typ nennt den Eckpunkt, hier `Vec3`:

```fuga clean value=1
(let [g (mesh [(vec3 0.0 0.0 0.0) (vec3 1.0 0.0 0.0) (vec3 0.0 1.0 0.0)])] 1)
```

```fuga clean value=1
(defop eins [(g (Mesh Vec3))] -> Int 1)
(eins (mesh [(vec3 0.0 0.0 0.0) (vec3 1.0 0.0 0.0) (vec3 0.0 1.0 0.0)]))
```

Ein Mesh aus `Vec2` ist keines aus `Vec3`:

```fuga finding=E-TYP-09@2
(defop eins [(g (Mesh Vec3))] -> Int 1)
(eins (mesh [(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 0.0 1.0)]))
```

Wechselnder Größe: Meshes mit verschieden vielen Eckpunkten haben denselben Typ, und ein `if` kann beide geben. Als Feld eines Records zählt ein Mesh in einem GPU-Körper wie eine Kurve ([[GPU-28]], [[GPU-39]]):

```fuga clean
(let [t (+ (prev t 0) 1)]
  (if (= t 1) (mesh [(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 0.0 1.0)]) (mesh [(vec2 0.0 0.0)])))
```

```pycon
>>> [show_value(v) for v, _ in run_ticks(read('''(let [t (+ (prev t 0) 1)]
...   (if (= t 1) (mesh [(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 0.0 1.0)]) (mesh [(vec2 0.0 0.0)])))'''), 2, ())]
['mesh[(0.0 0.0)|(1.0 0.0)|(0.0 1.0)]', 'mesh[(0.0 0.0)]']
```

Ob zwei Meshes gleich sind, sagt das Paket ebenso wenig wie bei Kurven; `=` an einem Mesh kennt wie an einer Kurve nur die Bibliothek ([[DRAW-01]], [[IFACE-07]]), und dort hält das Modell an:

```fuga clean open=library
(let [g (mesh [(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 0.0 1.0)])]
  (= g g))
```

## Modell

```python
WITH_ONE_TYPE.append(MESH)
EQUALITY.append(lambda typ, node, t: ONLY_LIBRARY if typ.name == MESH else None)
```
