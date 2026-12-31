---
type: rule
id: NDI-11
title: "Wie groß ein NdiOut ist"
status: decided
decisions:
  - "[[ADR-0204]]"
implementation: "`image_size` in [[86-devices]]"
---
# NDI-11 Wie groß ein NdiOut ist

> Ein `NdiOut` ist so groß, wie `:size` sagt, ohne Angabe 1920 × 1080.

Satz N11 zu P5 ([[ADR-0204]]).

```pycon
>>> [image_size(tree) for tree in read('(NdiOut a) (NdiOut b :size [1280 720])')]
[(1920, 1080), (1280, 720)]
```

Hat das Bild eine andere Größe, gilt `:fit` am `output` und ohne `:fit` `:contain` ([[DEVICE-71]]); ein Bild mit 1920 × 1080 geht hier also ganz als 1280 × 720 hinaus:

```pycon
>>> fitted((1920, 1080), (1280, 720), FIT_LEFT_OUT)
(0.0, 0.0, 1280.0, 720.0)
```

Die Engine schickt über NDI kein Bild mit einer ungeraden Breite, denn ihre Crate nimmt keines. Ein `NdiOut` mit `:size [1281 720]` ist dann nicht da ([[DEVICE-52]]), und die Engine sagt, warum; der Prüfer sagt nichts dazu.

Schreibt `main` zuerst an ihn, ist seine Größe die Bezugsgröße ([[RASTER-16]]); wer `(output sende …)` im Text über `(output main …)` setzt, ändert damit jedes `(rel k)`. Das Modell zeigt es nicht, denn in ihm nennt das Attribut `size=` die Bezugsgröße.

Steht dort etwas anderes als zwei Zahlen, hält das Modell an (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
(NdiOut a :size 720)
(ok? a)
```
