---
type: rule
id: LETTER-26
title: "Ein leerer Text"
status: decided
decisions:
  - "[[ADR-0161]]"
implementation: "`paragraphs` in [[LETTER-10]] und `broken` in [[LETTER-12]]: Ein Text ohne Zeilenwechsel ist ein Teil, auch ein leerer"
---
# LETTER-26 Ein leerer Text

> Ein leerer Text hat eine Zeile ohne Zeichen.

Satz N26 zu P3 ([[ADR-0161]]). So bleibt ein Kasten dahinter so hoch, wie er mit Text ist:

```pycon
>>> first_value('(extent (layout "" :size 1.0))'), first_value('(extent (layout "" :size 1.0 :width -1.0))')
('(0.0 1.0)', '(0.0 1.0)')
```

```fuga clean value=Satz[1.0]
(layout "" :size 1.0)
```
