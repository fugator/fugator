---
type: rule
id: DRAW-75
title: "Kein oder ein Eckpunkt"
status: decided
decisions:
  - "[[ADR-0094]]"
implementation: "`fitted` in [[DRAW-73]] gibt ohne Eckpunkt keinen und mit einem ihn viermal."
---
# DRAW-75 Kein oder ein Eckpunkt

> Bleibt kein Eckpunkt, ergibt `fit-curve` die leere Kurve, bleibt einer, die Kurve aus ihm, viermal.

Satz N61 aus dem Nachtrag vom 19.12.2026, 13:41 UTC ([[ADR-0094]]). Die leere Kurve zeichnet nichts und warnt nicht ([[DRAW-10]]); die Kurve aus einem Eckpunkt, viermal, ist ein runder Punkt ([[DRAW-52]]), wie ein Tippen mit dem Stift:

```pycon
>>> fit = lambda xs: show_value(run_ticks(read(f'(fit-curve {xs} :tolerance 0.1)'), 1, ())[0][0])
>>> fit('(list Vec2)'), fit('[(vec2 1.0 1.0) (vec2 1.0 1.0)]')
('curve[]', 'curve[(1.0 1.0)|(1.0 1.0)|(1.0 1.0)|(1.0 1.0)]')
```
