---
type: rule
id: DEVICE-35
title: "Wie groß ein Kamerabild ist"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`image_size` in [[86-devices]]"
---
# DEVICE-35 Wie groß ein Kamerabild ist

> `image` ist so groß, wie `:size` sagt, ohne Angabe 1920 × 1080.

Satz N35 zu P8 ([[ADR-0124]]). Die Größe steht im Text und springt nicht, auch wenn die Kamera etwas anderes liefert ([[DEVICE-36]]).

```pycon
>>> [image_size(tree) for tree in read('(Camera a) (Camera b :size [640 480])')]
[(1920, 1080), (640, 480)]
```
```fuga clean value=2x1
(Camera kamera :size [2 1])
(size-of (port kamera image))
```

Steht dort etwas anderes als zwei Zahlen, hält das Modell an (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
(Camera kamera :size [1 [1 2]])
1
```

Zahlen sind nur die Ziffern 0 bis 9 ([[READ-12]]); hier steht eine arabische:

```fuga clean open=signatures
(Camera kamera :size [٣ 1])
1
```
