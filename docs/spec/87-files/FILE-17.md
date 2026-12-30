---
type: rule
id: FILE-17
title: "Bei jedem Event von vorn"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-17 Bei jedem Event von vorn

> In `(texture v :on e)` und `(audio q :on e)` ist `t` die Summe von `tick-dt` seit dem letzten Tick, dem ein Event in `e` zugestellt ist.

Satz N17 zu P7 ([[ADR-0133]]). Für einen Gong oder einen Film auf Knopfdruck. In einer Island auf dem Raster, damit der Hinweis [[ISLAND-37]] nicht kommt:

```fuga clean value=1 ticks=1
(Gpio knopf :pin 17)
(Sound gong :file "gong.wav")
(AudioOut boxen)
(defisland spiel :tick 60
  (output boxen (audio gong :on (port knopf pressed))))
1
```

Der Druck kommt in Tick 2 an; ein zweiter in Tick 4 beginnt von vorn:

```fuga finding=W-HINWEIS-20@3 value=Ton[],Ton[],Ton[gong@0.0],Ton[gong@0.01666666753590107],Ton[gong@0.0]
(Gpio knopf :pin 17)
(Sound gong :file "gong.wav")
(audio gong :on (port knopf pressed))
;; @ 0 gong (Sound :duration 1.5)
;; @ 2 knopf pressed
;; @ 6 knopf pressed
```

In einem Zweig, der pausiert, zählt die Zeit nicht weiter ([[EVERY-14]]):

```fuga clean value=Ton[],Ton[gong@0.0],Ton[gong@0.01666666753590107],Ton[],Ton[gong@0.03333333507180214]
(Trigger los)
(Sound gong :file "gong.wav")
(let [n (+ (prev n -1) 1)]
  (if (= n 3) (silence) (audio gong :on (port show los))))
;; @ 0 gong (Sound :duration 1.5)
;; @ 0 los
```

`:on` ist Zustand; in einem `fn` steht es darum nicht ([[FN-02]]), und in einem Operator macht es dessen Aufruf zu einem mit Zustand:

```fuga finding=E-REIN-01@3
(Trigger los)
(Sound gong :file "gong.wav")
(let [f (fn [] (audio gong :on (port show los)))]
  (f))
```

Ein Film beginnt ebenso von vorn:

```pycon
>>> pictures('''(Trigger los)
... (Video film :file "wal.mp4")
... (texture film :on (port show los))
... ;; @ 0 film (Video :fps 60 :duration 4.0 :size 1 1)
... ;; @ 0 los''', 4)
[None, 0.0, 1.0, 2.0]
```

## Modell

```python
def since_event(node, events, env, run):
    """The sum of tick-dt since the last tick with an event; None before the first (FILE-18)."""
    cell = (node.path, 'on')
    before, got = run.cells.get(cell), evaluate(events, env, run)
    run.fresh[cell] = 0 if len(got) else None if before is None else before + lapse(node.path, run).whole
    return run.fresh[cell]


def restarted(facts):
    """(the form, the events) for each read of a source with :on."""
    return [(node, call_parts(node)[1][':on']) for node in facts.notes.get('file-reads', []) if ':on' in call_parts(node)[1]]


CELLS.append(lambda facts: [(node, f'{text_of(node)} zählt die Zeit seit dem letzten Event') for node, events in restarted(facts)])
NATIVE_STATE.append(restarted)
```
