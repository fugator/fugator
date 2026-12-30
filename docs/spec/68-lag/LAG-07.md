---
type: rule
id: LAG-07
title: "Was verspätet heißt"
status: decided
decisions:
  - "[[ADR-0181]]"
---
# LAG-07 Was verspätet heißt

> Verspätet ist ein Bild, wenn bis zum nächsten Bild des Schirms schon ein neueres fertig ist, und ein Klang-Block, wenn er fertig wird, nachdem er zu hören gewesen wäre.

Satz R7 ([[ADR-0181]]). [[EFFECT-10]] sagt, dass die Runtime von einem verspäteten Tick nur Bilder und Klang-Blöcke verwirft, und nicht, was verspätet heißt. Hieße es „später als seine Zeit“, zeigte eine Island unter Überlast gar kein Bild mehr, denn sie ist dann immer spät. So bleibt das Bild und wird nur langsamer, wie 6.6 es an seinem Beispiel sagt („Das Bild wird langsamer, bleibt aber“), und nach einem Hänger blitzen die nachgeholten Bilder nicht auf.

Hier zeigt ein Schirm alle 17 Millisekunden ein Bild. Braucht jedes Bild 38, ist keines verspätet, auch wenn jedes zu spät kommt. Werden nach einem Hänger drei kurz nacheinander fertig, sieht man nur das dritte:

```pycon
>>> schirm = range(0, 500, 17)
>>> late_pictures([38, 76, 114, 152], schirm)
[]
>>> late_pictures([100, 101, 102, 117], schirm), late_pictures([100, 101], schirm)
([0, 1], [0])
```

Ein Klang-Block, der genau dann fertig ist, wenn er zu hören ist, kommt noch zurecht:

```pycon
>>> late_blocks([4, 10, 17], [5, 10, 15])
[2]
```

## Modell

Wann ein Schirm sein nächstes Bild zeigt und ein Block zu hören ist, weiß der Host; im Lauf rechnet das Modell damit nicht.

```python
def late_pictures(ready, screen):
    """The pictures nobody sees, by their place: ready says when each was done, screen when the screen shows a new one."""
    shown = [next((s for s in screen if s >= r), math.inf) for r in ready]
    return [k for k in range(len(ready) - 1) if ready[k + 1] <= shown[k]]


def late_blocks(ready, heard):
    """The blocks that are done after they would have been heard, by their place."""
    return [k for k, (r, h) in enumerate(zip(ready, heard)) if r > h]
```
