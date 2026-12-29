---
type: rule
id: MEDIA-08
title: "`:size :original` ohne Datei und ohne Bezugsgröße"
status: proposed
decisions:
  - "[[ADR-0180]]"
implementation: "`size_of_island` in [[87-files]]"
---
# MEDIA-08 `:size :original` ohne Datei und ohne Bezugsgröße

> Fehlt einer Quelle mit `:size :original` das Bild in einer Island ohne Bezugsgröße, gibt sie ohne `:else` einen einzigen durchsichtigen Texel.

Satz N10 ([[ADR-0180]], ohne Karte), der Rest von [[NR-246]]. Mit Bezugsgröße ist ein solches Bild durchsichtig und so groß wie sie ([[FILE-24]], [[FILE-27]]). Ohne sie gibt es gar keine Größe, und ein Bild ohne Texel gibt es nicht. Eine Island, die nur misst, etwa wie hell ein Film ist, rechnet so weiter, bis die Datei da ist. Ob sie da ist, sagt `(ready? film)`, und mit `:else` steht dort ein anderes Bild:

```fuga clean value=1x1
(Image logo :file "logo.png" :size :original)
(size-of (texture logo))
```

```fuga clean value=3x2
(Image logo :file "logo.png" :size :original)
(size-of (texture logo :else (generate (pixels 3 2) (fn [p] (rgb 1.0 0.0 0.0)))))
```

```pycon
>>> pictures('(Image logo :file "logo.png" :size :original)\n(texture logo)', 1, ())
[None]
```

```fuga clean value=1x1
(Images bilder :folder "fotos/" :watch true :size :original)
(size-of (texture bilder "b.jpg"))
;; @ 0 bilder (Images :size 4 1 :names "a.jpg")
```

```fuga clean value=1x1,4x1
(Image logo :file "logo.png" :size :original)
(size-of (texture logo))
;; @ 1 logo (Image :size 4 1)
```

```fuga clean value=3x2 size=3x2
(Image logo :file "logo.png" :size :original)
(size-of (texture logo))
```
