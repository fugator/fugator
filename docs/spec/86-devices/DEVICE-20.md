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

Bevor die ersten Samples kommen, liest ein Leser mit eigenem `:init` das ([[PORT-09]]):

```fuga clean value=0.5,0.25
(AudioIn mic)
(defisland klang :tick 48000 :block 256 :out [(laut Float :init 0.5)]
  (send (port mic audio :init 0.25) -> laut))
(port klang laut)
```
```fuga clean value=0.5,0.25
(AudioIn mic)
(defisland klang :tick 48000 :block 256 :in [(audio Float :from mic :init 0.25)] :out [(laut Float :init 0.5)]
  (send audio -> laut))
(port klang laut)
```
```fuga clean value=0.0,0.25
(AudioIn mic :channels 2)
(defisland klang :tick 48000 :block 256 :out [(laut Float :init 0.0)]
  (let [x (port mic audio :init (stereo 0.75 0.25))] (send x.right -> laut)))
(port klang laut)
```

Die Samples für einen Block kennt das Modell nicht, und eine Zeile des Drehbuchs lässt ein Mikrofon nur Stille hören. Ein eigener Ausgang, der auch `audio` heißt, trägt keinen Ton:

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
```fuga open=signatures
(AudioIn mic :channels 2)
(port mic level)
;; @ 1 mic audio (stereo 0.5 0.0)
```
```fuga clean value=0.0,0.5
(AudioIn mic)
(defisland klang :tick 48000 :block 256 :out [(laut Float :init 0.0)]
  (send (+ (port mic audio :init 0.25) 0.5) -> laut))
(port klang laut)
;; @ 0 mic audio 0.0
```
```fuga clean value=0.0,0.5
(OscIn pult :port 9000 :out [(audio Float :at "/a" :init 0.0)])
(port pult audio)
;; @ 1 pult audio 0.5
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


def sample_clocked(head):
    """How an island with this head ticks (clock_kind); None for main, which has none."""
    return None if head is None else clock_kind(head)


def islands_reaching(facts):
    """The head of each island with the places its ticks reach: its body, each :init in its head and the operators they call."""
    starts = lambda head: [e.get(':init').path for word in (':in', ':out') for e in entries(head, word) if e.get(':init') is not None] if head else []
    return [(head, reached(paths + starts(head), facts)) for head, paths in island_bodies(facts.top, facts)]


def audio_reads(facts):
    """(the head of the island, the line, the device) for each place that reads the output audio of an AudioIn."""
    mics = {given_name(d): d for d in facts.notes.get('devices', []) if d.items[0].text == 'AudioIn'}
    for head, places in islands_reaching(facts):
        for node in facts.notes.get('port-reads', []):
            if node.items[2].text == 'audio' and node.items[1].text in mics and any(lies_in(node.path, p) for p in places):
                yield head, node.line, mics[node.items[1].text]
    for node in facts.notes.get('islands', []):
        for e in entries(island_head(node), ':in'):
            if e.name.text == 'audio' and e.get(':from') is not None and text_of(e.get(':from')) in mics:
                yield island_head(node), e.node.line, mics[text_of(e.get(':from'))]


def audio_stops(facts):
    for head, line, mic in audio_reads(facts):
        if sample_clocked(head) == 'block':
            leave_open(facts, 'sound-types', f'{given_name(mic)} in Zeile {line}')


AFTER.append(audio_stops)
HOLDS[SOUND] = lambda value, args, holds: type(value) is KINDS['Float']
HOLDS[STEREO] = lambda value, args, holds: isinstance(value, Stereo)


def only_silence(islands, device, port, value):
    """A line of the script that lets a microphone hear a sound: the model knows none (T3 in ADR-0124)."""
    if islands.heads.devices[device].items[0].text == 'AudioIn' and port == 'audio' and value not in (0.0, SILENT):
        not_modelled('signatures', f'{device} hört {show_value(value)}')
    return False


WITHHELD.append(only_silence)
```
