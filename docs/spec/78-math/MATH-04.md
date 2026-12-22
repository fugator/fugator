---
type: rule
id: MATH-04
title: "Auch in einem GPU-Körper, außer `paper-grain`"
status: decided
decisions:
  - "[[ADR-0107]]"
implementation: "Was keine Regel in einem GPU-Körper verbietet, darf dort stehen ([[GPU-17]]); kein Satz verbietet die Namen dieses Kapitels. `paper-grain` legt ein Raster an, und das meldet [[GPU-29]] (`MADE`)."
---
# MATH-04 Auch in einem GPU-Körper, außer `paper-grain`

> Die Operatoren dieses Teils außer `paper-grain` gehen auch in einem GPU-Körper.

Satz N4 zu P1 ([[ADR-0107]]). Der Delegate von `generate` ist ein GPU-Körper ([[GPU-05]]); `p.uv.x` ist 0.25 und 0.75 ([[RASTER-11]]):

```fuga clean value=2x1[0.15625;0.84375] size=2x1
(generate (rel 1.0) (fn [p] (smoothstep 0.0 1.0 p.uv.x)))
```

```fuga clean value=2x1[-0.146484375;0.25] size=2x1
(generate (rel 1.0) (fn [p] (noise2 p.uv)))
```

Ebenso der Körper eines `for-each` über einen GPU-Pool:

```fuga clean value=gpu<0.15625|0.15625>
(let [ps (pool Float :capacity 2 :init (fn [i] 0.25))]
  (for-each [x ps] (smoothstep 0.0 1.0 x)))
```

`paper-grain` legt ein Raster an, und das ist in einem GPU-Körper `E-GPU-04` ([[GPU-29]]); der Ausweg ist, es nach dem `generate` zu rufen, in der Kette ([[GPU-10]]):

```fuga finding=E-GPU-04@3 size=2x2
(let [bild (draw (mesh [(vec2 -4.0 -4.0) (vec2 8.0 -4.0) (vec2 -4.0 8.0)])
                 :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
  (generate (rel 1.0) (fn [p] (paper-grain bild 0.5))))
```

Der Körper eines eigenen Operators, der ein Bild oder ein Volumen nimmt, ist kein GPU-Körper: Geliftet wird nur, was über Texel-Typen geschrieben ist ([[RASTER-31]]). Dort steht `paper-grain` ohne Fehler, ebenso, was eine Liste anlegt. Weiter hält das Modell an, weil es die Typen `(Texture Color)` und `(Volume Float)` als Parameter noch nicht kennt (Kasten `library` in [[20-expressions]]):

```fuga clean open=library size=2x2
(defop korn [(b (Texture Color))] -> (Texture Color) (paper-grain b 0.5))
(let [bild (draw (mesh [(vec2 -4.0 -4.0) (vec2 8.0 -4.0) (vec2 -4.0 8.0)])
                 :fragment (fn [f i] (rgb 1.0 1.0 1.0)))]
  (korn bild))
```

```fuga clean open=library
(defop zahl [(v (Volume Float))] -> Int (count [1 2]))
(zahl (generate (vox 2 1 1) (fn [p] 1.0)))
```

## Modell

```python
MADE.append('paper-grain')
```
