---
type: rule
id: DEVICE-37
title: "Vor der ersten Nachricht"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-37 Vor der ersten Nachricht

> Vor der ersten Nachricht ist `level` 0.0, `audio` still, `held` falsch oder leer und `image` durchsichtig.

Satz N37 zu F2 ([[ADR-0124]]). Was ein Gerät von selbst mitbringt, braucht kein `:init`; ein `:init` am Leser gilt trotzdem ([[PORT-07]]). `audio` zeigt [[DEVICE-20]], das Bild [[DEVICE-34]].

```fuga clean value=0.0,0.0
(AudioIn mic)
(port mic level)
```
```fuga clean value=false,false
(Gpio knopf :pin 17)
(port knopf held)
```
```fuga clean value=0
(Keyboard tasten)
(Touch tisch)
(+ (count (port tasten held)) (count (port tisch held)))
```
```fuga clean value=0.5,0.5
(AudioIn mic)
(port mic level :init 0.5)
```

## Modell

```python
def no_image(tree):
    """The start value of the image of a Camera: a form no program can write."""
    return Seq('(', (hidden('Bild{leer}'), *(hidden(str(n)) for n in image_size(tree) or (1, 1))), 0)


@form('Bild{leer}')
def eval_no_image(node, env, run):
    size = tuple(int(n.text) for n in node.items[1:])
    return Raster(size, (Color((0.0,) * 4),) * math.prod(size))
```
