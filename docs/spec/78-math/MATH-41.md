---
type: rule
id: MATH-41
title: "`shift-hue`"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-41 `shift-hue`

> `(shift-hue c k)` dreht den Farbton der gespeicherten Kanäle r, g, b der Farbe `c` um k Umdrehungen im Sechseck des Modells HSV und lässt `a`.

Satz N36 zu Karte 1, Karte 3 und P17 ([[ADR-0107]]), mit den Antworten A der Karte 1 und „A: HSV auf den linearen Kanälen“ der Karte 3. Wie es dreht, sagen [[MATH-42]] bis [[MATH-45]]; nur Grundrechenarten, also ohne [[NR-77]] bestimmt. Weil jeder Schritt mit den Kanälen skaliert, muss eine vormultiplizierte Farbe dafür nicht entmultipliziert werden: Eine halb durchsichtige Farbe dreht wie die deckende und bleibt halb durchsichtig.

SZ-16 dreht den Pinsel mit dem Preset `storm` um 0.1; Rot wird linear (1, 0.6, 0), auf dem Bildschirm (255, 203, 0), ein goldenes Gelb:

```fuga clean value=[1.0|0.5999999046325684|0.0|1.0]
(let [c (|> (rgb 1 0 0) (shift-hue 0.1))] [c.r c.g c.b c.a])
```

```fuga clean value=[0.5|0.2999999523162842|0.0|0.5]
(let [c (shift-hue (rgba 1.0 0.0 0.0 0.5) 0.1)] [c.r c.g c.b c.a])
```

Eine halbe Umdrehung macht aus Rot Cyan, eine Drittelumdrehung Grün:

```fuga clean value=[0.0|1.0|1.0|1.0]
(let [c (shift-hue (rgb 1 0 0) 0.5)] [c.r c.g c.b c.a])
```

```fuga clean value=[0.0|1.0|0.0|1.0]
(let [c (shift-hue (rgb 1 0 0) (/ 1.0 3.0))] [c.r c.g c.b c.a])
```

```fuga clean value=[0.4800003170967102|0.19999998807907104|1.0|1.0]
(let [c (shift-hue (rgb 0.2 0.4 1.0) 0.1)] [c.r c.g c.b c.a])
```

Kanäle über 1, eine lineare Farbe heller als Weiß, dreht es ebenso:

```fuga clean value=[0.0|2.0|2.0|1.0]
(let [c (shift-hue (rgb 2.0 0.0 0.0) 0.5)] [c.r c.g c.b c.a])
```

```fuga finding=E-TYP-09@1
(shift-hue 0.1 (rgb 1 0 0))
```

## Modell

```python
TYPERS['shift-hue'] = lambda node, t: typed_call('shift-hue', node, t, (COLOR, FLOAT), COLOR)


def hue_turned(c, k):
    r, g, b, a = c.channels
    top, spread = chroma(r, g, b)
    if spread == 0:
        return c
    h = turned(hue_of(r, g, b, top, spread), k)
    return Color(tuple(channel_at(n, h, top, spread) for n in (5.0, 3.0, 1.0)) + (a,))


@form('shift-hue')
def eval_shift_hue(node, env, run):
    return hue_turned(*library_values('shift-hue', node, env, run))
```
