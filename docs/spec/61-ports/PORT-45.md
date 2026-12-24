---
type: rule
id: PORT-45
title: "Ein Ausgang mit :to"
status: decided
decisions:
  - "[[ADR-0124]]"
diagnostic: E-PORT-04
---
# PORT-45 Ein Ausgang mit :to

> Ein Ausgang einer Island mit `:to a` gibt an `a` aus, was die Island an ihn sendet, wenn `a` ein Ausgang für Bild, Ton oder Licht ist, und sendet es an `a`, wenn `a` Nachrichten nimmt.

Satz N74 zu F5, W4 ([[ADR-0124]]). Das ist kein zweiter Weg, sondern derselbe wie `output` und `send`. An `synth` senden mehrere Islands ([[PORT-10]]):

```fuga clean
(AudioOut boxen)
(MidiOut synth :device "K3")
(defisland klang :tick 48000 :block 256 :out [(ton Float :to boxen)] (send 0.5 -> ton))
(defisland a :tick 60 :out [(n (Events NoteEvent) :to synth)] (send (NoteOn 60 0.5) -> n))
(defisland b :tick 60 :out [(n (Events NoteEvent) :to synth)] (send (NoteOff 60) -> n))
```
```fuga clean
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(defisland a :tick 60 :out [(hell Float :to licht.front)] (send 0.5 -> hell))
```

Der Ausgang bleibt daneben ein Port, den man lesen kann:

```fuga clean value=0.0,0.5,0.5
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(defisland a :tick 60 :out [(hell Float :init 0.0 :to licht.front)] (send 0.5 -> hell))
(port a hell)
```

Ist `a` weder das eine noch das andere, gibt es das Ziel nicht:

```fuga finding=E-PORT-04@1
(defisland a :tick 60 :out [(hell Float :to mix)] (send 0.5 -> hell))
```
```fuga finding=E-PORT-04@2
(Gpio knopf :pin 17)
(defisland a :tick 60 :out [(hell Float :to knopf)] (send 0.5 -> hell))
```

Was über `:to` ausgegeben wird, zeigt `gave` in [[86-devices]].

## Modell

```python
@rule('PORT-45')
def to_nothing(facts):
    for node, target, how in named_targets(facts):
        if how == ':to' and '.' not in target and target not in heads_in(facts).sinks and target not in BUILTIN and not from_outside(node, target, facts):
            if declaration_of(target, facts) is None or of_known_kind(target, facts):
                yield Finding('E-PORT-04', node.line, f':to {target}: das ist kein Ausgang und nimmt keine Nachrichten')


BUILTIN = ('show', 'system')
```
