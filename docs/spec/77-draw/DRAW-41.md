---
type: rule
id: DRAW-41
title: "Was ein Dreieck deckt"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-41 Was ein Dreieck deckt

> Ein Dreieck deckt, von der Kamera abgebildet, die Probepunkte in seinem Inneren und auf seinen oberen und linken Kanten; was davon eine Tiefe unter `near` oder über `far` hat, deckt nichts.

Satz N28, aus N21 von [[ADR-0092]] ([[ADR-0094]], P3, P9). Die Regel „oben links“ von Direct3D und Vulkan, im Raum des Ziels: Von zwei Dreiecken mit gemeinsamer Kante gehört ein Punkt auf ihr genau einem. In welchen Schritten das Modell in `Float` rechnet, sagt [[ADR-0094]], P22 Nr. 1. Das Dreieck aus [[DRAW-21]] hat 4 Probepunkte auf seiner Diagonalen, einer rechten Kante, und deckt sie nicht; das zweite Dreieck daneben, für das sie eine linke Kante ist, deckt sie, und zusammen decken beide das Ziel ganz:

```pycon
>>> weiss = ':fragment (fn [f i] (rgb 1.0 1.0 1.0))'
>>> picture(f'(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)]) {weiss})', 2, 2)
'2x2[1.0;0.375|0.375;0.0]'
>>> picture(f'(draw (mesh [(vec2 1.0 1.0) (vec2 1.0 -1.0) (vec2 -1.0 -1.0)]) {weiss})', 2, 2)
'2x2[0.0;0.625|0.625;1.0]'
>>> picture(f'(draw (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0) (vec2 1.0 1.0) (vec2 1.0 -1.0) (vec2 -1.0 -1.0)]) {weiss})', 2, 2)
'2x2[1.0;1.0|1.0;1.0]'
```

Damit das auch gilt, wo die Lagen im Raum des Ziels nicht genau in binary32 aufgehen, rechnet das Modell die Kantenfunktionen genau, aus den Ecken und dem Probepunkt, wie binary32 sie gibt, und schneidet eine Kante an `near` oder `far` von ihrer Ecke aus, die bleibt (eine Verfeinerung von P9 in [[ADR-0094]]). Ein Quadrat aus zwei Dreiecken auf 16 × 9 deckt in der Mitte jeden Probepunkt, auch die auf seiner Diagonalen ([[RASTER-12]]):

```pycon
>>> bild = run_ticks(read('(draw (mesh [(vec2 -1.0 -1.0) (vec2 1.0 -1.0) (vec2 -1.0 1.0) (vec2 1.0 -1.0) (vec2 1.0 1.0) (vec2 -1.0 1.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0)))'), 1, (16, 9))[0][0]
>>> [c.channels[3] for c in bild.texels[4 * 16:5 * 16]]
[0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.5, 0.0, 0.0, 0.0]
```

Welche Seite der Kamera zugewandt ist, zählt nicht: Dieselben Ecken in anderer Folge decken dasselbe.

```pycon
>>> weiss = ':fragment (fn [f i] (rgb 1.0 1.0 1.0))'
>>> picture(f'(draw (mesh [(vec2 -1.0 -1.0) (vec2 1.0 1.0) (vec2 -1.0 1.0)]) {weiss})', 2, 2)
'2x2[1.0;0.375|0.375;0.0]'
```

Abgebildet von der Kamera: Dasselbe Dreieck bei z = −8 ist doppelt so weit weg, halb so groß und zur Mitte gerückt:

```pycon
>>> weiss = ':fragment (fn [f i] (rgb 1.0 1.0 1.0))'
>>> picture(f'(draw (mesh [(vec3 -1.0 1.0 -8.0) (vec3 1.0 1.0 -8.0) (vec3 -1.0 -1.0 -8.0)]) {weiss})', 2, 2)
'2x2[0.25;0.0625|0.0625;0.0]'
```

Ein Dreieck, das hinter die Kamera reicht, wird an der Ebene von `near` geschnitten; was davor liegt, deckt es. Hier liegt die Ecke unten links bei z = 12, hinter dem Auge bei z = 8. Die Kanten zu ihr laufen links unten aus dem Bild, die eine entlang der Diagonalen; im Bild deckt das Dreieck dieselben Punkte wie das aus [[DRAW-21]] bei z = 0:

```pycon
>>> weiss = ':fragment (fn [f i] (rgb 1.0 1.0 1.0))'
>>> picture(f'(draw (mesh [(vec3 -1.0 1.0 0.0) (vec3 1.0 1.0 0.0) (vec3 -1.0 -1.0 12.0)]) {weiss})', 4, 4)
'4x4[1.0;1.0;1.0;0.375|1.0;1.0;0.375;0.0|1.0;0.375;0.0;0.0|0.375;0.0;0.0;0.0]'
```

Eine Kante, die bei `far` endet, schneidet das Modell von ihrer Ecke aus, die bleibt (P22 Nr. 1); so liegt der Schnitt bei `far`, auch wo die andere Ecke sehr weit dahinter liegt. Hier liegt die untere Ecke 10¹⁸ hinter dem Auge; die Kanten zu ihr enden bei `far` weit unter dem Ziel, bei y ≈ 4.46, und was davor liegt, deckt das ganze Ziel von 1 × 1. Liegt eine Ecke genau auf `far` und die nächste dahinter, ist der Schnitt die Ecke selbst und zählt einmal: Das zweite Dreieck hat die Ecke (250, −250, −992) bei der Tiefe 1000, die Ecke (−500, −500, −1992) dahinter, und deckt unter der Diagonalen 6 der 16 Probepunkte; die 4 auf ihr nicht, denn dort ist sie weder eine obere noch eine linke Kante:

```pycon
>>> weiss = ':fragment (fn [f i] (rgb 1.0 1.0 1.0))'
>>> picture(f'(draw (mesh [(vec3 -1.0 1.0 0.0) (vec3 1.0 1.0 0.0) (vec3 0.0 -1000000000000000000.0 -1000000000000000000.0)]) {weiss})', 1, 1)
'1x1[1.0]'
>>> picture(f'(draw (mesh [(vec3 -1.0 1.0 0.0) (vec3 250.0 -250.0 -992.0) (vec3 -500.0 -500.0 -1992.0)]) {weiss})', 1, 1)
'1x1[0.375]'
```

Auf einer Kante heißt genau auf ihr, auch an einer Ecke und bei einer Kante, die kürzer ist als der Abstand zweier Probepunkte. Die Lage (−0.25, 0.25) liegt auf 1 × 1 auf dem Probepunkt (0.375, 0.375) ([[CAM-08]]). Das erste Dreieck hat dort seine Ecke oben links: Seine obere und seine linke Kante, je 2⁻²⁰ lang im Raum des Ziels, treffen sich auf dem Probepunkt, und es deckt ihn, 1 der 16. Das zweite ist dasselbe, gespiegelt; dort treffen sich seine untere und seine rechte Kante, und es deckt nichts:

```pycon
>>> weiss = ':fragment (fn [f i] (rgb 1.0 1.0 1.0))'
>>> picture(f'(draw (mesh [(vec2 -0.25 0.25) (vec2 -0.2499980926513671875 0.25) (vec2 -0.25 0.2499980926513671875)]) {weiss})', 1, 1)
'1x1[0.0625]'
>>> picture(f'(draw (mesh [(vec2 -0.25 0.25) (vec2 -0.2500019073486328125 0.25) (vec2 -0.25 0.2500019073486328125)]) {weiss})', 1, 1)
'1x1[0.0]'
```

Was vor `near` oder hinter `far` liegt, zeigt [[CAM-07]].

## Modell

```python
def triangle_part(vertices, i, view, canvas, options, run, node):
    """A triangle: it covers what it covers as the camera maps it, lies at the depth of its plane (DRAW-47) and has
    the value of DRAW-34."""
    corners = [position(v) for v in vertices]
    normal = v_cross(v_sub(corners[1], corners[0]), v_sub(corners[2], corners[0]))
    polygon = oriented([project(view, q, canvas.aspect)[:2] for q in cut(view, corners)] if all_finite(corners) else [])     # FINITE-20
    return Part(lambda x, y, e: inside_polygon(polygon, x, y), lambda e: plane_depth(view, corners, normal, e),
                triangle_value(vertices, corners, normal, i, view, canvas, options, run, node))


def cut(view, corners):
    """The triangle, where it reaches before near or behind far, cut at that plane (P9): the corners of what is left,
    in their order, each once. An edge is cut from its corner that stays, so that two triangles with this edge cut it
    at the same point."""
    polygon = list(corners)
    for bound, keep in ((view.near, lambda d: d >= view.near), (view.far, lambda d: d <= view.far)):
        out = []
        for p, q in edges(polygon):
            dp, dq = depth_of(view, p), depth_of(view, q)
            if keep(dp):
                out.append(p)
            if keep(dp) != keep(dq):
                (a, da), (b, db) = ((p, dp), (q, dq)) if keep(dp) else ((q, dq), (p, dp))
                out.append(v_add(a, v_mul(v_sub(b, a), f_div(f_sub(bound, da), f_sub(db, da)))))
        polygon = [p for k, p in enumerate(out) if p != out[k - 1]]
    return polygon


def edges(polygon):
    """The edges of a polygon, each from the corner before to its corner, in the order of the corners."""
    return [(polygon[k - 1], p) for k, p in enumerate(polygon)]


def scaled(*xs):
    """The numbers as whole numbers over one denominator, exactly: a binary32 number is a fraction with a power of two
    below, so the largest denominator is a multiple of every other."""
    ratios = [x.as_integer_ratio() for x in xs]
    d = max(q for _, q in ratios)
    return [n * (d // q) for n, q in ratios]


def oriented(polygon):
    """The polygon so that its inside has positive edge functions; [] where it has no area or a corner that is not finite.
    Exact, as the edge functions."""
    if len(polygon) < 3 or not all_finite(polygon):
        return []
    c = scaled(*[v for p in polygon for v in p])
    corners = list(zip(c[0::2], c[1::2]))
    area = sum(a[0] * b[1] - b[0] * a[1] for a, b in edges(corners))
    return [] if area == 0 else polygon if area > 0 else polygon[::-1]


def inside_polygon(polygon, x, y):
    """Each edge function at least 0, and 0 only on a top or a left edge (P3): n is the normal of the edge towards the
    inside, in the space of the target with x to the right and y downwards; a top edge has the inside below it. The edge
    functions are exact, of the corners and the probe as binary32 gives them: in Float an edge would not be the same edge
    for the two triangles that share it, and a probe on it could lie in neither."""
    for a, b in edges(polygon):
        a0, a1, b0, b1, px, py = scaled(a[0], a[1], b[0], b[1], x, y)
        n = (a1 - b1, b0 - a0)
        e = n[0] * (px - a0) + n[1] * (py - a1)
        if e < 0 or e == 0 and not (n[0] > 0 or n[0] == 0 and n[1] > 0):
            return False
    return bool(polygon)
```
