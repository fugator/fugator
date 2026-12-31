---
type: rule
id: NDI-07
title: "Ein durchsichtiges Bild kommt durchsichtig an"
status: decided
decisions:
  - "[[ADR-0204]]"
implementation: "`as_received` in [[NDI-20]]"
---
# NDI-07 Ein durchsichtiges Bild kommt durchsichtig an

> Wo das Bild der Quelle durchsichtig ist, ist es auch `image`.

Satz N7 zu P3 ([[ADR-0204]]). Schickt ein anderes Programm einen Titel, legt `(over bild (port titel image))` ihn über das eigene Bild. Vor dem ersten Bild ist `image` ganz durchsichtig ([[DEVICE-37]]). Hier kommt nach einer Sechzigstelsekunde halb durchsichtiges Rot an, und bei `k` = 4 fällt die Quelle aus; eine `Color` trägt ihre Farbe mit der Deckung malgenommen ([[RASTER-53]]):

```pycon
>>> titel = """(NdiIn regie :device "Kamera 2" :size [2 1])
... (output main (port regie image))
... (ok? regie)
... ;; @ 2 regie image (generate (pixels 2 1) (fn [p] (rgba 0.5 0.0 0.0 0.5)))
... ;; @ 4 regie :gone"""
>>> [(value, *[str(v) for target, v, line in effects]) for value, effects in run_session(titel, 4)]
[(True, '2x1[(0.0 0.0 0.0 0.0);(0.0 0.0 0.0 0.0)]'), (True, '2x1[(0.0 0.0 0.0 0.0);(0.0 0.0 0.0 0.0)]'), (True, '2x1[(0.25 0.0 0.0 0.5);(0.25 0.0 0.0 0.5)]'), (False, '2x1[(0.25 0.0 0.0 0.5);(0.25 0.0 0.0 0.5)]')]
```

Was der Host aus vier Zahlen vom Kabel macht, zeigt `as_received` ([[NDI-20]]):

```pycon
>>> [as_received(texel).channels[3] for texel in ((255, 0, 0, 0), (255, 0, 0, 255))]
[0.0, 1.0]
```
