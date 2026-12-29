---
type: rule
id: LAG-24
title: "Alle Islands im Bildtakt"
status: decided
decisions:
  - "[[ADR-0181]]"
implementation: "`paced` in [[68-lag]]: Es gibt nur eine Uhr für den Bildtakt"
---
# LAG-24 Alle Islands im Bildtakt

> Eine Island mit `:tick :display` rechnet im selben Takt wie `main`.

Satz B4 ([[ADR-0181]]). So gibt es in einem Programm nur einen Bildtakt. Auch was hinter `:rate` steht, gilt für sie:

```pycon
>>> text = """(Venue Foyer (Output wand :display 1 {}))
... (defisland bild :tick :display :out [(n Int :init 0)]
...   (let [n (+ (prev n 0) 1)] (send n -> n) [(seconds now) n]))
... (output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
... (seconds now)
... ;; @ 0 wand :shows 144"""
>>> [(round(144 * t), n) for t, n in island_values(text.format(''), 'bild', 3)]
[(0, 1), (1, 2), (2, 3)]
>>> [t for t, n in island_values(text.format(''), 'bild', 3)] == island_values(text.format(''), 'main', 3)
True
>>> [(round(30 * t), n) for t, n in island_values(text.format(':rate 30'), 'bild', 3)]
[(0, 1), (1, 2), (2, 3)]
```
