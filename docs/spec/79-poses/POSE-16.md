---
type: rule
id: POSE-16
title: "Der Strahl von `project`"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# POSE-16 Der Strahl von `project`

> Der Strahl von `project` beginnt bei `eye` und hat die Richtung d = (f + r·((p.x·k)/2)) + o·((p.y·k)/2), mit f, r, o und k von `c` nach [[CAM-06]], jeder Schritt je Komponente einzeln gerundet.

Satz N15 ([[ADR-0105]], F5). Es ist der Strahl, den P9 von [[ADR-0094]] für die Stelle des Ziels angibt, an der die Kamera ohne Angabe `p` zeigt, auf jedem Seitenverhältnis: Sie zeigt (x, y) in der Breite bei x·k/2 und in der Höhe bei y·k/2 ([[CAM-08]]). Für die Kamera ohne Angabe sind k/2 = 1/8 und die Tiefe 8 der Ebene z = 0 Potenzen von 2; dort trifft jeder Strahl genau den Punkt, von dem er kommt, auch weit draußen:

```pycon
>>> [first_value(f'(match (project (vec2 {x} {y}) (pose)) ((Some h) (= h.pos (vec2 {x} {y}))) (_ false))') for x, y in [('1.7', '-0.9'), ('-3.1', '2.5'), ('0.1', '0.3')]]
['true', 'true', 'true']
```

## Modell

```python
def pen_ray(view, p):
    """The direction d of the ray of project for the Vec2 p."""
    x, y = p.components
    return v_add(v_add(view.f, v_mul(view.r, f_div(f_mul(x, view.k), 2.0))), v_mul(view.o, f_div(f_mul(y, view.k), 2.0)))
```
