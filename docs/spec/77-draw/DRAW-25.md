---
type: rule
id: DRAW-25
title: "Ein Enum, dessen erster Fall einen Payload hat"
status: decided
diagnostic: E-ZEICHNEN-03
decisions:
  - "[[ADR-0094]]"
---
# DRAW-25 Ein Enum, dessen erster Fall einen Payload hat

> Ein neues Ziel aus einem Enum, dessen erster Fall einen Payload hat, ist `E-ZEICHNEN-03`.

Satz N17b ([[ADR-0094]]): Ein leeres Texel hätte keinen Wert für den Payload.

```fuga finding=E-ZEICHNEN-03@3,E-ZEICHNEN-08@3 size=2x2
(defenum Art (Mit (n Int)) (Ohne))
(defrecord Probe (art Art))
(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] (Probe :art (Ohne))))
```

Ein Feld aus einem Enum mit Payload trägt seit [[ADR-0104]] kein Raster, gleich welcher Fall den Payload hat; das ist dazu `E-ZEICHNEN-08` ([[DRAW-86]]). Hat erst der zweite Fall einen Payload, ist es kein `E-ZEICHNEN-03`, aber `E-ZEICHNEN-08`:

```fuga finding=E-ZEICHNEN-08@3 size=2x2
(defenum Art (Ohne) (Mit (n Int)))
(defrecord Probe (art Art))
(let [b (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] (Probe :art (Mit 3))))]
  1)
```

Ohne Payload ist es gültig, und das leere Texel trägt den ersten Fall ([[DRAW-24]]):

```fuga clean value=2x2[(Mit);(Ohne)|(Ohne);(Ohne)] size=2x2
(defenum Art (Ohne) (Mit))
(defrecord Probe (art Art))
(let [b (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :blend :replace :fragment (fn [f i] (Probe :art (Mit))))]
  b.art)
```

`draw-strokes` macht dasselbe Ziel wie `draw` ([[DRAW-89]]), mit denselben Fehlern:

```fuga finding=E-ZEICHNEN-03@5,E-ZEICHNEN-08@5 size=2x2
(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
(defenum Art (Mit (n Int)) (Ohne))
(defrecord Probe (art Art))
(let [a (vec2 -1.0 0.0) b (vec2 1.0 0.0)]
  (draw-strokes [(Spur :curve (curve [a a b b]) :width 1.0 :color (rgb 1.0 1.0 1.0))] :blend :replace :fragment (fn [f s] (Probe :art (Ohne)))))
```

Mit `:into` ist das Ziel nicht neu; das Raster aus Enums gibt dann ein früheres `draw`, das selbst `E-ZEICHNEN-03` ist.

Der Befund steht dann nur an diesem früheren `draw`; `E-ZEICHNEN-08` steht an beiden, denn auch mit `:into` trägt das Feld kein Raster ([[DRAW-86]]):

```fuga finding=E-ZEICHNEN-03@4,E-ZEICHNEN-08@4,E-ZEICHNEN-08@5 size=2x2
(defenum Art (Mit (n Int)) (Ohne))
(defrecord Probe (art Art))
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      z (draw m :blend :replace :fragment (fn [f i] (Probe :art (Ohne))))]
  (draw m :into z :blend :replace :fragment (fn [f i] (Probe :art (Mit 3)))))
```

## Modell

```python
@rule('DRAW-25')
def empty_enum(facts):
    t = typing(facts)
    for node, value in drawn_values(facts):
        parts = call_parts(node)
        if parts is None or ':into' in parts[1]:
            continue
        for name, typ in fields_drawn(value, t).items():
            if is_enum(typ, t) and enum_parts_first(typ, t):
                yield Finding('E-ZEICHNEN-03', node.line, f'das Feld {name} eines neuen Ziels: der erste Fall von {typ.name} hat einen Payload')


def enum_parts_first(typ, t):
    """The payload of the first case of an enum."""
    cases = defined_in(t.facts).enums[typ.name][1]
    return cases[next(iter(cases))]
```
