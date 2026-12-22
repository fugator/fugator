---
type: rule
id: DRAW-50
title: "Die Tiefe aus dem Ziel"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "`canvas_from` in [[DRAW-22]]."
---
# DRAW-50 Die Tiefe aus dem Ziel

> Mit `:depth true` und `:into` beginnt jeder Probepunkt mit der Tiefe aus dem Feld `depth` des Ziels in seinem Texel.

Satz N35c ([[ADR-0094]]). Zuerst das Dreieck aus [[DRAW-21]] mit `:depth true`, Tiefe 8; dann ein rotes Dreieck bei z = −1, Tiefe 9, über das ganze Ziel, mit `:into` und `:depth true`: Es deckt nur, wo das Ziel tiefer ist. Im Texel unten rechts deckte vorher nichts, seine Tiefe ist `far`, und dort wird es rot. In den Texeln an der Diagonalen beginnen alle 16 Probepunkte mit der Tiefe 8 des Texels, auch die 10, die das erste Dreieck nicht deckte; dort mischt das rote nicht:

```pycon
>>> zweimal = '''(let [z (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
...   (draw (mesh [(vec3 -4.0 -4.0 -1.0) (vec3 8.0 -4.0 -1.0) (vec3 -4.0 8.0 -1.0)]) :into z :depth true
...     :fragment (fn [f i] (rgb 1.0 0.0 0.0))))'''
>>> picture(zweimal, 2, 2)
'(:depth 2x2[8.0;8.0|8.0;9.0] :color 2x2[(1.0 1.0 1.0 1.0);(0.375 0.375 0.375 0.375)|(0.375 0.375 0.375 0.375);(1.0 0.0 0.0 1.0)])'
```

Die Tiefe aus `:into` ist auch die des Ergebnisses, wo nichts näher liegt. Ohne `:depth true` beginnt das Ziel mit den Feldern von `z`, `depth` eingeschlossen; die `Color` mischt in das Feld `color`, ohne Tiefentest, und `depth` bleibt, wie es ist ([[DRAW-91]]). Das rote Dreieck deckt dieselben Probepunkte wie das weiße; an der Diagonalen beginnen alle 16 mit dem Grau des Texels, und Rot deckt 6 davon:

```pycon
>>> zweimal = '''(let [z (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :depth true :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
...   (draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :into z :fragment (fn [f i] (rgb 1.0 0.0 0.0))))'''
>>> picture(zweimal, 2, 2)
'(:depth 2x2[8.0;8.0|8.0;1000.0] :color 2x2[(1.0 0.0 0.0 1.0);(0.609375 0.234375 0.234375 0.609375)|(0.609375 0.234375 0.234375 0.609375);(0.0 0.0 0.0 0.0)])'
```
