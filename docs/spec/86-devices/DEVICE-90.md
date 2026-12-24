---
type: rule
id: DEVICE-90
title: "Was OscOut nimmt"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-90 Was OscOut nimmt

> Ein Gerät der Art `OscOut` nimmt Nachrichten vom Typ `OscMessage`.

Satz N90 zu P16 ([[ADR-0124]]). Jedes `send` ist eine Nachricht, keine fällt weg; wer weniger senden will, schreibt `(when (changed? x) (send …))`.

```pycon
>>> text = '''(OscOut qlab :address "10.0.0.5" :port 53000)
... (Gpio knopf :pin 17)
... (for-each [_ (port knopf pressed)]
...   (send (osc "/cue/3/go") -> qlab))
... ;; @ 2 knopf pressed
... ;; @ 3 knopf pressed'''
>>> [[f'{v}->{target}' for target, v, line in effects] for value, effects in run_session(text, 4)]
[[], [], ['/cue/3/go->qlab', '/cue/3/go->qlab'], []]
```
```fuga finding=E-TYP-09@2
(OscOut qlab :address "10.0.0.5" :port 53000)
(send 1.0 -> qlab)
```
```fuga finding=E-TYP-09@3
(OscOut qlab :address "10.0.0.5" :port 53000)
(send
  1.0
  -> qlab)
```
```fuga clean
(OscOut qlab :address "10.0.0.5" :port 53000)
(defisland a :tick 60 :out [(raus (Events OscMessage) :to qlab)]
  (send (osc "/go") -> raus))
```

Auch in einer Island, die daneben an ihren eigenen Ausgang sendet, und mit einem Wert auf der GPU ([[GPU-11]]):

```fuga finding=E-TYP-09@4
(OscOut qlab :address "10.0.0.5" :port 53000)
(defisland a :tick 60 :out [(n Int :init 0)]
  (send 1 -> n)
  (send 1.0 -> qlab))
```
```fuga finding=E-TYP-09@2 size=2x1
(OscOut qlab :address "10.0.0.5" :port 53000)
(send (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) -> qlab)
```

Zwei Drücke geben zwei Nachrichten, auch in einem Tick:

```fuga clean value=(),(),(),() effects=-,-,/cue/3/go->qlab;/cue/3/go->qlab,-
(OscOut qlab :address "10.0.0.5" :port 53000)
(Gpio knopf :pin 17)
(for-each [_ (port knopf pressed)]
  (send (osc "/cue/3/go") -> qlab))
;; @ 2 knopf pressed
;; @ 3 knopf pressed
```

## Modell

```python
MESSAGES = {'OscOut': ('OscMessage',), 'Serial': ('String',), 'MidiOut': ('NoteEvent', 'ControlChange')}     # kind -> the types it takes, or function(declaration) -> them, none where its declaration has a finding


def for_a_device(sink, value, got, t):
    """A message has a type its device takes."""
    types = MESSAGES[sink.node.items[0].text]
    types = types(sink.node) if callable(types) else types

    def check():
        typ = seen(got, t)
        if types and typ != ANY and show_type(typ) not in types:
            t.report('E-TYP-09', t.origin(value).line, f'{given_name(sink.node)} nimmt {" oder ".join(types)}, nicht {show_type(typ)}')
    t.known(got, check)


TAKEN['messages'] = for_a_device
```
