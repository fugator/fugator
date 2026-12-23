---
type: rule
id: POSE-20
title: "Die Dicke am Treffer"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# POSE-20 Die Dicke am Treffer

> `h.scale` ist (s·k) / 2.

Satz N18 unter Karte K2 B ([[ADR-0105]]: „B: Nein, Breite bleibt in der Welt“, 22.12.2026, 13:36:51 UTC). Eine Dicke am Display mal `h.scale` ist die Dicke in der Welt, mit der der Strich dort so dick aussieht, wie Julia ihn malt; die Breite eines Strichs bleibt in Einheiten der Welt ([[DRAW-70]]), auch an einem Bild mit einer Größe ([[POSE-24]]), darum hängt `h.scale` nur an der Tiefe. Unter K2 A wäre es durch |e.scale| geteilt gewesen, auf `(pose :scale 2.0)` 0.5:

```pycon
>>> [first_value(f'(match (project (vec2 0.5 0.25) {e}) ((Some h) h.scale) (_ 0.0))') for e in ('(pose)', '(pose :scale 2.0)', '(pose :pos (vec3 0.0 0.0 -8.0))', '(pose :pos (vec3 0.0 0.0 -8.0) :scale 2.0)')]
['1.0', '1.0', '2.0', '2.0']
```

## Modell

```python
def hit_scale(view, s):
    return f_div(f_mul(s, view.k), 2.0)
```
