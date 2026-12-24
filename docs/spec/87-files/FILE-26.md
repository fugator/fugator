---
type: rule
id: FILE-26
title: "So groß wie der Ausgang"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`eval_texture` in [[87-files]]"
---
# FILE-26 So groß wie der Ausgang

> Ohne `:size` hat ein `Image`, `Images` oder `Video` die Bezugsgröße der Island, die es liest.

Satz N26 zu F8 ([[ADR-0133]]). Antwort A der Karte 8, „So groß wie der Ausgang“. Zu Hause und im Theater läuft dasselbe Programm: `(texture film)` lässt sich mit einem Raster aus `(rel 1.0)` mischen, wie groß die Datei auch ist, und auch wenn sie fehlt.

```fuga clean value=3x2 size=3x2
(Video film :file "wal.mp4")
(size-of (texture film))
;; @ 0 film (Video :fps 25 :duration 4.0 :size 2 1)
```

```fuga clean value=3x2 size=3x2
(Image logo :file "logo.png")
(size-of (texture logo))
```

```fuga clean value=3x2 size=3x2
(Images bilder :folder "fotos/" :watch true)
(size-of (texture bilder 0))
;; @ 0 bilder (Images :size 2 1 :names "a.jpg")
```
