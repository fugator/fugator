---
type: rule
id: MODEL-38
title: "Die Normale"
status: decided
decisions:
  - "[[ADR-0200]]"
---
# MODEL-38 Die Normale

> `normal` ist die Normale der Ecke im selben Raum wie `pos`, mit Länge 1; nennt die Datei keine, ist es die des Dreiecks, von dessen Vorderseite seine Ecken gegen die Uhr laufen.

Satz N38 ([[ADR-0200]]). Wer Licht rechnet, braucht sie. Ohne eine in der Datei hat jedes Dreieck die eigene, und die Figur sieht facettiert aus:

```pycon
>>> face_normal((0.0, 0.0, 0.0), (2.0, 0.0, 0.0), (0.0, 2.0, 0.0)), face_normal((0.0, 0.0, 0.0), (0.0, 2.0, 0.0), (2.0, 0.0, 0.0))
((0.0, 0.0, 1.0), (0.0, 0.0, -1.0))
```

## Modell

```python
def face_normal(a, b, c):
    x, y, z = v_cross(v_sub(b, a), v_sub(c, a))
    n = math.sqrt(x * x + y * y + z * z)
    return x / n, y / n, z / n
```
