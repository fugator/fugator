---
type: rule
id: PLUG-19
title: "Ein Loslassen, das verloren ging"
status: decided
decisions:
  - "[[ADR-0183]]"
---
# PLUG-19 Ein Loslassen, das verloren ging

> Ist ein Gerät der Art `MidiOut` wieder da, endet dort als Erstes jede gehaltene Note, deren `NoteOff` verloren ging, während es weg war.

Zu #971, Punkt 2 ([[ADR-0183]]). Was man an ein Gerät sendet, das nicht da ist, ist verloren ([[DEVICE-75]]). Ein Synthesizer mit eigenem Netzteil klingt aber weiter, wenn das Kabel zum Rechner herausrutscht, und ein verlorenes `NoteOff` ließe seine Note für immer stehen. Hier klingen zwei Noten, als das Kabel nach Tick 0 geht. Das Programm lässt die 60 in Tick 2 los und die 64 erst in Tick 5. Vor Tick 4 ist das Kabel wieder da, und als Erstes endet die 60:

```pycon
>>> def kommt_an(schritte, zeilen):
...     wann = ' '.join(f'(when (= n {k}) (do ' + ' '.join(f'(send ({m}) -> synth)' for m in was.split(', ')) + '))' for k, was in schritte.items())
...     islands = run_until(f'(MidiOut synth :device "K3")\n(let [n (+ (prev n -1) 1)] (do {wann}))\n' + zeilen, 8)
...     return [str(m) for m in received(islands, 'synth')]
>>> weg = ';; @ 1 synth :gone\n;; @ 7 synth :back'
>>> kommt_an({0: 'NoteOn 60 1.0, NoteOn 64 1.0', 2: 'NoteOff 60', 5: 'NoteOff 64'}, weg)
['(NoteOn 60 1.0)', '(NoteOn 64 1.0)', '(NoteOff 60)', '(NoteOff 64)']
>>> kommt_an({0: 'NoteOn 60 1.0', 2: 'NoteOff 60', 4: 'NoteOn 60 0.5'}, weg)       # gleich danach neu angeschlagen
['(NoteOn 60 1.0)', '(NoteOff 60)', '(NoteOn 60 0.5)']
>>> kommt_an({0: 'NoteOn 60 1.0', 2: 'NoteOff 60', 3: 'NoteOff 60'}, weg)          # zweimal verloren
['(NoteOn 60 1.0)', '(NoteOff 60)']
>>> kommt_an({0: 'NoteOn 60 1.0, NoteOff 60, NoteOn 64 1.0', 2: 'NoteOff 60, NoteOn 67 1.0', 3: 'NoteOff 67, ControlChange :number 7 :value 1.0'}, weg)
['(NoteOn 60 1.0)', '(NoteOff 60)', '(NoteOn 64 1.0)']
>>> kommt_an({0: 'NoteOn 60 1.0', 2: 'NoteOff 60', 4: 'NoteOn 60 0.5'}, weg + '\n;; @ 9 synth :gone\n;; @ 11 synth :back')
['(NoteOn 60 1.0)', '(NoteOff 60)', '(NoteOn 60 0.5)']
```

Im ersten Beispiel klingt die 64 ohne Unterbrechung durch: Ein langer Ton, den das Programm noch hält, reißt nicht ab, nur weil das Kabel kurz draußen war. Ein Ende genügt, und wo das Gerät keine Note hält, kommt nichts nach, weder für eine, die schon vorher zu Ende war, noch für eine, deren `NoteOn` selbst verloren ging. Auch ein `NoteOn` oder ein Regler kommt nicht nach. Geht das Gerät ein zweites Mal weg, zählt nur, was seitdem verloren ging.

Ein anderes Gerät bekommt nichts nach ([[DEVICE-75]]).

## Modell

```python
def ends_late(kind, reached, lost):
    """What a device gets first when it is back, by what reached it and what went lost while it was away: at a MidiOut the
    end of each note that is held there."""
    def is_held(number):
        return ([m.name for m in reached if m.name in ('NoteOn', 'NoteOff') and m.payload[0] == number] or [None])[-1] == 'NoteOn'
    return [m for m in dict.fromkeys(lost) if m.name == 'NoteOff' and is_held(m.payload[0])] if kind == 'MidiOut' else []
```
