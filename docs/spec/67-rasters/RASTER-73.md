---
type: rule
id: RASTER-73
title: "Was hinter :resize nicht stehen kann"
status: decided
diagnostic: E-GROESSE-03
decisions:
  - "[[ADR-0104]]"
---
# RASTER-73 Was hinter `:resize` nicht stehen kann

> Ein anderer Wert hinter `:resize` ist `E-GROESSE-03`, ebenso `:resize` an einer Zelle, in der kein Raster liegt.

Satz S25 aus F9 ([[ADR-0104]], ohne Karte; beantwortet [[NR-82]]). `:linear` ist die Vorgabe ohne `:resize` ([[RASTER-58]]) und kein Wort von `sample`; ein Name ist kein Keyword, auch wenn er an eines gebunden ist:

```fuga finding=E-GROESSE-03@1 size=2x1
(let [s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize :linear)]
  s)
```

```fuga finding=E-GROESSE-03@2 size=2x1
(let [art :nearest
      s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize art)]
  s)
```

Eine Zahl, eine Farbe oder ein Fall ist kein Raster:

```fuga finding=E-GROESSE-03@1
(let [s (prev s 0.0 :resize :nearest)]
  s)
```

```fuga finding=E-GROESSE-03@1
(let [s (prev s (rgb 1.0 0.0 0.0) :resize :reset)]
  s)
```

```fuga finding=E-GROESSE-03@2
(defenum Ampel (Rot) (Gelb) (Gruen))
(let [s (prev s (Rot) :resize :nearest)]
  s)
```

Wo der Prüfer nicht sieht, dass in der Zelle kein Raster liegt, etwa bei einer Liste, hält das Modell an (Kasten `raster-signatures` in [[67-rasters]]); ein Raster in einer Liste geht:

```fuga clean open=raster-signatures
(let [s (prev s (list 1.0) :resize :nearest)]
  s)
```

```fuga clean value=[2x1[1.0;1.0]] size=2x1
(let [s (prev s (list (generate (rel 1.0) (fn [p] 1.0))) :resize :nearest)]
  s)
```

## Modell

```python
RESIZES = (':nearest', ':reset')
NO_RASTER = ('Int', 'Float', 'Bool', 'String', 'Keyword', 'Vec2', 'Vec3', 'IVec2', 'IVec3', 'Color')


@rule('RASTER-73')
def resize_fault(facts):
    t = typing(facts)
    for node in facts.notes.get('resizes', []):
        r, cell = node.items[4], final_type(node.items[2], t)
        if not (is_keyword(r) and r.text in RESIZES):
            yield Finding('E-GROESSE-03', r.line, f'hinter :resize steht :nearest oder :reset, nicht {text_of(r)}')
        elif isinstance(cell, Con) and not cell.args and cell.name in NO_RASTER or is_enum(cell, t):
            yield Finding('E-GROESSE-03', node.line, f':resize an einer Zelle, in der kein Raster liegt, sondern {show_type(cell)}')
```
