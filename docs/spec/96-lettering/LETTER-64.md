---
type: rule
id: LETTER-64
title: "Ein Abstand unter 0"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-64 Ein Abstand unter 0

> Ein `k` unter 0.0 hinter `:line` zählt als 0.0.

Satz N64 aus dem Nachtrag ([[ADR-0161]]). Die nächste Zeile stünde sonst über der ersten, und der Text hätte eine Höhe unter 0:

```fuga clean value=Satz[1.0|a@-0.5/-0.5|b@-0.5/-0.5]
(layout "a\nb" :size 1.0 :line -2.0)
```

## Modell

```python
def no_less(k):
    return max(k, 0.0)
```
