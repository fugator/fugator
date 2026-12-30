---
type: rule
id: MODEL-08
title: "`Model`"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-08 `Model`

> Die Bibliothek hat den Record `Model` mit den Feldern `joints` vom Typ `(List Joint)`, `motions` vom Typ `(List Motion)`, `parts` vom Typ `(List Part)` und `images` vom Typ `(List (Texture Color))`.

Satz N8 ([[ADR-0200]]). Alles, was in der Datei steht, als gewöhnliche Listen: Gelenke, Bewegungen, Teile und Bilder. Ein Bild rechnet wie jedes andere ([[RASTER-23]]):

```fuga clean value=gpu[1.0]
(Model puppe :file "puppe.fbx")
(let [m (model puppe)
      b (or-else (at m.images 1) (fill (pixels 1 1) (rgb 0.0 0.0 0.0)))
      c (texel b (ivec2 0 0))]
  c.r)
;; @ 0 puppe (Model :images [(Image :size 2 1) (Image :size 1 1)])
```

```fuga finding=E-TYP-11@2
(Model puppe :file "puppe.fbx")
(let [m (model puppe)] m.knochen)
```

Eine Zeile des Drehbuchs nennt nur, was sie braucht; anderes als ein `Model` lehnt sie ab:

```pycon
>>> text_of(written_out_model(read('(Model)')[0]))
'(Model :joints (list Joint) :motions (list Motion) :parts (list Part) :images (list (Texture Color)))'
>>> written_out_model(read('1\n\n(Model)')[1]).line
3
>>> for line in ('(Modell)', '1', '(Model :knochen [])', '(Model :images [(Video)])'):
...     try:
...         written_out_model(read(line)[0])
...     except ValueError as wrong:
...         print(wrong)
(Modell)
1
(Model :knochen [])
(Video)
```

Ob ein Wert ein `Model` ist, entscheidet sein Name:

```pycon
>>> [has_type(value, 'Model', ()) for value in (Record('Model', ()), Record('Joint', ()), 1)]
[True, False, False]
```

## Modell

```python
library_record('Model', {'joints': list_type(Con('Joint')), 'motions': list_type(Con('Motion')), 'parts': list_type(Con('Part')),
                         'images': list_type(Con('Texture', (COLOR,)))})
HOLDS['Model'] = lambda value, args, holds: isinstance(value, Record) and value.name == 'Model'
```
