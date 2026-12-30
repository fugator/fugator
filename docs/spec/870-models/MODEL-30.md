---
type: rule
id: MODEL-30
title: "Das Bild eines Teils"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-30 Das Bild eines Teils

> `image` ist der Platz des Bildes zur Grundfarbe in `images`, oder −1, wenn der Teil keines hat oder es fehlt; jedes Bild hat die Größe seiner Datei.

Satz N30 ([[ADR-0200]]). Ein Bild steht in der Datei oder neben ihr. Fehlt es, behält der Teil seine Farbe; in `images` steht es dann nicht. Gezählt wird unter den Bildern, die ankommen ([[MODEL-40]]): `haar.png` fehlt, und `falten.png` zeigt kein Teil:

```pycon
>>> parts = ['fell.png', 'auge.png', 'haar.png', None]
>>> images = pictures_of(parts, ['falten.png', 'fell.png', 'haar.png', 'auge.png'], ['falten.png', 'fell.png', 'auge.png'])
>>> [image_of(name, images) for name in parts]
[0, 1, -1, -1]
```

Seine Größe ist die der Datei, denn eine Figur gehört zu keinem Ausgang ([[FILE-27]]):

```fuga clean value=3x1
(Model puppe :file "puppe.fbx")
(let [m (model puppe)] (match (at m.images 0) ((Some b) (size-of b)) ((None) (pixels 1 1))))
;; @ 0 puppe (Model :images [(Image :size 3 1)])
```

## Modell

```python
def image_of(name, images):
    """The place of the picture of a part in images; None: the part has none."""
    return images.index(name) if name in images else -1
```
