---
type: rule
id: MEDIA-06
title: "Einmal je Tick von show"
status: proposed
decisions:
  - "[[ADR-0165]]"
---
# MEDIA-06 Einmal je Tick von show

> Ob ein Bild eines Films oder eines Ordners da ist, stellt der Host für jeden Tick von `show` einmal fest, und das gilt für alle Ticks, die darin beginnen.

Satz 6 von [[ADR-0165]]. So reicht für jedes Bild und jeden Tick von `show` eine Zeile, damit eine Aufnahme dasselbe gibt wie der Abend ([[MEDIA-05]]), auch wenn mehrere Islands denselben Film lesen oder eine schneller rechnet als `show`. Hier rechnet `a` mit 240 Hz, also zweimal in jedem Tick von `show`; in Tick 1 fehlt Bild 25:

```pycon
>>> text = '''(Video film :file "wal.mp4" :size :original)
... (defisland a :tick 240 (texture film (seconds 1.0)))
... ;; @ 0 film (Video :fps 25 :duration 4.0 :size 1 1)
... ;; @ 1 film :late 25 :shows 24'''
>>> [value.texels[0].channels[0] for value in island_values(text, 'a', 6)]
[25.0, 25.0, 24.0, 24.0, 25.0, 25.0]
```

## Modell

```python
def at_show(time):
    """The tick of show in which this time lies."""
    return time // SHOW.begins(1)
```
