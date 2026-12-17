---
type: rule
id: LIB-40
title: "`Lerp` für Vektoren und Farben"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-40 `Lerp` für Vektoren und Farben

> Die Bibliothek hat Instanzen von `Lerp` für `Vec2`, `Vec3` und `Color`, die je Komponente rechnen wie die für `Float`.

Satz N40 zu P16 ([[ADR-0088]]): je Komponente nach der Formel von [[FADE-18]]; für `IVec2` und `IVec3` keine, wie für `Int` ([[FADE-19]]). Damit blendet `xfade` auch Farben und Lagen über ([[63-transitions]]).

```fuga clean value=0.5
(let [c (lerp (rgb 1 0 0) (rgb 0 0 1) 0.5)] c.b)
```

```fuga clean value=1.0
(let [v (lerp (vec2 0.0 0.0) (vec2 2.0 4.0) 0.25)] v.y)
```

```fuga finding=E-TYP-12@1
(lerp (ivec2 0 0) (ivec2 2 4) 0.5)
```

## Modell

```python
LIBRARY_INSTANCES.extend([('Lerp', 'Vec2'), ('Lerp', 'Vec3'), ('Lerp', 'Color')])
```
