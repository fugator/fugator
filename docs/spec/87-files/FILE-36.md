---
type: rule
id: FILE-36
title: "Ein leerer Ordner"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`picture_in` in [[FILE-34]], `eval_texture` in [[87-files]]"
---
# FILE-36 Ein leerer Ordner

> An einem leeren Ordner gilt für jedes `i`, was für ein Bild gilt, das nicht da ist.

Satz N36 zu P10 ([[ADR-0133]]).

```pycon
>>> pictures('''(Images bilder :folder "fotos/" :watch true)
... (texture bilder 5)
... ;; @ 0 bilder (Images :size 1 1 :names)''', 1)
[None]
```

```fuga clean value=0
(Images bilder :folder "fotos/" :watch true)
(count bilder)
;; @ 0 bilder (Images :size 1 1 :names "liste.txt")
```
