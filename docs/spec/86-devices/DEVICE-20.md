---
type: rule
id: DEVICE-20
title: "Der Ton eines Mikrofons"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-20 Der Ton eines Mikrofons

> Ein Gerät der Art `AudioIn` hat einen Ausgang `audio`: Eine Island im Sample-Takt liest ihn bei einem Kanal als `Float`, bei zweien als `Stereo`, und eine Island mit `:tick (block n :of f)` als `(Block Float n)` oder `(Block Stereo n)`.

Satz N20 zu P4 ([[ADR-0124]]). Im Modell ist `audio` still ([[ADR-0124]], T3); eine Zeile des Drehbuchs dafür kennt es nicht.

```fuga clean value=0.5,0.0
(AudioIn mic)
(defisland klang :tick 48000 :block 256 :in [(audio Float :from mic)] :out [(laut Float :init 0.5)]
  (send (abs audio) -> laut))
(port klang laut)
```
```fuga clean value=0.0,0.5
(AudioIn mic :channels 2)
(defisland klang :tick 48000 :block 256 :out [(laut Float :init 0.0)]
  (let [x (port mic audio)] (send 0.5 -> laut)))
(port klang laut)
```
```fuga clean value=0.5,0.0
(AudioIn mic :channels 2)
(defisland klang :tick 48000 :block 256 :in [(audio Stereo :from mic)] :out [(laut Float :init 0.5)]
  (send (abs audio.right) -> laut))
(port klang laut)
```
```fuga clean open=sound-types
(AudioIn mic)
(defisland klang :tick (block 256 :of 48000) :out [(laut Float :init 0.0)]
  (let [x (port mic audio)] (send 0.5 -> laut)))
(port klang laut)
```
```fuga open=signatures
(AudioIn mic)
(port mic level)
;; @ 1 mic audio 0.5
```

Mit einem Kanal ist ein Sample ein `Float`, mit zweien ein `Stereo` ([[STEREO-56]]):

```fuga finding=E-TYP-09@3
(AudioIn mic)
(defisland klang :tick 48000 :block 256 :out [(laut Int :init 0)]
  (send (port mic audio) -> laut))
(port klang laut)
```
```fuga finding=E-TYP-09@3
(AudioIn mic :channels 2)
(defisland klang :tick 48000 :block 256 :out [(laut Int :init 0)]
  (send (port mic audio) -> laut))
(port klang laut)
```

## Modell

```python
def clock_kind(head):
    """How an island with this head ticks: 'sample' on the sample clock, 'block' on the block clock, else None."""
    return 'block' if clock_written(head.get(':tick'))[0] == 'block' else 'sample' if head.get(':block') is not None else None


def sample_clocked(name, facts):
    """How the island of this name ticks (clock_kind); None for main, which has no head."""
    head = heads_in(facts).get(name)
    return None if head is None else clock_kind(head)


def islands_reaching(facts):
    """Each island with the places its ticks reach: its body and the operators it calls."""
    return [(name, reached(paths, facts)) for name, paths in island_bodies(facts.top, facts).items()]


def audio_reads(facts):
    """(the island, the line, the device) for each place that reads the output audio of an AudioIn."""
    mics = {given_name(d): d for d in facts.notes.get('devices', []) if d.items[0].text == 'AudioIn'}
    for name, places in islands_reaching(facts):
        for node in facts.notes.get('port-reads', []):
            if node.items[2].text == 'audio' and node.items[1].text in mics and any(lies_in(node.path, p) for p in places):
                yield name, node.line, mics[node.items[1].text]
    for node in facts.notes.get('islands', []):
        for e in entries(island_head(node), ':in'):
            if e.name.text == 'audio' and e.get(':from') is not None and text_of(e.get(':from')) in mics:
                yield node.items[1].text, e.node.line, mics[text_of(e.get(':from'))]


def audio_stops(facts):
    for name, line, mic in audio_reads(facts):
        if sample_clocked(name, facts) == 'block':
            leave_open(facts, 'sound-types', f'{given_name(mic)} in Zeile {line}')


AFTER.append(audio_stops)
HOLDS[SOUND] = lambda value, args, holds: value == 0.0      # silence (T3 in ADR-0124)
HOLDS[STEREO] = lambda value, args, holds: value == SILENT
```
