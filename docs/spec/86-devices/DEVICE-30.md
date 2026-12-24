---
type: rule
id: DEVICE-30
title: "Losgelassen heißt eine Taste wie gedrückt"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`keys_delivered` in [[DEVICE-29]]"
---
# DEVICE-30 Losgelassen heißt eine Taste wie gedrückt

> `released` und `held` eines `Keyboard` nennen eine Taste, wie `pressed` sie genannt hat.

Satz N30 zu P5 ([[ADR-0124]]). Wer Umschalt vor dem a loslässt, bekommt für die Taste trotzdem `"A"` zurück; so bleibt keine hängen.

```pycon
>>> keys_delivered([('down', 'ShiftLeft', 'Shift', ''), ('down', 'KeyA', 'A', 'A'), ('up', 'ShiftLeft'), ('up', 'KeyA')])[5:]
[('released', 'Shift'), ('held', ('A',)), ('released', 'A'), ('held', ())]
>>> keys_delivered([('up', 'KeyB')])
[]
```
