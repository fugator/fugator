---
type: rule
id: LETTER-35
title: "Ein Text mit einer Pose"
status: decided
decisions:
  - "[[ADR-0161]]"
implementation: "`place_of` in [[LETTER-34]]"
---
# LETTER-35 Ein Text mit einer Pose

> Mit einer Pose `e` liegt jeder Punkt q eines Textes bei `(place e q)`.

Satz N35 zu Karte K2 ([[ADR-0161]]), wie an einem Strich ([[POSE-24]]). Um 90 Grad gedreht steht die Zeile senkrecht, a unten, b oben:

```pycon
>>> dreh = '(pose :rot (turn (vec3 0.0 0.0 1.0) (* 0.5 pi)))'
>>> picture(f'(text "ab" :size 1.0 :pose {dreh})', 4, 2), picture(f'(text "a " :size 1.0 :align :left :pose {dreh})', 4, 2)
('4x2[0.0;0.5;0.5;0.0|0.0;0.5;0.5;0.0]', '4x2[0.0;0.5;0.5;0.0|0.0;0.0;0.0;0.0]')
```

Mit `:at` liegt der Punkt erst dort und dann in der Pose:

```pycon
>>> picture('(text "a" :size 1.0 :at (vec2 0.5 0.5) :pose (pose :rot (turn (vec3 0.0 0.0 1.0) (* 0.5 pi))))', 4, 2)
'4x2[0.0;1.0;0.0;0.0|0.0;0.0;0.0;0.0]'
```
