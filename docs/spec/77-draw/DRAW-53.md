---
type: rule
id: DRAW-53
title: "Was eine Röhre deckt"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-53 Was eine Röhre deckt

> Ein Strich deckt einen Probepunkt, wenn der Strahl der Kamera durch ihn die Röhre zwischen `near` und `far` trifft.

Satz N36b, aus N27 von [[ADR-0092]] ([[ADR-0094]], P9). Der Strahl trifft die Röhre eines geraden Stücks, wenn das Kleinste von `tube_gap` ([[DRAW-52]]) mit s von 0 bis 1 und t von `near` bis `far` höchstens 0 ist. Das Kleinste kommt aus der Lösung der zwei linearen Gleichungen, wo die Funktion eine Mulde hat und die Lösung im Bereich liegt, sonst aus den Rändern s = 0, s = 1, t = `near`, t = `far`, in dieser Folge (P9). Der Strich aus [[DRAW-08]] auf 8 × 2, mit der Breite 1.0 unten über die ganze Breite: An den runden Enden deckt er 15 der 16 Probepunkte. In welchen Schritten das Modell in `Float` rechnet, sagt [[ADR-0094]], P22 Nr. 4 und 5.

```pycon
>>> picture('''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (draw-strokes [(Spur :curve (curve [(vec2 -3.5 -0.5) (vec2 -3.5 -0.5) (vec2 3.5 -0.5) (vec2 3.5 -0.5)]) :width 1.0 :color (rgb 1.0 1.0 1.0))])''', 8, 2)
'8x2[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.9375;1.0;1.0;1.0;1.0;1.0;1.0;0.9375]'
```

Eine Röhre ist ein Körper im Raum und wird mit dem Abstand dünner. Ein waagrechter Strich mit der Breite 0.5 bei z = 0 deckt auf 8 × 8 die Zeilen 3 und 4 ganz; derselbe bei z = −8, doppelt so weit weg, nur ihre Hälfte:

```pycon
>>> quer = '''(defrecord Spur (curve (Curve Vec3)) (width Float) (color Color))
... (let [a (vec3 -4.0 0.0 {z}) b (vec3 4.0 0.0 {z})] (draw-strokes [(Spur :curve (curve [a a b b]) :width 0.5 :color (rgb 1.0 1.0 1.0))]))'''
>>> picture(quer.format(z=0.0), 8, 8), picture(quer.format(z=-8.0), 8, 8)
('8x8[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|1.0;1.0;1.0;1.0;1.0;1.0;1.0;1.0|1.0;1.0;1.0;1.0;1.0;1.0;1.0;1.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0]', '8x8[0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.5;0.5;0.5;0.5;0.5;0.5;0.5;0.5|0.5;0.5;0.5;0.5;0.5;0.5;0.5;0.5|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0;0.0;0.0;0.0;0.0]')
```

Was vor `near` oder hinter `far` liegt, deckt nicht: Ein Punkt bei z = 7.995 liegt mit der Tiefe 0.005 vor `near` ([[CAM-07]]).

```pycon
>>> picture('''(defrecord Spur (curve (Curve Vec3)) (width Float) (color Color))
... (let [p (vec3 0.0 0.0 7.995)] (draw-strokes [(Spur :curve (curve [p p p p]) :width 0.001 :color (rgb 1.0 1.0 1.0))]))''', 2, 2)
'2x2[0.0;0.0|0.0;0.0]'
```

Was über `far` hinausreicht, deckt nur, wo der Strahl die Röhre vor `far` trifft: Die Achse dieses Strichs liegt bei der Tiefe 1038, hinter `far`, und seine Röhre mit der Breite 100 reicht nach vorn bis 988. Auf 1 × 1 treffen die Strahlen der mittleren zwei Reihen sie vor `far`, bei `far` 31.25 über oder unter und 38 vor der Achse, also näher als 50; die der äußeren Reihen nicht. Das Kleinste liegt dort am Rand t = `far`:

```pycon
>>> picture('''(defrecord Spur (curve (Curve Vec3)) (width Float) (color Color))
... (let [a (vec3 -400.0 0.0 -1030.0) b (vec3 400.0 0.0 -1030.0)] (draw-strokes [(Spur :curve (curve [a a b b]) :width 100.0 :color (rgb 1.0 1.0 1.0))]))''', 1, 1)
'1x1[0.5]'
```

Ist `near` oder `far` NaN, liegt keine Tiefe dazwischen ([[NUM-18]]). Dann deckt ein Strich nichts, wie auch ein Dreieck nichts deckt ([[DRAW-41]]):

```pycon
>>> kamera = ':camera (camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 40.0 {} (/ 0.0 0.0))'
>>> strich = '''(defrecord Spur (curve (Curve Vec2)) (width Float) (color Color))
... (draw-strokes [(Spur :curve (curve [(vec2 -3.0 0.0) (vec2 -3.0 0.0) (vec2 3.0 0.0) (vec2 3.0 0.0)]) :width 6.0 :color (rgb 1.0 1.0 1.0))] {})'''
>>> dreieck = '(draw (mesh [(vec2 -1.0 -1.0) (vec2 1.0 -1.0) (vec2 -1.0 1.0)]) :fragment (fn [f i] (rgb 1.0 1.0 1.0)) {})'
>>> [picture(form.format(kamera.format(grenze)), 2, 2) for form in (strich, dreieck) for grenze in (':near', ':far')]
['2x2[0.0;0.0|0.0;0.0]', '2x2[0.0;0.0|0.0;0.0]', '2x2[0.0;0.0|0.0;0.0]', '2x2[0.0;0.0|0.0;0.0]']
```

## Modell

```python
def clamp_to(x, low, high):
    return low if x < low else high if x > high else x


def least(piece, view, e):
    """(the least gap, s, t) over s from 0 to 1 and t from near to far (P9): from the two linear equations where the
    gap has a hollow there and their solution lies in the range, else from the edges s = 0, s = 1, t = near, t = far,
    the first of equal ones. With A at most 0 the least of an edge t = near or t = far lies at a corner, which the
    edges s = 0 and s = 1 have already. Between limits of which one is NaN lies no t, so the gap is without an end there."""
    if not view.near < view.far:
        return math.inf, 0.0, view.near
    A, B, C, D, E, F = coefficients(piece, view.eye, e)
    if A > 0.0:
        det = f_sub(f_mul(A, C), f_mul(B, B))
        if det > 0.0:
            s, t = f_div(f_sub(f_mul(B, E), f_mul(C, D)), det), f_div(f_sub(f_mul(B, D), f_mul(A, E)), det)
            if 0.0 <= s <= 1.0 and view.near <= t <= view.far:
                return tube_gap(piece, view.eye, e, s, t), s, t
    found = []
    for s in (0.0, 1.0):
        t = clamp_to(f_div(-f_add(f_mul(B, s), E), C), view.near, view.far)
        found.append((tube_gap(piece, view.eye, e, s, t), s, t))
    for t in ((view.near, view.far) if A > 0.0 else ()):
        s = clamp_to(f_div(-f_add(f_mul(B, t), D), A), 0.0, 1.0)
        found.append((tube_gap(piece, view.eye, e, s, t), s, t))
    return min(found, key=lambda candidate: candidate[0])


def meets(piece, view, e):
    """Does the ray eye + t·e meet the tube of the straight piece between near and far?"""
    return least(piece, view, e)[0] <= 0.0
```
