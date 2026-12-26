---
type: rule
id: LETTER-34
title: "Wo ein Text in der Welt liegt"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-34 Wo ein Text in der Welt liegt

> Ein gesetzter Text liegt in der Welt in einer Ebene mit z = const., sein Nullpunkt bei `at`, seine Zeilen in Richtung +x, mit +y nach oben.

Satz N34 zu Karte K2 ([[ADR-0161]]):

```pycon
>>> picture('(text "ab" :size 1.0 :at (vec2 0.0 0.5))', 4, 2)
'4x2[0.0;1.0;1.0;0.0|0.0;0.0;0.0;0.0]'
```

Mit einer Kamera steht er im Raum und wird kleiner, wenn man sich entfernt. Die Kamera hier sieht doppelt so viel wie die, die ohne Angabe gilt; die Welt ist in der Ebene z = 0 vier Einheiten hoch im Bild. Eine `Vec3` holt den Text wieder heran:

```pycon
>>> weit = ':camera (camera :eye (vec3 0.0 0.0 8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 28.0724869)'
>>> picture(f'(text "a" :size 2.0 {weit})', 4, 2), picture(f'(text "a" :size 2.0 :at (vec3 0.0 0.0 4.0) {weit})', 4, 2)
('4x2[0.0;0.25;0.25;0.0|0.0;0.25;0.25;0.0]', '4x2[0.0;1.0;1.0;0.0|0.0;1.0;1.0;0.0]')
```

Von hinten sieht man ihn gespiegelt: Was rechts von der Mitte beginnt, steht dann links von ihr:

```pycon
>>> hinten = '(camera :eye (vec3 0.0 0.0 -8.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 14.25003)'
>>> picture(f'(text "a " :size 1.0 :align :left :at (vec2 0.0 0.5) :camera {hinten})', 4, 2)
'4x2[0.0;1.0;0.0;0.0|0.0;0.0;0.0;0.0]'
```

## Modell

```python
def place_of(at, pose):
    """Where a point (x, y) of a text lies in the world."""
    def placed(x, y):
        q = v_add(in_space(at), (x, y, 0.0))
        return q if pose is None else at_pose(pose, q)                      # LETTER-35
    return placed
```
