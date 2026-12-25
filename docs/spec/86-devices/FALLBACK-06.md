---
type: rule
id: FALLBACK-06
title: "Ein Standbild, das sich nicht zeigen lässt"
status: decided
decisions:
  - "[[ADR-0125]]"
implementation: "`step_now` in [[FALLBACK-03]]"
---
# FALLBACK-06 Ein Standbild, das sich nicht zeigen lässt

> Lässt sich die Datei eines `(still datei)` nicht zeigen, gilt an seiner Stelle der nächste Schritt, und nach dem letzten Schwarz.

Satz S14f zu P14 ([[ADR-0125]]). In `[:last-frame 2.0 (still "pause.png") :black]` hat das Standbild keine Dauer und gilt ohne Ende; das Schwarz dahinter ist für den Fall, dass die Datei fehlt. So liest es auch `ne-abschluss.md` 6.3 Punkt 9: „das Standbild oder Schwarz aus der Kette“. Die Dauer eines Standbilds, das fehlt, zählt nicht mit, und fehlt das des letzten Schritts, wird es schwarz.

```pycon
>>> def wand(kette, dateien):
...     venue = f'(Venue Foyer (Output wand :display 1 :fallback {kette}))'
...     return [shown_after(venue, 'wand', s, ':show', dateien) for s in (1.0, 10.0, 60.0)]
>>> wand('[:last-frame 2.0 (still "pause.png") :black]', ['pause.png'])
[':last-frame', '(still "pause.png")', '(still "pause.png")']
>>> wand('[:last-frame 2.0 (still "pause.png") :black]', [])
[':last-frame', ':black', ':black']
>>> wand('[:last-frame 2.0 (still "pause.png") 30.0 (still "ende.png")]', ['ende.png'])
[':last-frame', '(still "ende.png")', '(still "ende.png")']
>>> wand('[:last-frame 2.0 (still "pause.png")]', []), wand('[(still "pause.png")]', [])
([':last-frame', ':black', ':black'], [':black', ':black', ':black'])
```
