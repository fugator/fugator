---
type: rule
id: DEVICE-67
title: "Was ein Bild-Ausgang nimmt"
status: decided
decisions:
  - "[[ADR-0124]]"
diagnostic: E-TYP-09
implementation: "`for_a_picture` meldet `E-TYP-09` wie jeden Typfehler ([[TYPE-04]])"
---
# DEVICE-67 Was ein Bild-Ausgang nimmt

> Ein Bild-Ausgang nimmt ein Raster aus `Color` oder `Float` mit zwei Achsen; anderes ist `E-TYP-09`.

Satz N67 zu W7 ([[ADR-0124]]). Eine Zahl ist kein Bild; wer eine schreibt, hat meist vergessen, das Bild zu füllen.

```fuga clean value=() effects=2x1[1.0;1.0]->main size=2x1
(output main (generate (rel 1.0) (fn [p] 1.0)))
```

Eine Zahl, ein Text und eine Lampe voll Farbe:

```fuga finding=E-TYP-09@1 size=2x1
(output main 1.0)
```
```fuga finding=E-TYP-09@1 size=2x1
(output main 1)
```
```fuga finding=E-TYP-09@1 size=2x1
(output main (rgb 1.0 0.0 0.0))
```

Ein Raster aus `Int` oder `Bool` und ein Volumen, auch über einen Namen:

```fuga finding=E-TYP-09@1 size=2x1
(output main (generate (rel 1.0) (fn [p] 1)))
```
```fuga finding=E-TYP-09@2 size=2x1
(let [maske (generate (rel 1.0) (fn [p] true))]
  (output main maske))
```
```fuga finding=E-TYP-09@2 size=2x1
(let [feld (generate (rel 1.0) (fn [p] (vec2 1.0 0.0)))]
  (output main feld))
```
```fuga finding=E-TYP-09@1
(output main (generate (vox 1 1 1) (fn [p] 1.0)))
```

Ein Wert auf der GPU ist ein Wert, kein Raster ([[RASTER-49]]):

```fuga finding=E-TYP-09@1 size=2x1
(output main (sample (generate (rel 1.0) (fn [p] 1.0)) (vec2 0.5 0.5)))
```

Ebenso das Raster, das ein `reset-when` hält:

```fuga finding=E-TYP-09@1 size=2x1
(output main (reset-when false (generate (rel 1.0) (fn [p] 1))))
```

Eine Farbe, die aus etwas entsteht, das nur die Bibliothek kennt, kann über einem Raster ein Raster sein; darum meldet der Prüfer sie nicht:

```fuga open=library size=2x1
(let [bild (film "wolken.mp4")]
  (output main (over bild (rgb 1.0 0.0 0.0))))
```
```fuga open=library size=2x1
(let [bild (film "wolken.mp4")]
  (output main (over (over bild (rgb 1.0 0.0 0.0)) (rgb 0.0 1.0 0.0))))
```

## Modell

```python
def for_a_picture(sink, value, got, t):
    """A raster of Color or Float with two axes."""
    def texels():
        whole = seen(got, t)
        if shape(whole) == 'Texture':
            t.known(whole.args[0], check)
        else:
            check()

    def check():
        whole = seen(got, t)
        if whole != ANY and not (shape(whole) == 'Texture' and seen(whole.args[0], t) in (FLOAT, COLOR, ANY)):
            t.report('E-TYP-09', t.origin(value).line, f'ein Bild-Ausgang nimmt ein Raster aus Color oder Float mit zwei Achsen, nicht {show_type(whole)}')
    t.known(got, texels)


TAKEN['image'] = for_a_picture
```
