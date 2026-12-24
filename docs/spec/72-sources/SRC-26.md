---
type: rule
id: SRC-26
title: "Wo ein Stift ist"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "keiner: Die Lage rechnet der Host um, mit `in_world` in [[DEVICE-33]]; einen `PenSample` hält das Modell noch nicht ([[SRC-04]])"
---
# SRC-26 Wo ein Stift ist

> Die Lage in einem `PenSample` steht in der Welt, die die Kamera ohne Angabe zeigt.

Satz N103 zu P18 ([[ADR-0124]]). Wie beim Finger ([[DEVICE-33]]): die Mitte bei (0, 0), y nach oben (Z5 in [[ADR-0094]]). So liegt ein Strich, den man aus den Punkten zeichnet, unter der Spitze.

```fuga clean value=0
(Pen stift)
(count (port stift pen))
```
