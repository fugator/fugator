---
type: rule
id: LETTER-29
title: "Die Ausdehnung bei einer Größe von 0"
status: decided
decisions:
  - "[[ADR-0161]]"
implementation: "`set_text` in [[LETTER-08]]"
---
# LETTER-29 Die Ausdehnung bei einer Größe von 0

> Ist `:size` nicht größer als 0, ist seine Ausdehnung (0, 0).

Satz N29 zu P3 ([[ADR-0161]]):

```pycon
>>> first_value(r'(extent (layout "a\nb" :size -1.0))'), first_value('(extent (layout "a" :size 0.0))')
('(0.0 0.0)', '(0.0 0.0)')
```
