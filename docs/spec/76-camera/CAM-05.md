---
type: rule
id: CAM-05
title: "near und far ohne Angabe"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# CAM-05 `near` und `far` ohne Angabe

> Ohne `:near` ist `near` 0.01, ohne `:far` ist `far` 1000.0.

Satz N4b ([[ADR-0094]], P10). Die 0.01 ist ein `Float` in binary32 ([[NUM-10]]):

```fuga clean value=0.009999999776482582
(let [c (camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 40.0)]
  c.near)
```

```fuga clean value=1000.0
(let [c (camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 40.0)]
  c.far)
```

Mit Angabe gilt die Angabe:

```fuga clean value=0.5
(let [c (camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 40.0 :near 0.5)]
  c.near)
```

## Modell

```python
UNNAMED = {'near': single(0.01), 'far': 1000.0}
```
