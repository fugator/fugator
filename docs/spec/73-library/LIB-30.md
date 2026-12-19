---
type: rule
id: LIB-30
title: "Vektoren"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-30 Vektoren

> Die Bibliothek hat die Typen `Vec2` und `Vec3` mit Komponenten vom Typ `Float` und `IVec2` und `IVec3` mit Komponenten vom Typ `Int`.

Satz N30 zu P11 ([[ADR-0088]]). Was ein Programm über einen Vektor schreibt, liest der Prüfer mit diesen Typen; `Vec4` gibt es nicht (P11).

```fuga clean value=2.0
(defop y-von [(v Vec2)] -> Float v.y)
(y-von (vec2 1.0 2.0))
```

```fuga finding=E-TYP-09@2
(defop y-von [(v Vec2)] -> Float v.y)
(y-von (ivec2 1 2))
```

Ein Typ eines anderen Moduls, der `Vec2` heißt, verdeckt den der Bibliothek nur in seinem Modul ([[MOD-30]]); hier meint `Vec2` den der Bibliothek:

```fuga clean value=2.0
(module haupt)
(use fx :as f)
(defop y-von [(v Vec2)] -> Float v.y)
(y-von (vec2 1.0 2.0))
;; ---
(module fx)
(defrecord Vec2 (x Float))
```

## Modell

```python
VEC2, VEC3, IVEC2, IVEC3, COLOR = (Con(n) for n in ('Vec2', 'Vec3', 'IVec2', 'IVec3', 'Color'))
COMPONENTWISE.update({'Vec2': (FLOAT, 2), 'Vec3': (FLOAT, 3), 'IVec2': (INT, 2), 'IVec3': (INT, 3)})
LIBRARY_TYPES.update({'Vec2': VEC2, 'Vec3': VEC3, 'IVec2': IVEC2, 'IVec3': IVEC3, 'Color': COLOR})
```
