---
type: rule
id: NDI-02
title: "Wie groß ein Bild über NDI ist"
status: decided
decisions:
  - "[[ADR-0204]]"
implementation: "`image_size` in [[86-devices]]"
---
# NDI-02 Wie groß ein Bild über NDI ist

> `image` eines `NdiIn` ist so groß, wie `:size` sagt, ohne Angabe 1920 × 1080.

Satz N2 zu W1 ([[ADR-0204]]), wie an einer Kamera ([[DEVICE-35]]). So ändert sich die Größe nicht mitten in der Show, wenn drüben jemand etwas umstellt.

```fuga clean value=1920x1080
(NdiIn regie)
(size-of (port regie image))
```
```fuga clean value=2x1
(NdiIn regie :size [2 1])
(size-of (port regie image))
```

Steht dort etwas anderes, hält das Modell an (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
(NdiIn regie :size 1080)
(ok? regie)
```
