---
type: rule
id: POSE-12
title: "Das Produkt zweier Drehungen"
status: decided
decisions:
  - "[[ADR-0105]]"
---
# POSE-12 Das Produkt zweier Drehungen

> Das Produkt a ⊗ b zweier `Quat` ist (a.w·b.w − a.x·b.x − a.y·b.y − a.z·b.z, a.w·b.x + a.x·b.w + a.y·b.z − a.z·b.y, a.w·b.y − a.x·b.z + a.y·b.w + a.z·b.x, a.w·b.z + a.x·b.y − a.y·b.x + a.z·b.w), jedes Produkt einzeln gerundet und von links summiert.

Satz N11 ([[ADR-0105]], F2, P6). Erst b, dann a ([[POSE-11]]). 180° um x und 180° um y geben 180° um z, in der einen Folge (0, 0, 0, 1), in der anderen (0, 0, 0, −1), dieselbe Drehung mit anderem Vorzeichen:

```pycon
>>> beide = '(let [x (pose :rot (Quat :w 0.0 :x 1.0 :y 0.0 :z 0.0)) y (pose :rot (Quat :w 0.0 :x 0.0 :y 1.0 :z 0.0))] {})'
>>> first_value(beide.format('(let [e (compose x y)] e.rot)')), first_value(beide.format('(let [e (compose y x)] e.rot)'))
('(Quat :w 0.0 :x 0.0 :y 0.0 :z 1.0)', '(Quat :w 0.0 :x 0.0 :y 0.0 :z -1.0)')
```

Zweimal die Vierteldrehung um z mit 0.70710677, der Wurzel aus 1/2 in binary32, ist (0, 0, 0, 0.99999994), fast genau `dreh`:

```pycon
>>> viertel = '(pose :rot (Quat :w 0.70710677 :x 0.0 :y 0.0 :z 0.70710677))'
>>> first_value(f'(let [e (compose {viertel} {viertel})] e.rot)')
'(Quat :w 0.0 :x 0.0 :y 0.0 :z 0.9999999403953552)'
```

## Modell

```python
def quat_product(a, b):
    """a ⊗ b for two Quats as (w, x, y, z)."""
    (aw, ax, ay, az), (bw, bx, by, bz) = a, b
    return (f_sub(f_sub(f_sub(f_mul(aw, bw), f_mul(ax, bx)), f_mul(ay, by)), f_mul(az, bz)),
            f_sub(f_add(f_add(f_mul(aw, bx), f_mul(ax, bw)), f_mul(ay, bz)), f_mul(az, by)),
            f_add(f_add(f_sub(f_mul(aw, by), f_mul(ax, bz)), f_mul(ay, bw)), f_mul(az, bx)),
            f_add(f_sub(f_add(f_mul(aw, bz), f_mul(ax, by)), f_mul(ay, bx)), f_mul(az, bw)))
```
