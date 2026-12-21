---
type: rule
id: DRAW-77
title: "Griffe zu einem Drittel"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-77 Griffe zu einem Drittel

> Hat das Gleichungssystem für α und β keine eindeutige Lösung oder ist α oder β nicht größer als 0, sind beide ein Drittel des Abstands von a und d.

Satz N63 aus dem Nachtrag vom 19.12.2026, 13:41 UTC ([[ADR-0094]]). Ohne Eckpunkt zwischen a und d sind alle Summen 0, und das System hat keine eindeutige Lösung: Zwei Eckpunkte werden das gerade Stück mit den Griffen bei einem und zwei Dritteln. In welchen Schritten das Modell in `Float` rechnet, sagt [[ADR-0094]], P22 Nr. 11. Ein negatives α würde den Griff hinter den Anker legen, und das Stück liefe zuerst rückwärts:

```pycon
>>> show_value(run_ticks(read('(fit-curve [(vec2 0.0 0.0) (vec2 1.0 0.0)] :tolerance 0.1)'), 1, ())[0][0])
'curve[(0.0 0.0)|(0.3333333432674408 0.0)|(0.6666666269302368 0.0)|(1.0 0.0)]'
```

## Modell

```python
def third_of(a, d):
    return f_div(f_root(v_dot(v_sub(d, a), v_sub(d, a))), 3.0)
```
