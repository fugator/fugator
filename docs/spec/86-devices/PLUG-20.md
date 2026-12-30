---
type: rule
id: PLUG-20
title: "Ein Loslassen ohne Drücken"
status: decided
decisions:
  - "[[ADR-0183]]"
---
# PLUG-20 Ein Loslassen ohne Drücken

> Ein `NoteOff` für eine Note, die dort nicht gehalten ist, liefert ein Gerät der Art `MidiIn` nicht.

Zu #971, Punkt 3 ([[ADR-0183]]). Ändert ein Swap `:device` oder `:channel` eines `MidiIn`, während ein Finger eine Taste hält, muss der Host das Gerät neu öffnen, und es lässt los ([[DEVICE-54]], [[DEVICE-42]]). Hebt sich der Finger danach, käme für dieselbe Note ein zweites `NoteOff`, und wer mitzählt, was klingt, stünde bei −1:

```pycon
>>> def after_swap(before, after, lines, ticks=8):
...     s = begin(read(before), {}, text=before + lines)
...     while s.done['main'] < 2:
...         next_instant(s.islands, s.cells, s.done)
...     s = SWAPS[0](s, read(after), False)
...     return [show_value(v) for _ in range(40) for n, v, e in next_instant(s.islands, s.cells, s.done) if n == 'main'][:ticks - 2]
>>> zaehler = """(defisland zaehler :tick 60 :in [(notes (Events NoteEvent) :from tasten)] :out [(klingen Int :init 0)]
...   (let [n (fold (prev n 0) notes (fn [n e] (match e ((NoteOn _ _) (+ n 1)) ((NoteOff _) (- n 1)))))] (send n -> klingen)))
... (port zaehler klingen)"""
>>> drehbuch = """
... ;; @ 1 tasten notes (NoteOn 60 0.9)
... ;; @ 9 tasten notes (NoteOff 60)
... ;; @ 11 tasten notes (NoteOn 60 0.9)"""
>>> after_swap('(MidiIn tasten)\n' + zaehler, '(MidiIn tasten :channel 2)\n' + zaehler, drehbuch)
['1', '1', '0', '0', '0', '1']
>>> after_swap('(MidiIn tasten)\n' + zaehler, '(MidiIn tasten)\n' + zaehler, drehbuch)      # dieselbe Taste
['1', '1', '1', '1', '0', '1']
```

Ebenso, wo jemand eine Taste schon hielt, bevor die Show begann, wie an einem `Keyboard` ([[PLUG-13]]), oder wo das Kabel dazwischen draußen war:

```fuga clean value=0,0,1,0
(MidiIn tasten)
(count (port tasten notes))
;; @ 1 tasten notes (NoteOff 60)
;; @ 2 tasten notes (NoteOn 60 0.9)
```

```fuga clean value=0,1,0,1,0,0,1,0
(MidiIn tasten)
(count (port tasten notes))
;; @ 1 tasten notes (NoteOn 60 0.9)
;; @ 5 tasten :gone
;; @ 7 tasten :back
;; @ 9 tasten notes (NoteOff 60)
;; @ 11 tasten notes (NoteOn 60 0.9)
```

Gezählt wird je Note, und ein `NoteOff` für eine andere hebt sie nicht auf:

```fuga clean value=0,1,0,1,0
(MidiIn tasten)
(count (port tasten notes))
;; @ 1 tasten notes (NoteOn 60 0.9)
;; @ 3 tasten notes (NoteOff 62)
;; @ 5 tasten notes (NoteOff 60)
;; @ 7 tasten notes (NoteOff 60)
```

Steht der `MidiIn` für mehrere Instrumente, meint „dort“ das Instrument, von dem das `NoteOff` kommt ([[PLUG-06]]). Eine Zeile des Drehbuchs nennt keines: Ist eine Note zweimal gedrückt, kommen auch zwei `NoteOff` herein.

## Modell

```python
def nothing_to_end(islands, device, port, value):
    """Is this a NoteOff of a MidiIn on which the note is not held? What it held it let go of when it disappeared (DEVICE-42)."""
    if islands.heads.devices[device].items[0].text != 'MidiIn' or getattr(value, 'name', None) != 'NoteOff':
        return False
    held = 0
    for l in sorted(islands.letters.get((device, 'notes'), []) + islands.letters.get((device, THERE), []), key=lambda l: (l.message.tick, l.message.n)):
        if l.port == THERE:
            held = 0
        elif l.value.payload[0] == value.payload[0]:
            held += 1 if l.value.name == 'NoteOn' else -1
    return held <= 0


WITHHELD.append(nothing_to_end)
```
