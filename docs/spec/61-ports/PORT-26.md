---
type: rule
id: PORT-26
title: "control liest aus show"
status: decided
decisions:
  - "[[ADR-0056]]"
---
# PORT-26 control liest aus show

> `(control c)` liest wie `(port show c)`, mit `:latest`.

Aus Z9 ([[ADR-0056]]), erster Satz, mit kern 7 Nr. 8 und E15. Vor der ersten Nachricht gilt der `:default` ([[PORT-29]]). `(port show c)` selbst schreibt kein Beispiel: `show` ist keine Island des Programms, und das Modell hält daran am Kasten `sources` ([[PORT-18]]).

Das Beispiel des Dokuments: Ändert sich der Fader in Tick 5 von `show` (41,667 ms), liest `main` den neuen Wert in Tick 3 (50 ms):

```pycon
>>> text = '''(Control helligkeit :default 0.8)
... (control helligkeit)'''
>>> island_values(text, 'main', 4, faders={'helligkeit': {5: 0.3}})
[0.8, 0.8, 0.8, 0.3]
```

Ohne Fader liest `main` immer den `:default`:

```fuga clean value=0.8,0.8,0.8
(Control helligkeit :default 0.8)
(control helligkeit)
```
