---
type: rule
id: PLUG-17
title: "Was eine Aufnahme von einer Kamera enthält"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "keiner: Eine Aufnahme schreibt der Host"
---
# PLUG-17 Was eine Aufnahme von einer Kamera enthält

> Eine Aufnahme hält von einer Kamera fest, wann ein Bild kam, und nicht das Bild; spielt jemand sie nach, ist es dort durchsichtig.

Antwort A der Karte 4, „Nein, nur wann eines kam“ ([[ADR-0176]], zu #912, Punkt 3). Eine Kamera mit 640 × 480 Texeln bringt in der Stunde rund 100 GB. Aus der Aufnahme kommt darum in denselben Ticks ein durchsichtiges Bild derselben Größe an, eines aus `(rgba 0.0 0.0 0.0 0.0)` wie vor dem ersten ([[DEVICE-34]]). Was davon abhängt, dass eines kam, ist wieder gleich; was aus seinen Texeln gerechnet ist, nicht. [[ZS-10]] gilt, denn die Eingänge sind dann andere. Die Aufnahme ist die von `play --record`; Ticks, die eine laufende Show selbst noch einmal rechnet, etwa wenn jemand einen Swap zurücknimmt ([[STORE-27]]), meint der Satz nicht.

Hier kommt am Abend in Tick 1 ein rotes Bild und beim Nachspielen ein durchsichtiges; ob die Kamera da ist, sagt das Programm beide Male gleich:

```pycon
>>> abend = '(Camera k :size [1 1])\n(output main (port k image))\n(ok? k)\n;; @ 1 k image (generate (pixels 1 1) (fn [p] (rgb 1.0 0.0 0.0)))\n;; @ 2 k :gone'
>>> danach = abend.replace('(rgb 1.0 0.0 0.0)', '(rgba 0.0 0.0 0.0 0.0)')
>>> [(value, *[str(v) for target, v, line in effects]) for value, effects in run_session(abend, 3)]
[(True, '1x1[(0.0 0.0 0.0 0.0)]'), (True, '1x1[(1.0 0.0 0.0 1.0)]'), (False, '1x1[(1.0 0.0 0.0 1.0)]')]
>>> [(value, *[str(v) for target, v, line in effects]) for value, effects in run_session(danach, 3)]
[(True, '1x1[(0.0 0.0 0.0 0.0)]'), (True, '1x1[(0.0 0.0 0.0 0.0)]'), (False, '1x1[(0.0 0.0 0.0 0.0)]')]
```
