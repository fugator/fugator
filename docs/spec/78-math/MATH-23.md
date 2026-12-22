---
type: rule
id: MATH-23
title: "`rotate`"
status: decided
decisions:
  - "[[ADR-0107]]"
implementation: "Der Prüfer prüft die Typen; im Lauf hält das Modell an [[NR-77]] an, weil `cos` und `sin` es brauchen."
---
# MATH-23 `rotate`

> `(rotate v a)` dreht den `Vec2` `v` um den Winkel `a` im Bogenmaß von der x-Achse zur y-Achse, zu x·cos a − y·sin a und x·sin a + y·cos a, jedes Produkt und jede Summe einzeln gerundet.

Satz N18 zu Karte 1 und P6 ([[ADR-0107]]), mit der Antwort A der Karte 1. In der Welt der Kamera ohne Angabe dreht es gegen den Uhrzeigersinn, weil y dort nach oben zeigt ([[ADR-0094]] Z5); ohne verschmolzenes Multiplizieren, wie [[LIB-36]]. Unter der Antwort 1 von [[NR-77]] wäre `(rotate (vec2 1.0 0.0) (/ pi 2.0))` (−0.000000043711388, 1.0) und `(rotate (vec2 1.0 0.0) 0.42)` (0.91308892, 0.40776044). Wer mit `cycle` dreht, schreibt `(* tau (cycle now d))`.

```fuga clean open=NR-77
(rotate (vec2 1.0 0.0) (/ pi 2.0))
```

```fuga clean open=NR-77
(rotate (vec2 1.0 0.0) 1)
```

```fuga finding=E-TYP-09@1
(rotate (vec3 1.0 0.0 0.0) 0.5)
```

```fuga finding=E-AUFRUF-01@1
(rotate (vec2 1.0 0.0))
```

## Modell

```python
TYPERS['rotate'] = lambda node, t: typed_call('rotate', node, t, (VEC2, FLOAT), VEC2)


@form('rotate')
def eval_rotate(node, env, run):
    v, a = library_values('rotate', node, env, run)
    bits_open('cos', node, a)
```
