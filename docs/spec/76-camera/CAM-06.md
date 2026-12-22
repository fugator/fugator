---
type: rule
id: CAM-06
title: "Die Abbildung der Kamera"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "`project` und `ray` rechnen mit den Richtungen einer Sicht; die einer Kamera aus `camera` braucht k = 2 tan(`fov`/2), und an `tan` hält das Modell an ([[NR-77]]), nachdem es [[CAM-09]] geprüft hat. f, r und o rechnet es darum nur für die Kamera ohne Angabe, dort sind sie Achsen ([[CAM-08]])."
---
# CAM-06 Die Abbildung der Kamera

> Eine Kamera bildet einen Punkt q der Welt in den Raum des Ziels ab: Mit f, der Richtung von `eye` zu `target`, r = f × `up` und o = r × f, alle drei mit Länge 1, v = q − `eye` und k = 2 tan(`fov`/2) liegt er bei x = 1/2 + (v·r) / ((v·f)·k·B/H) und y = 1/2 − (v·o) / ((v·f)·k), für ein Ziel mit B × H Texeln.

Satz N5 ([[ADR-0094]], P9). Unter der Kamera ohne Angabe ([[CAM-08]]) ist f = (0, 0, −1), r = (1, 0, 0) und o = (0, 1, 0), wie das Kreuzprodukt sie ergibt; wo es (−1)·0 − 0·0 rechnet, gibt binary32 die Null mit Vorzeichen, −0.0, die gleich 0.0 ist:

```pycon
>>> v_cross((0.0, 0.0, -1.0), (0.0, 1.0, 0.0)), v_cross((1.0, 0.0, 0.0), (0.0, 0.0, -1.0))
((1.0, -0.0, 0.0), (-0.0, 1.0, 0.0))
```

Auf einem Ziel mit 16 × 9 Texeln, B/H in binary32: Die Ecke oben links der Ebene z = 0 liegt bei (−16/9, 1, 0), die unten rechts bei (16/9, −1, 0). Was doppelt so weit weg ist, bei z = −8, rückt halb so weit von der Mitte:

```pycon
>>> b = f_div(16.0, 9.0)
>>> project(CANVAS, (-b, 1.0, 0.0), b)[:2], project(CANVAS, (b, -1.0, 0.0), b)[:2]
((0.0, 0.0), (1.0, 1.0))
>>> project(CANVAS, (0.0, 0.0, -8.0), b)[:2], project(CANVAS, (-b, 1.0, -8.0), b)[:2]
((0.5, 0.5), (0.25, 0.25))
```

Der Strahl eines Punkts (x, y) des Ziels hat die Richtung e = f + r·(x − 1/2)·k·B/H + o·(1/2 − y)·k (P9); jeder Punkt `eye` + t·e liegt bei (x, y) und hat die Tiefe t ([[CAM-07]]):

```pycon
>>> b = f_div(16.0, 9.0)
>>> e = ray(CANVAS, 0.25, 0.25, b)
>>> e, project(CANVAS, v_add(CANVAS.eye, v_mul(e, 16.0)), b)
((-0.1111111119389534, 0.0625, -1.0), (0.25, 0.25, 16.0))
```

Eine Kamera aus `camera` braucht `tan`, dessen Bits offen sind; an ihr hält das Modell an:

```fuga clean open=NR-77 size=2x2
(let [m (mesh [(vec2 0.0 0.0) (vec2 1.0 0.0) (vec2 0.0 1.0)])]
  (draw m :camera (camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 14.25)
          :fragment (fn [f i] (rgb 1.0 1.0 1.0))))
```

Das Kreuzprodukt gibt die Bibliothek seit [[ADR-0105]] auch einem Programm, als `cross` ([[POSE-01]]).

## Modell

```python
def project(view, q, aspect):
    """Where a point of the world lies in the space of the target, with its depth: (x, y, depth); aspect is B/H."""
    v = v_sub(q, view.eye)
    d = depth_of(view, q)
    x = f_add(0.5, f_div(v_dot(v, view.r), f_mul(f_mul(d, view.k), aspect)))
    y = f_sub(0.5, f_div(v_dot(v, view.o), f_mul(d, view.k)))
    return x, y, d


def ray(view, x, y, aspect):
    """The direction e of the ray from eye through (x, y) of the space of the target: eye + t·e has the depth t."""
    sx = f_mul(f_mul(f_sub(x, 0.5), view.k), aspect)
    sy = f_mul(f_sub(0.5, y), view.k)
    return v_add(v_add(view.f, v_mul(view.r, sx)), v_mul(view.o, sy))


def view_of(camera, node):
    """The view of a camera value; None where it draws nothing (CAM-09)."""
    if not drawable(camera):
        return None
    open_question('NR-77', f'tan für die Kamera in Zeile {node.line}: k = 2 tan(fov/2)')
```
