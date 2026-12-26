---
type: rule
id: CUE-33
title: "Send"
status: decided
decisions:
  - "[[ADR-0170]]"
---
# CUE-33 Send

> Hinter `:do` und `:then` steht ein Vektor von Aktionen: `(Send i p v)` schickt `v` von `show` an den Eingang `p` der Island `i`, `(Send g v)` an das Gerät `g`.

Satz N33 zu P6 ([[ADR-0170]]). An eine Island, die auf einen Cue wartet, und an ein Gerät:

```pycon
>>> islands = run_until('''(OscOut saal :address "10.0.0.5" :port 9000)
... (defenum CanvasCmd (Clear))
... (defisland welt :tick 120 :in [(cmd (Events CanvasCmd))] :out [(n Float :init 0.0)]
...   (let [n (+ (prev n 0.0) (float (count cmd)))] (send n -> n)))
... (Cues M (Cue 9 :do [(Send saal (osc "/aus")) (Send welt cmd (Clear)) (Send saal (osc "/licht" 0.5))]))
... (port welt n)
... ;; @ 2 (Go M)
... ;; @ 6 (Go M :cue 9)''', 5)
>>> [(at == SHOW.time(k), show_value(m)) for k, (at, m) in zip((2, 2, 6, 6), islands.given['saal'])]
[(True, '/aus'), (True, '/licht[0.5]'), (True, '/aus'), (True, '/licht[0.5]')]
>>> [(letter.message.tick, show_value(letter.value)) for letter in islands.letters[('show', ('welt', 'cmd'))]]
[(2, '(Clear)'), (6, '(Clear)')]
```

Was `Send` schickt, hat den Typ des Eingangs ([[PORT-17]]) oder dessen, was das Gerät nimmt:

```fuga finding=E-TYP-09@6,E-TYP-09@7
(OscOut saal :address "10.0.0.5" :port 9000)
(defenum CanvasCmd (Clear))
(defisland welt :tick 120 :in [(cmd (Events CanvasCmd))] :out [(n Float :init 0.0)]
  (let [n (+ (prev n 0.0) (float (count cmd)))] (send n -> n)))
(Cues M
  (Cue 1 :do [(Send welt cmd 5)])
  (Cue 2 :then [(Send saal "/aus")]))
```

## Modell

```python
def type_sends(t):
    """What a Send gives an island has the type of its input, what it gives a device one that the device takes."""
    heads = heads_of(t)
    for action in [a for a in actions_in(t.facts.top) if send_of(a) is not None]:
        target, port, value = send_of(action)
        got, entry = type_of(value, t), input_named(heads, target, port)
        if entry is not None:
            t.expect(value_type(entry, t), got, value, f'der Eingang {port.text} von {target.text}')
        elif port is None and takes_messages(heads, target):
            given_type(target.text, value, got, action, t)


DEFINE.append(type_sends)


def input_named(heads, target, port):
    """The input of an island that a Send names; None where there is none."""
    named = entries(heads[target.text], ':in') if port is not None and target.text in heads else ()
    return next((e for e in named if e.name.text == port.text), None)


def takes_messages(heads, target):
    """Is this a device that takes messages?"""
    return target.text in heads.sinks and heads.sinks[target.text].what == 'messages'
```
