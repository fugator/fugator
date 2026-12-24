---
type: rule
id: FILE-35
title: "Ein Bild nach seinem Namen"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`picture_in` in [[FILE-34]]"
---
# FILE-35 Ein Bild nach seinem Namen

> `(texture bs name)` ist mit einem `String` das Bild mit diesem Dateinamen.

Satz N35 zu P10 ([[ADR-0133]]). So nennt eine Zeile einer Tabelle ihr Foto. Groß und klein zählen ([[FILE-75]]); gibt es keines dieses Namens, gilt [[FILE-24]].

```pycon
>>> pictures('''(Images bilder :folder "fotos/" :watch true)
... (texture bilder "b.jpg")
... ;; @ 0 bilder (Images :size 1 1 :names "a.jpg" "b.jpg")''', 1)
[1.0]
>>> pictures('''(Images bilder :folder "fotos/" :watch true)
... (texture bilder "B.jpg")
... ;; @ 0 bilder (Images :size 1 1 :names "a.jpg" "b.jpg")''', 1)
[None]
>>> pictures('''(Images bilder :folder "fotos/" :watch true)
... (texture bilder "B.jpg" :else (texture bilder 1))
... ;; @ 0 bilder (Images :size 1 1 :names "a.jpg" "b.jpg")''', 1)
[1.0]
```
