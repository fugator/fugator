---
type: rule
id: DEVICE-42
title: "Das Gerät lässt los"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-42 Das Gerät lässt los

> Verschwindet ein Gerät, liefert es als Letztes für jede gehaltene MIDI-Note ein `NoteOff` und für alles, was in `held` steht, ein `released`.

Satz N42 zu F4 ([[ADR-0124]]). Antwort A der Karte 4, „Das Gerät lässt los“. Das Kabel rutscht heraus, während jemand eine Taste hält; ein Programm, das An und Aus zählt, bleibt richtig:

```fuga clean value=0,0,0,1,1,0,0
(MidiIn tasten :device "Keystation")
(defisland klang :tick 60 :out [(offen Int :init 0)]
  (let [offen (fold (prev offen 0) (port tasten notes)
                (fn [n e] (match e ((NoteOn _ _) (+ n 1)) ((NoteOff _) (max 0 (- n 1))))))]
    (send offen -> offen)))
(port klang offen)
;; @ 2 tasten notes (NoteOn 60 0.9)
;; @ 6 tasten :gone
```

Was schon losgelassen ist, lässt es nicht noch einmal los, und was zweimal gedrückt wurde, zweimal nicht: Eine Note ist gehalten oder nicht.

```fuga clean value=0,2,1,1
(MidiIn tasten)
(count (port tasten notes))
;; @ 1 tasten notes (NoteOn 60 0.9)
;; @ 1 tasten notes (NoteOff 60)
;; @ 2 tasten notes (NoteOn 62 0.9)
;; @ 5 tasten :gone
```

```fuga clean value=0,3,0,2
(MidiIn tasten)
(count (port tasten notes))
;; @ 1 tasten notes (NoteOn 60 0.9)
;; @ 1 tasten notes (NoteOn 62 0.9)
;; @ 1 tasten notes (NoteOn 60 0.9)
;; @ 5 tasten :gone
```

Tasten, Finger und Taster ebenso; ein Taster, der nicht gehalten ist, liefert nichts:

```fuga clean value=0,0,2
(Keyboard tasten)
(count (port tasten released))
;; @ 1 tasten held ["Shift" "A"]
;; @ 3 tasten :gone
```
```fuga clean value=0,0,1
(Gpio knopf :pin 17)
(count (port knopf released))
;; @ 1 knopf held true
;; @ 3 knopf :gone
```
```fuga clean value=0,0,0
(Gpio knopf :pin 17)
(count (port knopf released))
;; @ 1 knopf held true
;; @ 2 knopf held false
;; @ 3 knopf :gone
```

Wer ein Loslassen, das niemand getan hat, unterscheiden will, liest `ok?`. Ein `:timeout` allein lässt nichts los ([[DEVICE-45]]). Ob der Satz auch gilt, wo ein `OscIn` oder `Serial` einen eigenen Ausgang `notes` oder `held` nennt, ist offen ([[NR-218]]).

## Modell

```python
def sent_by(islands, device, port):
    """What a device delivered at one of its outputs, in its order."""
    return [l.value for l in islands.letters.get((device, port), [])]


def named_by_program(islands, device, port):
    """Is this an output the program names, at an OscIn or a Serial (DEVICE-01)?"""
    return port in written_out(islands.heads.devices[device])


def letting_go(islands, device):
    """(output, value) for what a device still holds when it disappears: a NoteOff for each note, a released for each
    thing in held."""
    for port in ('notes', 'held'):
        if named_by_program(islands, device, port) and sent_by(islands, device, port):
            open_question('NR-218', f'was {device} an {port} hält und loslässt')
    notes = []
    for e in sent_by(islands, device, 'notes'):
        notes = [n for n in notes if n != e.payload[0]] + ([e.payload[0]] if e.name == 'NoteOn' else [])
    held = (sent_by(islands, device, 'held') or [Items()])[-1]
    held = (UNIT,) * held if isinstance(held, bool) else held
    return [('notes', Case('NoteOff', (n,))) for n in notes] + [('released', x) for x in held]


LETTING_GO.append(letting_go)
```
