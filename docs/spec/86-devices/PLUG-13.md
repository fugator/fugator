---
type: rule
id: PLUG-13
title: "Eine Taste, die schon vorher gedrückt war"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "`keys_delivered` in [[DEVICE-29]]"
---
# PLUG-13 Eine Taste, die schon vorher gedrückt war

> Eine Taste, die gedrückt ist, wenn das Fenster nach vorn kommt oder ein `Keyboard` beginnt, liefert nichts, bis sie losgelassen und neu gedrückt ist.

Zu #823, Punkt 5 ([[ADR-0176]]). Wer mit Strg-Tab ins Fenster wechselt oder mit Strg-S einen Swap auslöst, der ein `Keyboard` bringt, hat diese Tasten nicht für das Programm gedrückt. Sie stehen weder in `pressed` noch in `held` noch in `text`, und auch ihr Loslassen kommt nicht an, denn zu einem `released` gehört ein `pressed` davor:

```pycon
>>> vorher, runter, hoch = ('before', 'KeyW', 'w'), ('down', 'KeyW', 'w', 'w'), ('up', 'KeyW')
>>> keys_delivered([vorher, runter, hoch])
[]
>>> keys_delivered([vorher, hoch, runter])
[('pressed', 'w'), ('held', ('w',)), ('text', 'w')]
```

Verlässt jemand das Fenster und kommt zurück, zählt neu, was dann gedrückt ist. Eine Taste, die mit Strg zusammen gedrückt wird, schreibt auch dann nichts, wenn das Strg schon vorher da war ([[PLUG-11]]):

```pycon
>>> vorher, runter = ('before', 'KeyW', 'w'), ('down', 'KeyW', 'w', 'w')
>>> keys_delivered([vorher, ('away',), runter])
[('pressed', 'w'), ('held', ('w',)), ('text', 'w')]
>>> keys_delivered([('before', 'ControlLeft', 'Control'), runter])
[('pressed', 'w'), ('held', ('w',))]
>>> keys_delivered([vorher, ('before', 'KeyA', 'a'), ('up', 'KeyA'), runter])
[]
```
