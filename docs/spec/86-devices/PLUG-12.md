---
type: rule
id: PLUG-12
title: "Wer das Fenster verlässt, lässt die Tasten los"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "`keys_delivered` in [[DEVICE-29]]"
---
# PLUG-12 Wer das Fenster verlässt, lässt die Tasten los

> Kommt ein anderes Fenster nach vorn, liefert ein `Keyboard` für jede Taste in `held` ein `released`, in der Folge, in der sie gedrückt wurden, und `held` ist leer.

Zu #823, Punkt 4 ([[ADR-0176]]). Welche Taste jemand loslässt, während ein anderes Fenster vorn ist, sagt das System keinem Programm. Ohne diesen Satz bliebe sie in `held`, bis man sie noch einmal drückt, und die Figur liefe weiter. Dasselbe tut ein Gerät, das verschwindet ([[DEVICE-42]]); das `Keyboard` ist aber weiter da:

```pycon
>>> w, umschalt = ('down', 'KeyW', 'w', 'w'), ('down', 'ShiftLeft', 'Shift', '')
>>> keys_delivered([w, umschalt, ('away',)])[5:]
[('released', 'w'), ('held', ('Shift',)), ('released', 'Shift'), ('held', ())]
>>> keys_delivered([w, ('away',), ('up', 'KeyW')]) == keys_delivered([w, ('away',)])
True
```

```fuga clean value=0,1,0,0
(Keyboard tasten)
(count (port tasten held))
;; @ 1 tasten held (list "w")
;; @ 2 tasten held (list String)
;; @ 2 tasten released "w"
```
