---
type: rule
id: FINITE-20
title: "Ein Dreieck mit einer Ecke, die nicht endlich ist"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "`triangle_part` und `oriented` in [[DRAW-41]]"
---
# FINITE-20 Ein Dreieck mit einer Ecke, die nicht endlich ist

> Ein Dreieck, von dem eine Ecke in der Welt nicht endlich ist oder nach dem Schnitt an `near` und `far` auf keinen endlichen Punkt abgebildet wird, deckt nichts.

Satz N45 zu P9 ([[ADR-0162]]): Liegt eine Ecke im Unendlichen oder ist sie NaN, gibt es kein Inneres.

```pycon
>>> weiss = ':fragment (fn [f i] (rgb 1.0 1.0 1.0))'
>>> [picture(f'(draw (mesh [(vec2 -1.0 1.0) (vec2 {x} 1.0) (vec2 -1.0 -1.0)]) {weiss})', 2, 2) for x in ('1.0', '(/ 1.0 0.0)', '(/ 0.0 0.0)')]
['2x2[1.0;0.375|0.375;0.0]', '2x2[0.0;0.0|0.0;0.0]', '2x2[0.0;0.0|0.0;0.0]']
```

Von vielen Instanzen fehlt nur die, deren Lage kaputt ist:

```pycon
>>> viele = '''(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) :instances [(vec2 0.0 0.0) (vec2 {} 0.0)]
...   :vertex (fn [v i] (+ v i)) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))'''
>>> [picture(viele.format(x), 2, 2) for x in ('1.0', '(/ 0.0 0.0)')]
['2x2[1.0;1.0|0.375;0.375]', '2x2[1.0;0.375|0.375;0.0]']
```

„Nach dem Schnitt“, weil ein Dreieck, das hinter die Kamera reicht, dort geschnitten wird und davor weiter deckt ([[DRAW-41]]). Hier liegt eine Ecke genau in der Tiefe der Kamera, also auf keinem Punkt des Bilds; geschnitten wird vorher:

```pycon
>>> weiss = ':fragment (fn [f i] (rgb 1.0 1.0 1.0))'
>>> picture(f'(draw (mesh [(vec3 -1.0 1.0 0.0) (vec3 1.0 1.0 0.0) (vec3 -1.0 -1.0 8.0)]) {weiss})', 4, 4)
'4x4[1.0;1.0;1.0;0.375|1.0;1.0;0.375;0.0|1.0;0.375;0.0;0.0|0.375;0.0;0.0;0.0]'
```
