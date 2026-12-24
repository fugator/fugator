---
type: rule
id: FILE-32
title: "Eine Datei, die kein Bild ist"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`pictures_in` in [[FILE-31]]"
---
# FILE-32 Eine Datei, die kein Bild ist

> Eine Datei, die er nicht lesen kann, zählt nicht, und der Host meldet sie.

Satz N32 zu P10 ([[ADR-0133]]). Etwa ein HEIC vom Telefon oder ein Bild, das beim Kopieren abgebrochen ist: Statt acht Sekunden Schwarz zeigt die Diashow das nächste.

```fuga clean value=1
(Images bilder :folder "fotos/" :watch true)
(count bilder)
;; @ 0 bilder (Images :size 1 1 :names "a.jpg" "b.png" :unreadable "b.png")
```
