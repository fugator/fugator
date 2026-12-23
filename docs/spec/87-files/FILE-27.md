---
type: rule
id: FILE-27
title: "So groß wie die Datei"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`eval_texture` in [[87-files]]"
---
# FILE-27 So groß wie die Datei

> Mit `:size :original` hat es die Größe seiner Datei.

Satz N27 zu F8 ([[ADR-0133]]). Zu Karte 8. [[SZ-08]] zeigt einen Film von 3552 × 1080 über zwei Beamer; er ist größer als jeder von ihnen.

```fuga clean value=4x1 size=3x2
(Video film :file "wal.mp4" :size :original)
(size-of (texture film))
;; @ 0 film (Video :fps 25 :duration 4.0 :size 4 1)
```

Wo keine Datei ist, ist auch keine Größe; dann gilt die Bezugsgröße ([[FILE-26]]).

```fuga clean value=3x2 size=3x2
(Video film :file "wal.mp4" :size :original)
(size-of (texture film))
```

```fuga clean value=3x2 size=3x2
(Images bilder :folder "fotos/" :watch true :size :original)
(size-of (texture bilder "b.jpg"))
;; @ 0 bilder (Images :size 4 1 :names "a.jpg")
```
