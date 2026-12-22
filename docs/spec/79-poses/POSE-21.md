---
type: rule
id: POSE-21
title: "`project` ohne `:camera`"
status: decided
decisions:
  - "[[ADR-0105]]"
implementation: "`view_for` in [[CAM-08]] gibt ohne Kamera die Sicht der Kamera ohne Angabe; `eval_project` in [[POSE-15]] ruft sie."
---
# POSE-21 `project` ohne `:camera`

> Ohne `:camera` ist `c` die Kamera ohne Angabe ([[CAM-08]]).

Satz N19 ([[ADR-0105]], P10), wie bei `draw` ([[DRAW-46]]). Eine Kamera aus `camera` braucht `tan` für k ([[CAM-06]]), und dort hält das Modell an ([[NR-77]]), auch bei einer, die genau die ohne Angabe wäre; ohne `:camera` braucht `project` kein `tan`:

```fuga clean open=NR-77
(project (vec2 0.5 0.25) (pose) :camera (camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 14.25))
```

```fuga clean value=1.0
(match (project (vec2 0.5 0.25) (pose)) ((Some h) h.scale) (_ 0.0))
```

Was `project` mit einer Kamera gibt, die nichts zeigt, sagt [[POSE-26]].
