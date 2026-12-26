---
type: rule
id: STEREO-53
title: "Weiter außen als ganz außen"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# STEREO-53 Weiter außen als ganz außen

> Ein `p` unter −1.0 zählt als −1.0, eines über 1.0 als 1.0.

Satz N53 zu P10 ([[ADR-0161]]).

```fuga clean value=Ton[gong@0.0(1.0)|gong@0.0(-1.0)|gong@0.0(0.25)]
(Sound gong :file "gong.wav")
(let [an (fn [p] (pan (audio gong) p))]
  (+ (an 3.0) (an -1.5) (an 0.25)))
;; @ 0 gong (Sound :duration 1.5)
```

## Modell

```python
def on_the_line(p):
    """The place as pan counts it, from -1.0 to 1.0."""
    return min(1.0, max(-1.0, p))
```
