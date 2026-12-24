---
type: rule
id: DEVICE-15
title: "Die 0 eines Knopfs ist kein Event"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-15 Die 0 eines Knopfs ist kein Event

> An einem Eintrag vom Typ `(Events Unit)` und an einem Fall ohne Felder ist eine Nachricht, deren einziges Argument 0, 0.0 oder falsch ist, kein Event.

Satz N15 zu F9 ([[ADR-0124]]). Antwort A der Karte 9, „Ein Go, die 0 zählt nicht“: Ein Taster schickt 1 beim Drücken und 0 beim Loslassen, und ein Druck ist ein Event. Wer die 0 hören will, liest `(go (Events Float) :at "/go")`.

```pycon
>>> trees = read('(defenum Befehl (Go))\n(OscIn pult :port 8000 :out [(op (Events Befehl) :at "/pult") (go (Events Unit)) (zahl (Events Float) :at "/go")])')
>>> [delivered(trees, '/pult/Go', [v]) for v in (0, 0.0, False)]
[[], [], []]
>>> delivered(trees, '/go', [0])
[('zahl', 0.0)]
```

Gleich, ob die 0.0 mit 32 oder mit 64 Bit kommt ([[DEVICE-96]]):

```pycon
>>> trees = read('(OscIn pult :port 8000 :out [(go (Events Unit)) (zahl (Events Float) :at "/go")])')
>>> delivered(trees, '/go', [Single(0.0)]), delivered(trees, '/go', [Single(1.0)])
([('zahl', 0.0)], [('go', ()), ('zahl', 1.0)])
```

Die Inspizienz drückt „Go“ und lässt los ([[SZ-07]]). `/pult/Go 1` kommt bei k = 2, `/pult/Go 0` bei k = 5; im Drehbuch steht nur, was geliefert wird, und aus „Aus“ wird „Standby“, nicht gleich die Show:

```pycon
>>> pult = '''(defenum OpCmd (Go) (Stop))
... (OscIn pult :port 8000 :out [(op (Events OpCmd) :at "/pult")])
... '''
>>> geliefert = [(k, str(v)) for k, x in ((2, 1), (5, 0)) for name, v in delivered(read(pult), '/pult/Go', [x])]
>>> geliefert
[(2, '(Go)')]
>>> ablauf = '''(defisland ablauf :tick 60
...   :out [(akt Int :init 0)]
...   (let [akt (fold (prev akt 0) (port pult op)
...               (fn [n c] (match c ((Go) (+ n 1)) ((Stop) 0))))]
...     (send akt -> akt)))
... (port ablauf akt)'''
>>> [v for v, e in run_session(pult + ablauf + ''.join(f'\n;; @ {k} pult op {v}' for k, v in geliefert), 7)]
[0, 0, 0, 1, 1, 1, 1]
```

## Modell

```python
def counts(args):
    """Is a message for an event without a value one: not where its only argument is 0, 0.0 or false."""
    return not (len(args) == 1 and isinstance(args[0], (int, float)) and args[0] == 0)
```
