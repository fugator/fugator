---
type: rule
id: CAM-11
title: "Das `k` einer Kamera"
status: proposed
decisions:
  - "[[ADR-0129]]"
---
# CAM-11 Das `k` einer Kamera

> Das k einer Kamera aus `camera` ist das genaue Ergebnis von 2 tan(`fov`/2) für den Winkel in Grad, gerundet zur nächsten `Float`.

Satz N20 ([[ADR-0129]]), ohne Karte, zu [[NR-77]] und [[CAM-06]]. `fov` steht in Grad ([[CAM-04]]), das `tan` der Bibliothek nimmt Bogenmaß ([[MATH-09]]); gerundet wird nur einmal, am Ende, und nicht auch auf dem Weg vom Grad ins Bogenmaß. So hat ein Öffnungswinkel von 90° genau k = 2, und der von 14.25°, der ungefähr der der Kamera ohne Angabe ist ([[CAM-08]]), liegt knapp unter 1/4:

```pycon
>>> k_of(90.0), k_of(40.0), k_of(14.25)
(2.0, 0.7279404401779175, 0.24999941885471344)
```

Aus (0, 0, 1) mit 90° sieht eine Kamera darum die Ebene z = 0 genau wie die Kamera ohne Angabe aus (0, 0, 8):

```pycon
>>> mit = '''(let [m (mesh [(vec2 -0.5 0.5) (vec2 1.0 0.5) (vec2 -0.5 -1.0)])]
...   (draw m {camera} :fragment (fn [f i] (rgb 1.0 1.0 1.0))))'''
>>> picture(mit.format(camera=''), 2, 2)
'2x2[0.25;0.3125|0.3125;0.0625]'
>>> picture(mit.format(camera=':camera (camera :eye (vec3 0.0 0.0 1.0) :target (vec3 0.0 0.0 0.0) :up (vec3 0.0 1.0 0.0) :fov 90.0)'), 2, 2)
'2x2[0.25;0.3125|0.3125;0.0625]'
```

## Modell

```python
def k_of(fov):
    def value(one):
        c, s = circle(fixed(fov, one) * pi_at(one) // (360 * one), one)
        return 2 * s * one // c
    return exactly_rounded('tan', value)
```
