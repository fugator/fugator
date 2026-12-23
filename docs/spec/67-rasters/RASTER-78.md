---
type: rule
id: RASTER-78
title: "Texel-Typen"
status: decided
decisions:
  - "[[ADR-0111]]"
---
# RASTER-78 Texel-Typen

> Texel-Typen sind `Int`, `Float`, `Bool`, `Vec2`, `Vec3`, `IVec2`, `IVec3`, `Color`, Enums ohne Payload und Records, deren Felder alle Texel-Typen sind.

Satz N11 zu Punkt W1 ([[ADR-0111]], ohne Karte). [[RASTER-31]] nennt sie in einer Klammer, „feste Größe aus Zahlen, Enums ohne Payload“; `Bool` hat in [[RASTER-50]] sein Format, Vektoren und Farben haben feste Größe aus Zahlen, und Records als Texel nennen [[RASTER-07]] und [[RASTER-08]]. Dieselbe Liste gilt für Pools auf der GPU ([[COLL-15]]); was etwas anderes dort ist, sagt [[GPU-75]].

```fuga clean value=2x1[1;1] size=2x1
(generate (rel 1.0) (fn [p] 1))
```

```fuga clean value=2x1[true;false] size=2x1
(generate (rel 1.0) (fn [p] (= p.px.x 0)))
```

```fuga clean value=2x1[(Hell);(Dunkel)] size=2x1
(defenum Look (Hell) (Dunkel))
(generate (rel 1.0) (fn [p] (if (= p.px.x 0) (Hell) (Dunkel))))
```

```pycon
>>> def texels(text):
...     return show_value(run_ticks(read(text), 1, (2, 1))[0][0])
>>> texels('(generate (rel 1.0) (fn [p] p.uv))')
'2x1[(0.25 0.5);(0.75 0.5)]'
>>> texels('(generate (rel 1.0) (fn [p] p.px))')
'2x1[(0 0);(1 0)]'
>>> texels('(generate (vox 1 1 1) (fn [p] p.uvw))')
'1x1x1[(0.5 0.5 0.5)]'
>>> texels('(generate (vox 1 1 1) (fn [p] p.size))')
'1x1x1[(1 1 1)]'
>>> texels('(generate (vox 1 1 1) (fn [p] (rgb 1.0 0.5 0.25)))')
'1x1x1[(1.0 0.5 0.25 1.0)]'
```

Ein Record ist einer, wenn alle seine Felder es sind, auch über einen Record im Feld:

```fuga clean value=2x1[0.25;0.75] size=2x1
(defenum Art (Fest) (Lose))
(defrecord Lage (pos Vec2) (art Art))
(defrecord Teilchen (lage Lage) (alter Float))
(let [r (generate (rel 1.0) (fn [p] (Teilchen :lage (Lage :pos p.uv :art (Lose)) :alter 0.0)))]
  r.lage.pos.x)
```

```fuga finding=E-TYP-09@3 size=2x1
(defrecord Lage (pos Vec2) (name (Option Int)))
(defrecord Teilchen (lage Lage) (alter Float))
(generate (rel 1.0) (fn [p] (Teilchen :lage (Lage :pos p.uv :name (None)) :alter 0.0)))
```

`Duration`, `ShowTime`, `Id`, `StrokeId` und `Unit` sind keine:

```fuga finding=E-TYP-09@1 size=2x1
(generate (rel 1.0) (fn [p] (seconds 1.0)))
```

`Quat`, `Pose` und `Hit` sind Records der Bibliothek ([[POSE-02]], [[POSE-05]], [[POSE-14]]) und nach dem Satz Texel-Typen, denn ihre Felder sind es:

```fuga clean value=2x1[1.0;1.0] size=2x1
(let [r (generate (rel 1.0) (fn [p] (pose)))]
  r.scale)
```

## Modell

```python
TEXEL_TYPES.extend([INT, FLOAT, BOOL, *(Con(name) for name in ('Vec2', 'Vec3', 'IVec2', 'IVec3', 'Color'))])
```
