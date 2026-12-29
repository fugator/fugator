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

Satz N30 ([[ADR-0200]]). Ein Bild steht in der Datei oder neben ihr. Fehlt es, behält der Teil seine Farbe, und der Host meldet das Bild; in `images` steht es dann nicht. Die Datei nennt drei Bilder, und `haar.png` fehlt:

```pycon
>>> [image_of(name, ['fell.png', 'haar.png', 'auge.png'], ['fell.png', 'auge.png']) for name in ('fell.png', 'auge.png', 'haar.png', None)]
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
def image_of(name, named, there):
    """The place of the picture of a part in images; named: the pictures the file names, in its order, there: those the host can read."""
    images = [n for n in named if n in there]
    return images.index(name) if name in images else -1
```
