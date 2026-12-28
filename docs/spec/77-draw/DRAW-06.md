---
type: rule
id: DRAW-06
title: "Eckpunkte einer Kurve"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-06 Eckpunkte einer Kurve

> Der Eckpunkt einer Kurve ist `Vec2`, `Vec3` oder ein Record mit dem Feld `pos` von einem dieser Typen.

Satz N49, aus N2 von [[ADR-0092]] ([[ADR-0094]], F15). Er löst den Kasten `curve-vertices` ab, an dem das Modell bis hierher anhielt. Eine Kurve aus `Vec3`:

```fuga clean value=1
(let [k (curve [(vec3 0.0 0.0 1.0) (vec3 1.0 0.0 1.0) (vec3 2.0 0.0 1.0) (vec3 3.0 0.0 1.0)])] 1)
```

Ein Record mit `pos` vom Typ `Vec3`, auch mit weiteren Feldern, etwa dem Druck des Stifts; so ist `(Curve PenSample)` aus [[SRC-04]] erlaubt, denn `PenSample` hat `pos` vom Typ `Vec2`:

```fuga clean value=1
(defrecord Punkt (pos Vec3) (druck Float))
(defop eins [(k (Curve Punkt))] -> Int 1)
(eins (curve [(Punkt :pos (vec3 0.0 0.0 1.0) :druck 1.0)]))
```

Auch ein Record, der gegen [[REC-13]] klein heißt, ist ein Typ und kein Typparameter; ohne `pos` ist er kein Eckpunkt:

```fuga finding=E-NAME-04@1,E-ZEICHNEN-01@2
(defrecord punkt (x Int))
(let [k (curve [(punkt :x 1)])] 1)
```

Ein Typparameter steht für den Eckpunkt, den der Aufruf bringt:

```fuga clean value=1
(defop eins [(k (Curve t))] -> Int 1)
(eins (curve [(vec2 0.0 0.0)]))
```

## Modell

Der Prüfer liest das Feld `pos` aus der Definition des Records: Eine Signatur kann vor den Feldern stehen, deren Typen er noch bestimmt. Er liest dort nur einen Typ, der ein Name ist, wie `Vec2` und `Vec3` es sind; eine Kurve des Records selbst, `(pos (Curve P))`, fragte sonst wieder nach `P`.

```python
def vertex_named(typ, t):
    """Is this type a vertex of a curve or a mesh (DRAW-17), or does it stand for one a call brings (a type variable)?"""
    typ = seen(typ, t)
    if typ == ANY or typ in (VEC2, VEC3) or stands_for_any(typ, t):
        return True
    if is_record(typ, t):
        return any(f.text == 'pos' and is_name(written) and seen(type_from(written, t), t) in (VEC2, VEC3)
                   for f, written, options in defined_in(t.facts).records[typ.name][1])
    return (fields_in(typ, t) or {}).get('pos') in (VEC2, VEC3)      # a record of the library has its fields already
```
