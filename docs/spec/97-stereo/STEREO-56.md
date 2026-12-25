---
type: rule
id: STEREO-56
title: "Ein Sample für zwei Lautsprecher"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# STEREO-56 Ein Sample für zwei Lautsprecher

> `Stereo` ist ein Sample für zwei Lautsprecher, mit den Feldern `left` und `right` vom Typ `Float`.

Satz N56 zu P11 ([[ADR-0161]]). In einer Island im Sample-Takt ist der Ton eines Films einer ([[FILE-19]]); im Modell ist er still:

```fuga clean value=0.5,0.0
(Video film :file "wal.mp4")
(defisland klang :tick 48000 :block 256 :out [(l Float :init 0.5)]
  (let [x (audio film)] (send x.left -> l)))
(port klang l)
;; @ 0 film (Video :fps 25 :duration 4.0 :size 2 1)
```

```fuga clean value=0.75
(defop beide [(x Stereo)] -> Float (+ x.left x.right))
(beide (stereo 0.5 0.25))
```

Ein anderes Feld hat er nicht ([[REC-04]]), und zu Komponenten eines Vektors wird er nicht ([[LIB-31]]):

```fuga finding=E-TYP-11@1
(let [x (stereo 0.5 0.25)] x.x)
```

```fuga finding=E-TYP-09@1
(let [v (vec2 (stereo 0.5 0.25))] v.x)
```

Durch Listen, Records und Ports geht er wie jeder Wert, und ein Texel ist er nicht ([[RASTER-90]]):

```fuga clean value=0.0,0.25
(defrecord Paar (x Stereo))
(defisland a :tick 60 :out [(p Paar :init (Paar :x (stereo 0.0 0.0))) (xs (List Stereo) :init [])]
  (send (Paar :x (stereo 0.5 0.25)) -> p)
  (send [(stereo 0.5 0.25)] -> xs))
(let [p (port a p)
      xs (port a xs)]
  (if (= (count xs) 1) p.x.right 0.0))
```

```fuga finding=E-TYP-09@1 size=2x1
(generate (rel 1.0) (fn [p] (stereo 0.5 0.25)))
```

## Modell

```python
LIBRARY_TYPES['Stereo'] = SAMPLE
HOLDS['Stereo'] = lambda value, args, holds: isinstance(value, Stereo)
SIDES = ('left', 'right')
FIELD_TYPES.append(lambda whole, name, node, t: FLOAT if whole == SAMPLE and name in SIDES else None)
FIELDS.append(lambda value, name, run: value.components[SIDES.index(name)] if isinstance(value, Stereo) else None)
```
