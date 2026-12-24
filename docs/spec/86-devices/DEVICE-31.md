---
type: rule
id: DEVICE-31
title: "Gehalten ist nicht noch einmal gedrückt"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`keys_delivered` in [[DEVICE-29]]"
---
# DEVICE-31 Gehalten ist nicht noch einmal gedrückt

> Eine Taste, die gehalten wird, liefert kein zweites `pressed`.

Satz N31 zu P5 ([[ADR-0124]]). `text` wiederholt, wie das System es einstellt.

```pycon
>>> keys_delivered([('down', 'KeyA', 'a', 'a'), ('down', 'KeyA', 'a', 'a')])
[('pressed', 'a'), ('held', ('a',)), ('text', 'a'), ('text', 'a')]
```
