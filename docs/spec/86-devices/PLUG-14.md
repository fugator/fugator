---
type: rule
id: PLUG-14
title: "Welche Kanäle ein Mikrofon hört"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "keiner: Welche Kanäle ein Gerät hat, weiß der Host"
---
# PLUG-14 Welche Kanäle ein Mikrofon hört

> Ein Gerät der Art `AudioIn` hört die ersten Kanäle seines Geräts, so viele, wie hinter `:channels` stehen.

Zu #823, Punkt 6 ([[ADR-0176]]). Eine Klangkarte hat oft zwei Eingänge oder mehr, und ohne Angabe hört `AudioIn` einen. Das ist der erste; der zweite geht nicht mit ein, auch nicht in `level` ([[DEVICE-18]]). Wer beide braucht, schreibt `:channels 2`. Hier ist der zweite Eingang lauter:

```pycon
>>> karte = [(0.25, 1.0), (-0.25, -1.0)]
>>> level([samples[:1] for samples in karte]), level([samples[:2] for samples in karte])
(0.25, 1.0)
```

Hat das Gerät weniger, als dasteht, sind die übrigen still.
