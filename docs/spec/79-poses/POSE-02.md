---
type: rule
id: POSE-02
title: "`Quat`"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# POSE-02 `Quat`

> Die Bibliothek hat den Record `Quat`, eine Drehung, mit den Feldern `w`, `x`, `y` und `z` vom Typ `Float`.

Satz N2 ([[ADR-0105]], F2, P5). Die Felder heißen wie in der klassischen Fassung der Marionette (`brainstorming/marionette-ga/41b-marionette-klassisch.fuga`), in dieser Folge. Eine Drehung um 180° um z ist genau (0, 0, 0, 1); ihre Felder liest ein Feldpfad ([[REC-04]]):

```fuga clean value=1.0
(let [dreh (Quat :w 0.0 :x 0.0 :y 0.0 :z 1.0)] dreh.z)
```

```fuga finding=E-TYP-11@1
(let [dreh (Quat :w 0.0 :x 0.0 :y 0.0 :z 1.0)] dreh.v)
```

`Quat` steht wie jeder Typ in einer Signatur:

```fuga clean value=0.0
(defop winkel-null [(q Quat)] -> Float q.w)
(winkel-null (Quat :w 0.0 :x 0.0 :y 0.0 :z 1.0))
```

## Modell

```python
library_record('Quat', {'w': FLOAT, 'x': FLOAT, 'y': FLOAT, 'z': FLOAT})
```
