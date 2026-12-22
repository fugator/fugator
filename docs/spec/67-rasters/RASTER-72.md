---
type: rule
id: RASTER-72
title: "Mit :resize :reset"
status: decided
decisions:
  - "[[ADR-0104]]"
implementation: "`held_anew` in [[RASTER-77]]; ein Lauf des Modells hat eine Bezugsgröße, darum zeigt nur die Funktion, was die Regel rechnet."
---
# RASTER-72 Mit `:resize :reset`

> Mit `:resize :reset` liest `prev` nach einer Änderung der Größe seinen Startwert, wie beim ersten Mal.

Satz S24 aus F9 ([[ADR-0104]], ohne Karte; beantwortet [[NR-82]]), „auch auf Neubeginn“ aus E17 Regel 10 ([[RASTER-59]]). Die Zelle hält `2x1[0.25;0.75]`, und die Bezugsgröße wird 4 × 1; der Startwert `(generate (rel 1.0) (fn [p] p.uv.x))` ist in diesem Tick `4x1[0.125;0.375;0.625;0.875]`:

```pycon
>>> start = Raster((4, 1), (0.125, 0.375, 0.625, 0.875))
>>> print(held_anew(Raster((2, 1), (0.25, 0.75)), start, ':reset'))
4x1[0.125;0.375;0.625;0.875]
```

Bleibt die Größe gleich, liest `prev`, was die Zelle hält:

```pycon
>>> print(held_anew(Raster((2, 1), (0.25, 0.75)), Raster((2, 1), (0.0, 0.0)), ':reset'))
2x1[0.25;0.75]
```

Hält die Zelle einen Record mit Rastern, liest `prev` den ganzen Startwert, sobald sich eines davon ändert; nur diese Zelle beginnt neu, nicht ihr Kontext wie bei `reset-when`:

```pycon
>>> held = Record('Feld', (('a', Raster((2, 1), (0.25, 0.75))), ('n', 3)))
>>> print(held_anew(held, Record('Feld', (('a', Raster((4, 1), (0.0, 0.0, 0.0, 0.0))), ('n', 0))), ':reset'))
(Feld :a 4x1[0.0;0.0;0.0;0.0] :n 0)
>>> print(held_anew(held, Record('Feld', (('a', Raster((2, 1), (0.0, 0.0))), ('n', 0))), ':reset'))
(Feld :a 2x1[0.25;0.75] :n 3)
```
