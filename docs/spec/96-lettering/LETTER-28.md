---
type: rule
id: LETTER-28
title: "Eine Größe von 0 zeichnet nichts"
status: decided
decisions:
  - "[[ADR-0161]]"
implementation: "`set_text` in [[LETTER-08]]"
---
# LETTER-28 Eine Größe von 0 zeichnet nichts

> Ist `:size` nicht größer als 0, zeichnet der Text nichts.

Satz N28 zu P3 ([[ADR-0161]]). So wächst ein Titel aus dem Nichts:

```fuga clean value=Satz[0.0],Satz[1.0|a@-0.5/-0.5]
(let [k (+ (prev k -1.0) 1.0)]
  (layout "a" :size k))
```

```fuga clean value=Satz[-1.0]
(layout "a" :size -1.0)
```

```pycon
>>> picture('(text "a" :size 0.0)', 4, 2)
'4x2[0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0]'
```

NaN ist nicht größer als 0 ([[NUM-18]]):

```pycon
>>> picture('(text "a" :size (/ 0.0 0.0))', 4, 2)
'4x2[0.0;0.0;0.0;0.0|0.0;0.0;0.0;0.0]'
```
