---
type: rule
id: MEDIA-06
title: "Einmal je Tick von show"
status: proposed
decisions:
  - "[[ADR-0165]]"
---
# MEDIA-06 Einmal je Tick von show

> Ob ein Bild eines Films oder eines Ordners da ist und welches stattdessen gilt, stellt der Host für jeden Tick von `show` einmal fest, und das bleibt so für alle Ticks, die darin beginnen.

Satz 6 von [[ADR-0165]]. So reicht für jedes Bild und jeden Tick von `show` eine Zeile, damit eine Aufnahme dasselbe gibt wie der Abend ([[MEDIA-05]]), auch wenn mehrere Islands denselben Film lesen oder eine schneller rechnet als `show`. Das zuletzt gezeigte Bild ([[FILE-06]]) ist darum das von vor diesem Tick, auch wenn eine Island darin schon ein späteres zeigt; und wechselt die Datei mitten darin, gilt für dieselbe Nummer im neuen Film dasselbe. Hier rechnet `a` mit 240 Hz, also zweimal in jedem Tick von `show`, und `b` mit 120 Hz; in Tick 1 fehlt Bild 26, und `b` zeigt da schon Bild 25:

```pycon
>>> text = '''(Video film :file "wal.mp4" :size :original)
... (defisland a :tick 240 (let [n (+ (prev n -1) 1)] (texture film (seconds (if (< n 2) 0.97 1.05)))))
... (defisland b :tick 120 (let [n (+ (prev n -1) 1)] (texture film (seconds (if (< n 1) 0.97 1.01)))))
... ;; @ 0 film (Video :fps 25 :duration 4.0 :size 1 1)
... ;; @ 1 film :late 26 :shows 24'''
>>> [[value.texels[0].channels[0] for value in island_values(text, name, 6)] for name in ('a', 'b')]
[[24.0, 24.0, 24.0, 24.0, 26.0, 26.0], [24.0, 25.0, 25.0, 25.0, 25.0, 25.0]]
```

Von einem Ordner fehlt „b.jpg“ in Tick 2 für beide, für `a` in zwei Ticks und für `main` in einem:

```pycon
>>> text = '''(Images bilder :folder "fotos/" :size :original)
... (defisland a :tick 240 (texture bilder 1))
... (texture bilder 1)
... ;; @ 0 bilder (Images :size 1 1 :names "a.jpg" "b.jpg")
... ;; @ 2 bilder :late "b.jpg"'''
>>> [[value.texels[0].channels[3] for value in island_values(text, name, ticks)] for name, ticks in (('a', 8), ('main', 3))]
[[1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0], [1.0, 0.0, 1.0]]
```

## Modell

```python
def at_show(time):
    """The tick of show in which this time lies."""
    return time // SHOW.begins(1)
```
