---
type: rule
id: DEVICE-76
title: "Was die Boxen nehmen"
status: decided
decisions:
  - "[[ADR-0124]]"
  - "[[ADR-0133]]"
diagnostic: E-TYP-09
---
# DEVICE-76 Was die Boxen nehmen

> Ein Gerät der Art `AudioOut` nimmt aus einer Island im Sample-Takt `Float` und `Stereo`, aus einer mit `:tick (block n :of f)` `(Block Float n)` und `(Block Stereo n)` und aus jeder anderen `Audio`; anderes ist `E-TYP-09`.

Satz N76 zu P4 ([[ADR-0124]]), mit `Audio` aus Satz N22 ([[ADR-0133]], [[FILE-22]]). `Stereo` ist ein Sample für zwei Lautsprecher ([[STEREO-56]]); `Block` kennt das Modell nicht (Kasten `sound-types` in [[86-devices]]).

```fuga clean value=1
(AudioOut boxen)
(defisland klang :tick 48000 :block 256
  (output boxen 0.5))
1
```
```fuga clean value=1
(AudioOut boxen)
(defisland klang :tick 48000 :block 256
  (output boxen (stereo 0.5 0.25)))
1
```
```fuga finding=E-TYP-09@3
(AudioOut boxen)
(defisland klang :tick 48000 :block 256
  (output boxen "laut"))
1
```

Aus `main` und aus einer Island mit 60 Hz, auch über einen Operator und über `:to`:

```fuga finding=E-TYP-09@2
(AudioOut boxen)
(output boxen 0.5)
```
```fuga finding=E-TYP-09@2
(AudioOut boxen)
(output boxen (stereo 0.5 0.25))
```
```fuga finding=E-TYP-09@3
(AudioOut boxen)
(defop piep [] -> Unit
  (output boxen 0.5))
(piep)
```
```fuga finding=E-TYP-09@3
(AudioOut boxen)
(defisland bild :tick 60
  :out [(ton Float :to boxen)]
  (send 0.5 -> ton))
```
```fuga clean
(AudioOut boxen)
(defisland klang :tick 48000 :block 256 :out [(ton Float :to boxen)]
  (send 0.5 -> ton))
```
```fuga clean open=sound-types
(AudioOut boxen)
(defisland klang :tick (block 256 :of 48000)
  (output boxen 0.5))
```

Was der Kopf sagt, zählt, nicht wie groß der Block ist:

```fuga clean value=1
(AudioOut boxen)
(defisland klang :tick 48000 :block 1 (output boxen 0.5))
1
```
```fuga clean open=sound-types
(AudioOut boxen)
(defisland klang :tick (block 1 :of 48000) (output boxen 0.5))
1
```

Was ein Loch gibt, weiß noch niemand; an einem Ausgang für Ton ist es kein Fehler ([[TYPE-35]]):

```fuga clean value=_ unfinished=2
(AudioOut boxen)
(output boxen _)
```

Es zählt die Island, die ausgibt, auch wenn eine zweite im Sample-Takt denselben Namen hat ([[ISLAND-16]]):

```fuga finding=E-NAME-02@4,E-PORT-01@5,E-TYP-09@5
(AudioOut boxen)
(defisland a :tick 48000 :block 256
  (output boxen 0.5))
(defisland a :tick 60
  (output boxen 0.5))
```

```fuga finding=E-NAME-02@4,E-PORT-01@4,E-TYP-09@4
(AudioOut boxen)
(defisland a :tick 48000 :block 256 :out [(ton Float :to boxen)]
  (send 0.5 -> ton))
(defisland a :tick 60 :out [(ton Float :to boxen)]
  (send 0.5 -> ton))
```

## Modell

```python
def for_the_boxes(sink, value, got, t):
    """A sample as a Float or a Stereo, or an Audio; which of them fits the island that gives it, the rule says."""
    def check():
        whole = seen(got, t)
        if whole != ANY:                                  # which of them a hole gives, nobody knows yet (TYPE-35)
            t.facts.note('sound-given', (value.path, whole == AUDIO))
        if whole not in (AUDIO, SAMPLE):
            t.expect(FLOAT, got, value, f'was {given_name(sink.node)} spielt')
    t.known(got, check)


TAKEN['sound'] = for_the_boxes


def sound_given(facts):
    """(the head of the island, form, target) for each output to an AudioOut that a tick of the island reaches, also through :to."""
    sinks = {target for target, sink in heads_in(facts).sinks.items() if sink.what == 'sound'}
    for head, places_ in islands_reaching(facts):
        for node, target, how in named_targets(facts):
            if target in sinks and how != 'send' and gives_there(head, places_, node, how):
                yield head, node, target


def sound_stops(facts):
    for head, node, target in sound_given(facts):
        if sample_clocked(head) == 'block':
            leave_open(facts, 'sound-types', f'{target} in Zeile {node.line}')


AFTER.append(sound_stops)


@rule('DEVICE-76')
def sound_from_elsewhere(facts):                         # what is given, the typer has noted (for_the_boxes)
    wrong = {(node.line, target) for head, node, target in sound_given(facts)
             for p, audio in facts.notes.get('sound-given', []) if lies_in(p, node.path) and audio != (sample_clocked(head) is None)}
    for line, target in sorted(wrong):
        yield Finding('E-TYP-09', line, f'an {target} gibt eine Island im Sample- oder Block-Takt Samples aus und jede andere Audio')
```
