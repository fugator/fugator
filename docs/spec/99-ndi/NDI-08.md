---
type: rule
id: NDI-08
title: "Was eine Aufnahme von NDI enthält"
status: decided
decisions:
  - "[[ADR-0204]]"
implementation: "keiner: Eine Aufnahme schreibt der Host"
---
# NDI-08 Was eine Aufnahme von NDI enthält

> Eine Aufnahme hält von einem `NdiIn` fest, wann ein Bild kam, und nicht das Bild; spielt jemand sie nach, ist es dort durchsichtig.

Satz N8 zu P6 ([[ADR-0204]]), wie an einer Kamera ([[PLUG-17]]) und aus demselben Grund: Schon 640 × 480 Texel sind in der Stunde rund 100 GB. Am Abend kommt in Tick 1 ein rotes Bild und beim Nachspielen ein durchsichtiges; ob die Quelle da ist, sagt das Programm beide Male gleich:

```pycon
>>> abend = '(NdiIn regie :size [1 1])\n(output main (port regie image))\n(ok? regie)\n;; @ 1 regie image (generate (pixels 1 1) (fn [p] (rgb 1.0 0.0 0.0)))\n;; @ 2 regie :gone'
>>> danach = abend.replace('(rgb 1.0 0.0 0.0)', '(rgba 0.0 0.0 0.0 0.0)')
>>> [(value, *[str(v) for target, v, line in effects]) for value, effects in run_session(abend, 3)]
[(True, '1x1[(0.0 0.0 0.0 0.0)]'), (True, '1x1[(1.0 0.0 0.0 1.0)]'), (False, '1x1[(1.0 0.0 0.0 1.0)]')]
>>> [(value, *[str(v) for target, v, line in effects]) for value, effects in run_session(danach, 3)]
[(True, '1x1[(0.0 0.0 0.0 0.0)]'), (True, '1x1[(0.0 0.0 0.0 0.0)]'), (False, '1x1[(0.0 0.0 0.0 0.0)]')]
```
