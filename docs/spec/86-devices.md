---
type: chapter
title: "Geräte und Ausgänge"
status: draft
date: 2026-12-22
needs:
  - "[[56-records]]"
  - "[[62-effects]]"
  - "[[64-collections]]"
  - "[[65-stored]]"
  - "[[67-rasters]]"
  - "[[69-swap]]"
  - "[[70-modules]]"
  - "[[73-library]]"
  - "[[74-time]]"
  - "[[76-camera]]"
  - "[[77-draw]]"
  - "[[72-sources]]"
---
# Geräte und Ausgänge

Was Sensoren, Mikrofone, Tasten, Kameras und MIDI einem Programm liefern, wie es erfährt, dass eines fehlt, und wohin es Bild, Ton, Licht und Nachrichten gibt. Die Sätze stehen in [[ADR-0124]]; die Nummer einer Regel `DEVICE-n` ist die ihres Satzes Nn dort, darum fehlen in der Reihe Nummern: Diese Sätze stehen bei den Ports ([[61-ports]]) und beim Stift ([[72-sources]]). Womit Licht hinausgeht, sagen die Regeln `LIGHT-n` ([[ADR-0152]]), wie die Leute vor einer Kamera ins Programm kommen, die Regeln `TRACK-n` ([[ADR-0169]]), wie Bilder über NDI kommen und gehen, das Kapitel [[99-ndi]], und wie eine Show einem Timecode folgt, die Regeln `TC-n` ([[ADR-0202]]).

Ein Programm liest ein Gerät wie eine Island, mit `(port g n)` oder einem Eingang `(n Typ :from g)` ([[SRC-01]], [[SRC-02]]). An einen Ausgang für Bild, Ton oder Licht gibt es mit `output` aus, an ein Gerät, das Nachrichten nimmt, sendet es mit `send`. Zwischen Kabel und Programm steht der Host. Was er aus einer Nachricht macht und was aus einem Wert am Kabel wird, zeigen Funktionen dieses Kapitels in Sitzungen; ein Drehbuch schreibt schon den fertigen Wert ([[ADR-0091]]). Was ein Host allein tut, etwa einen Port öffnen oder die Abtastrate umrechnen, rechnet das Modell nicht.

## Die Arten

Welche Angaben eine Art kennt, was der Host braucht, um das Gerät zu öffnen, und woran er zwei unterscheidet; an jeder, die etwas liefert, dazu `:timeout`:

| Art | Angaben | ohne sie nicht eingerichtet | daran erkennt der Host es |
| --- | --- | --- | --- |
| `OscIn` | `:port`, `:out` | `:port` | `:port` |
| `Serial` | `:device`, `:baud` (sonst 9600), `:out` | `:device` | `:device` |
| `AudioIn` | `:device`, `:channels` (sonst 1), `:rate` (sonst 48000) | keine; ohne `:device` das Standardgerät | `:device` |
| `MidiIn` | `:device`, `:channel` | keine; ohne `:device` alle | `:device`, `:channel` |
| `Gpio` | `:pin`, `:invert` | `:pin` | `:pin` |
| `Keyboard` | `:device` | keine | `:device` |
| `Touch` | `:device`, `:output` | keine; ohne `:output` jedes Bild ([[PLUG-07]]) | `:device` |
| `Camera` | `:device`, `:size` (sonst `[1920 1080]`, [[DEVICE-35]]), `:fps` | keine; ohne `:device` das Standardgerät | `:device` |
| `Tracker` | `:api`, `:device`, `:filter` | keine; ohne `:api` der erste Sensor, den der Host findet | `:api`, `:device` |
| `NdiIn` | `:device`, `:size` | keine; ohne `:device` die erste Quelle ([[NDI-04]]) | `:device` |
| `Pen` | `:device`, `:api`, `:filter`, `:fit` ([[SRC-03]]) | keine | `:device` |
| `Timecode` | `:source`, `:device`, `:channel` (sonst 1), `:freewheel` (sonst 2 Sekunden) | `:source` | `:source`, `:device`, `:channel` |
| `AudioOut` | `:device`, `:channels` (sonst 2), `:rate` (sonst 48000) | keine | `:device` |
| `DmxOut` | `:universe`, `:protocol` (sonst sACN, [[LIGHT-01]]), `:address`, `:in` | `:universe` | `:universe`, `:address` |
| `OscOut` | `:address`, `:port` | beide | beide |
| `MidiOut` | `:device`, `:channel` (sonst 1) | `:device` | `:device`, `:channel` |
| `NdiOut` | `:name` (sonst der Name der Deklaration), `:size`, `:fps` (sonst 60) | keine | `:name` |

Kein `:device` und `:device :default` sind dasselbe. Ein Text dahinter ist der Name eines Geräts oder ein Teil davon ([[PLUG-01]], [[PLUG-02]]), eine Zahl zählt die Geräte der Art ([[PLUG-04]]). Ein DMX-Kanal hält seinen letzten Wert ([[DEVICE-63]]). Hängt daran etwas, was gefährlich ist, wenn es stehen bleibt, etwa Nebel, gehört ein `:fallback` an den Eintrag ([[FALLBACK-01]]).

Was eine Angabe wie `:baud` tut, tut der Host; das Modell liest ihren Wert nicht. Drei Typen, die ein Gerät liefert, schreibt das Modell mit Namen, die kein Programm schreiben kann: das Bild einer Kamera, denn einen Rastertyp an einem Port kennt es noch nicht (Kasten `island-rasters` in [[67-rasters]]), und den Ton an `audio`, weil sein Typ vom Takt des Lesers abhängt ([[DEVICE-20]]).

```python
def hidden(text):
    """A name that no program can write, for a type or a start value the model gives a device; it has no line."""
    return Atom(text, None)


IMAGE, SOUND, STEREO, EITHER = 'Bild{Farbe}', 'Ton{1}', 'Ton{2}', 'Ton{_}'
SAMPLE = Con('Stereo')    # a sample for two loudspeakers (STEREO-56)
LIBRARY_TYPES.update({IMAGE: Con('Texture', (COLOR,)), SOUND: FLOAT, STEREO: SAMPLE, EITHER: ANY})
LEFT_OPEN[EITHER] = [FLOAT, SAMPLE]


def number_option(tree, word):
    """The number after an option of a declaration; None where none stands there."""
    written = option(read_parts(tree, 1)[1], word)
    return number_of(written) if written is not None and is_number(written) else None


def is_whole(node):
    return is_number(node) and '.' not in node.text


def image_size(tree):
    """The size of the image of a Camera (DEVICE-35) or an NdiIn and of an NdiOut; None where :size is not [w h]."""
    size = option(read_parts(tree, 1)[1], ':size')
    if size is None:
        return 1920, 1080
    numbers = [text_of(n) for n in size.items] if isinstance(size, Seq) and size.open == '[' and len(size.items) == 2 else ['']
    return tuple(int(n) for n in numbers) if all(of_digits(n) and int(n) > 0 for n in numbers) else None


def audio_type(tree):
    return hidden(EITHER if is_blank(option(read_parts(tree, 1)[1], ':channels')) else STEREO if number_option(tree, ':channels') == 2 else SOUND)


def no_audio(tree):
    """The start value of the audio of an AudioIn: silence, with two channels a form no program can write."""
    return Seq('(', (hidden(STEREO),), None) if number_option(tree, ':channels') == 2 else '0.0'


@form(STEREO)
def eval_no_audio(node, env, run):
    return SILENT


def delivered_by(**outputs):
    """As outputs_named (72-sources), where a type or a start value may be a function of the declaration."""
    def delivers(tree):
        return outputs_named(**{port: [said(tree) if callable(said) else said for said in both] for port, both in outputs.items()})(tree)
    return delivers


def written_out(tree):
    """The outputs a declaration names itself (DEVICE-01), each once: of two of one name the first (DEVICE-95)."""
    return {e.name.text: e for e in reversed(own_entries(tree) or ())}


def lamps(tree):
    """The outputs for light of a DmxOut: one for each entry under :in, by device and name (PORT-47)."""
    return {f'{given_name(tree)}.{name}': Sink(tree, 'light', e) for name, e in written_out(tree).items()}


def takes(what):
    return lambda tree: {given_name(tree): Sink(tree, what)}


EVENTS_UNIT, EVENTS_STRING = ('(Events Unit)',), ('(Events String)',)
MORE_DEVICES = {
    'OscIn': Kind((':port', ':out', ':timeout'), (':port',), (':port',), {}, ':out', (':at', ':init'), written_out),
    'Serial': Kind((':device', ':baud', ':out', ':timeout'), (':device',), (':device',), {':baud': '9600'}, ':out', (':init',), written_out, takes('messages')),
    'AudioIn': Kind((':device', ':channels', ':rate', ':timeout'), left_out={':channels': '1', ':rate': '48000'}, delivers=delivered_by(level=('Float', '0.0'), audio=(audio_type, no_audio))),
    'MidiIn': Kind((':device', ':channel', ':timeout'), known_by=(':device', ':channel'),
                   delivers=outputs_named(notes=('(Events NoteEvent)',), controls=('(Events ControlChange)',))),
    'Gpio': Kind((':pin', ':invert', ':timeout'), (':pin',), (':pin',),
                 delivers=outputs_named(pressed=EVENTS_UNIT, released=EVENTS_UNIT, held=('Bool', 'false'))),
    'Keyboard': Kind((':device', ':timeout'), delivers=outputs_named(
        pressed=EVENTS_STRING, released=EVENTS_STRING, text=EVENTS_STRING, held=('(List String)', '(list String)'))),
    'Touch': Kind((':device', ':output', ':timeout'), delivers=outputs_named(
        pressed=('(Events TouchPoint)',), released=('(Events TouchPoint)',), held=('(List TouchPoint)', '(list TouchPoint)'))),
    'Camera': Kind((':device', ':size', ':fps', ':timeout'), left_out={':size': '[1920 1080]'}, delivers=lambda tree: outputs_named(image=(hidden(IMAGE), no_image(tree)))(tree)),
    'Tracker': Kind((':api', ':device', ':filter', ':timeout'), known_by=(':api', ':device'), delivers=outputs_named(bodies=('(List Body)', '(list Body)'))),
    'Timecode': Kind((':source', ':device', ':channel', ':freewheel', ':timeout'), (':source',), (':source', ':device', ':channel'), {':channel': '1', ':freewheel': '2'},
                     delivers=delivered_by(clock=('ClockReading', lambda tree: f'(ClockReading :at (seconds {BEFORE_SHOW}) :speed 0.0)'))),
    'NdiIn': Kind((':device', ':size', ':timeout'), left_out={':size': '[1920 1080]'}, delivers=lambda tree: outputs_named(image=(hidden(IMAGE), no_image(tree)))(tree)),
    'NdiOut': Kind((':name', ':size', ':fps'), known_by=(':name',), left_out={':size': '[1920 1080]', ':fps': '60'}, takes=takes('image')),
    'AudioOut': Kind((':device', ':channels', ':rate'), left_out={':channels': '2', ':rate': '48000'}, takes=takes('sound')),
    'DmxOut': Kind((':universe', ':protocol', ':address', ':in'), (':universe',), (':universe', ':address'), {}, ':in', (':at', ':count', ':fallback'), takes=lamps),
    'OscOut': Kind((':address', ':port'), (':address', ':port'), (':address', ':port'), takes=takes('messages')),
    'MidiOut': Kind((':device', ':channel'), (':device',), (':device', ':channel'), {':channel': '1'}, takes=takes('messages')),
}
DEVICES.update(MORE_DEVICES)
for name in MORE_DEVICES:
    SCANNERS[name] = scan_device
```

Wo eine Angabe nicht so dasteht, wie das Kapitel sie liest, hält das Modell an: eine Zahl von Kanälen, die keine ist, ein `:size`, das nicht `[breite höhe]` mit zwei positiven Zahlen ist, ein `:timeout`, das keine Zahl ist, an einem `NdiOut` ein `:fps`, das keine Zahl, und ein `:name`, der kein Text ist, und an einem Eintrag ein `:at`, das weder Text noch ganze Zahl ist, ein `:count`, das keine positive ganze Zahl ist, und eine Angabe, die zweimal dasteht, auch an einem `Output`. Ein Eintrag, der nicht als `(name Typ angaben…)` dasteht, ist `E-FORM-03` ([[FORM-01]]) wie unter `:out` einer Island.

```python
OF_ONE_SIZE = ('Camera', 'NdiIn', 'NdiOut')        # the kinds whose picture is as large as :size says
ELSEWHERE = (':fallback', ':guard', ':arm')     # at a device or in one of its entries, what another package brings


def option_faults(tree):
    """What stands after an option of a device otherwise than this chapter reads it."""
    kind, pairs = tree.items[0].text, read_parts(tree, 1)[1]
    for word in (':channels', ':timeout', ':freewheel') + ((':fps',) if kind == 'NdiOut' else ()):
        if option(pairs, word) is not None and not is_number(option(pairs, word)):
            yield word
    if kind in OF_ONE_SIZE and image_size(tree) is None:
        yield ':size'
    if kind == 'NdiOut' and option(pairs, ':name') is not None and not is_string(option(pairs, ':name')):
        yield ':name'
    for e in own_entries(tree) or ():
        words = [key.text for key, value in e.options]
        at = e.get(':at')
        if at is not None and not (is_whole(at) if kind == 'DmxOut' else is_string(at)):
            yield ':at'
        if e.get(':count') is not None and not (is_whole(e.get(':count')) and integer(e.get(':count').text) > 0):
            yield ':count'
        if len(set(words)) < len(words):
            yield 'eine Angabe zweimal'


def device_stops(facts):
    for tree in facts.notes.get('devices', []):
        kind, pairs = DEVICES[tree.items[0].text], read_parts(tree, 1)[1]
        what = f'{given_name(tree)} in Zeile {tree.line}'
        vector = option(pairs, kind.entries)
        inside_ = [item for item in getattr(vector, 'items', ()) if is_call(item)]
        if any(key.text in ELSEWHERE for key, value in pairs) or any(
                is_keyword(i) and i.text in ELSEWHERE and i.text not in kind.words for item in inside_ for i in item.items):
            leave_open(facts, 'fallback', what)
        elif kind.entries and vector is None:
            leave_open(facts, 'device-entries', what)
        elif kind.entries and own_entries(tree) is None and not with_hole(vector):
            facts.malformed.append((vector.line, f'ein Eintrag unter {kind.entries} von {what} ist nicht als (name Typ angaben…) geschrieben'))
        for word in option_faults(tree):
            leave_open(facts, 'signatures', f'{word} an {what}')


AFTER.append(device_stops)
```

Ein Eintrag ist kein Ausdruck, auch wenn er heißt wie eine Form; ein Loch in ihm ist eines ([[HOLE-02]]):

```fuga clean open=holes unfinished=1
(OscIn s :port 9000 :out [(prev _ :init 1.0)])
(port s prev)
```

```fuga clean open=holes unfinished=1
(DmxOut b :universe 1 :in [(if Float :at _)])
1
```

Wird er mit keinem Ausdruck im Loch zu einem Eintrag, steht der Fehler da ([[FIND-18]]), auch wenn das Loch tiefer liegt:

```fuga finding=E-FORM-03@1
(OscIn s :port 9000 :out [(prev _ 1.0)])
(port s prev :init 1.0)
```

```fuga finding=E-FORM-03@1
(OscIn s :port 9000 :out [(let [a _] 1.0)])
(port s let :init 1.0)
```

```fuga finding=E-FORM-03@1
(OscIn s :port 9000 :out [(x (if _ 1 2) 1.0)])
(port s x :init 1.0)
```

```fuga clean open=signatures
(AudioIn mic :channels zwei)
(port mic level)
```

```fuga clean open=signatures
(Camera kamera :size 1080)
(ok? kamera)
```

```fuga clean open=signatures
(Camera kamera :size [1920 hoch])
(ok? kamera)
```

```fuga clean open=signatures
(Camera kamera :size [1920 0])
(ok? kamera)
```

```fuga clean open=signatures
(OscIn sensor :port 9000 :timeout "bald" :out [(abstand Float :init 3.0)])
(ok? sensor)
```

```fuga clean open=signatures
(OscIn sensor :port 9000 :out [(abstand Float :at abstand :init 3.0)])
(port sensor abstand)
```

```fuga clean open=signatures
(OscIn sensor :port 9000 :out [(abstand Float :init 3.0 :init 4.0)])
(port sensor abstand)
```

```fuga clean open=signatures
(Venue Foyer (Output wand :display 1 :fallback [:last-frame 2.0 :black] :fallback [:black]))
1
```

```fuga clean open=signatures
(DmxOut licht :universe 1 :in [(front Float :at "eins")])
(ok? licht)
```

```fuga clean open=signatures
(DmxOut licht :universe 1 :in [(front Float :at 1 :count viele)])
(ok? licht)
```

```fuga clean open=signatures
(DmxOut licht :universe 1 :in [(front Float :at 1.5)])
(ok? licht)
```

```fuga clean open=signatures
(DmxOut licht :universe 1 :in [(front Float :at 1 :count 0)])
(ok? licht)
```

> [!missing] fallback
> `:guard` und `:arm` an einem Gerät oder an einem Eintrag (`ne-abschluss.md` 6.3, G7), was ein Gerät sichert, das gefährlich werden kann, und `:fallback` an einem Gerät, das keine Lampe und kein Bild ist, oder am `DmxOut` selbst statt an einem Eintrag. Wo `:fallback` steht und was es tut, sagen [[FALLBACK-01]] und die Regeln danach; an anderen Geräten sagt es noch kein Satz, und das Modell hält dort an.

```fuga clean open=fallback
(DmxOut nebel :universe 1 :in [(stoss Float :at 1 :guard 2.0)])
(output nebel.stoss 0.5)
```

```fuga clean open=fallback
(DmxOut nebel :universe 1 :fallback [:hold 2.0 (value 0.0)] :in [(stoss Float :at 1)])
(output nebel.stoss 0.5)
```

```fuga clean open=fallback
(AudioOut boxen :guard 2.0)
(ok? boxen)
```

> [!missing] device-entries
> Ein `OscIn` und ein `Serial` ohne `:out` und ein `DmxOut` ohne `:in`. `kern.md` 1.4 nennt das eine Baustelle, keinen Fehler: Was sie liest, wartet ([[ADR-0124]], W5). [[ADR-0125]] sagt nur, was ein Loch in einem Ausdruck tut ([[88-failure]]); welchen Typ ein Eintrag hat, den die Deklaration noch nicht nennt, sagt kein Satz, und das Modell hält an.

```fuga clean open=device-entries
(OscIn sensor :port 9000)
(port sensor abstand)
```

```fuga clean open=device-entries
(DmxOut licht :universe 1)
(output licht.front 0.5)
```

## Was ein Gerät liefert

### Einträge unter `:out`

![[DEVICE-01]]

![[DEVICE-95]]

![[DEVICE-17]]

![[DEVICE-08]]

![[DEVICE-09]]

![[DEVICE-10]]

### Von der Nachricht zum Wert

Was der Host aus einer Nachricht macht, zeigt `delivered`: Aus der Adresse und den Argumenten einer Nachricht macht es, was die Einträge eines `OscIn` liefern, je Eintrag den Namen und den Wert. Argumente schreibt eine Sitzung als Zahlen, Texte und `True` oder `False` in Python. `line_delivered` tut dasselbe mit einer Zeile an `Serial`.

![[DEVICE-02]]

![[DEVICE-11]]

![[DEVICE-13]]

![[DEVICE-96]]

![[DEVICE-41]]

![[DEVICE-04]]

![[DEVICE-14]]

![[DEVICE-15]]

![[DEVICE-03]]

![[DEVICE-12]]

![[DEVICE-05]]

![[DEVICE-06]]

![[DEVICE-07]]

![[PLUG-09]]

![[PLUG-10]]

![[DEVICE-16]]

### Mikrofon

![[DEVICE-18]]

![[DEVICE-19]]

![[DEVICE-20]]

![[DEVICE-21]]

![[DEVICE-22]]

![[PLUG-14]]

![[PLUG-15]]

> [!missing] sound-types
> `Block`: der Typ, in dem eine Island einen ganzen Block Samples auf einmal liest und ausgibt ([[DEVICE-20]], [[DEVICE-76]]). Das Modell kennt ihn nicht; es rechnet Ton Sample für Sample und hält an einer Island mit `:tick (block n :of f)` an. Er kommt mit dem Paket zum Ton. Es hält auch an einem `audio` oder `silence` in einem Operator an, den eine Island im Sample-Takt und eine andere erreichen: Dort hat es zwei Typen ([[FILE-19]]), und der Prüfer der Typen liest einen Körper nur einmal.

### MIDI, Taster, Tasten und Finger

Zwei Records und ein Enum gibt die Bibliothek; das Modell liest sie wie Definitionen eines Programms (`of_the_library` in [[73-library]]). Definiert ein Programm einen Typ oder einen Fall gleichen Namens, meint der Name den eigenen ([[MOD-05]]), und an einem Gerät zählt der aus der Bibliothek.

![[DEVICE-38]]

![[DEVICE-39]]

![[DEVICE-23]]

![[DEVICE-24]]

![[DEVICE-25]]

![[DEVICE-26]]

![[PLUG-06]]

![[DEVICE-27]]

![[DEVICE-28]]

![[DEVICE-29]]

![[DEVICE-31]]

![[DEVICE-30]]

![[PLUG-11]]

![[PLUG-12]]

![[PLUG-13]]

![[DEVICE-32]]

![[DEVICE-33]]

![[PLUG-07]]

![[PLUG-08]]

![[DEVICE-61]]

### Der Stift

Was ein `Pen` liefert, sagen die Regeln in [[72-sources]], von [[SRC-03]] an. Hier stehen seine Typen im Modell, denn erst nach [[77-draw]] gibt es die Kurve.

Die Werte einer `StrokeId` kommen vom Stift; im Modell schreibt sie nur eine Zeile des Drehbuchs, `(StrokeId 1)` ([[SRC-05]]). In einem Programm gibt es ein solches Literal nicht, und das Modell hält daran an wie an jedem Operator, den es nicht kennt:

```fuga clean open=library
(let [a (StrokeId 1)] (= a a))
```

Was in einem solchen Literal steht und was mit ihm geschieht, prüft es trotzdem:

```fuga finding=E-FORM-02@1 open=library
(let [a (StrokeId (if 1 2))] (= a a))
```

```fuga finding=E-TYP-09@1 open=library
(let [a (StrokeId 1)] (+ a 1))
```

Auch in einer Zeile des Drehbuchs steht darin genau eine Zahl:

```pycon
>>> island_values('(Pen stift)\n(count (port stift pen))\n;; @ 1 stift pen (Committed (PenStroke :id (StrokeId 1 2) :curve (curve (list PenSample)) :width 0.008))', 'main', 2)
Traceback (most recent call last):
    ...
ValueError: Zeile 3: (Committed (PenStroke :id (StrokeId 1 2) :curve (curve (list PenSample)) :width 0.008)) hat den Befund E-AUFRUF-01 und ist kein Wert des Drehbuchs
```

Wie eine `Id` zeigt sie nicht, woher sie kommt ([[LIB-58]]):

```fuga clean value=[],[Id],[]
(Pen stift)
(for-each [e (port stift pen)] (match e ((Committed s) s.id)))
;; @ 1 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))
```

```python
@dataclass(frozen=True)
class StrokeId:
    """The id a stroke of a pen has in all its pieces (SRC-05): only a line of the script writes one (72-sources), and like
    an Id it shows nothing of it."""
    number: int

    def __str__(self):
        return 'Id'


@scanner('StrokeId')
def scan_stroke_id(node, scope, owner, facts):
    scan_arguments(node, scope, owner, facts)
    leave_open(facts, LIBRARY, f'Operator StrokeId in Zeile {node.line}')


@typer('StrokeId')
def type_stroke_id(node, t):
    return library_placed('StrokeId', node, t, 1, 1, [Con('Int')])


@form('StrokeId')
def eval_stroke_id(node, env, run):
    return StrokeId(evaluate(node.items[1], env, run))


ALWAYS['StrokeId'] = Con('StrokeId')
HOLDS[CURVE] = lambda value, args, holds: isinstance(value, Curve) and every_of(holds(v, args[0]) for v in value.vertices)
HOLDS['StrokeId'] = lambda value, args, holds: isinstance(value, StrokeId)
ONLY_IN_SCRIPT.append('StrokeId')
```

Was der Stift liefert, schreibt [[SRC-04]] als zwei Records und ein Enum:

```python
of_the_library('input', '''
(defrecord PenSample (pos Vec2) (pressure Float) (tilt Vec2))
(defrecord PenStroke (id StrokeId) (curve (Curve PenSample)) (width Float))
(defenum PenEvent (Committed (stroke PenStroke)))
''')
```

### Kamera

![[DEVICE-34]]

![[DEVICE-35]]

![[DEVICE-36]]

> [!missing] camera-fill
> Aus welchen Texeln der Host einen Texel von `image` mischt, wenn eine Kamera oder die Quelle eines `NdiIn` ein Bild anderer Größe liefert ([[DEVICE-36]], [[NDI-03]]), und was `image` nach einem Swap zeigt, der `:size` ändert, bis das nächste Bild kommt. Das Modell hält an, wo jemand ein solches Bild liest, auch wo er nur nach seiner Größe fragt, die [[DEVICE-35]] nennt: Ein Raster, von dem es nur die Größe weiß, hat es nicht.

```fuga clean open=camera-fill ticks=2
(Camera k :size [2 2])
(port k image)
;; @ 1 k image (generate (pixels 1 1) (fn [p] (rgb 1.0 0.0 0.0)))
```

Liefert sie die Größe, die `:size` sagt, ist es ihr Bild:

```fuga clean value=1x1,1x1
(Camera k :size [1 1])
(size-of (port k image))
;; @ 1 k image (generate (pixels 1 1) (fn [p] (rgb 1.0 0.0 0.0)))
```

```python
def fills(islands, device, port, value):
    tree = islands.heads.devices.get(device)
    if tree is not None and tree.items[0].text in OF_ONE_SIZE and value.size != image_size(tree):
        not_modelled('camera-fill', f'das Bild von {device} in einer anderen Größe als sein :size')


UNFIT.append(fills)
```

![[PLUG-05]]

![[PLUG-17]]

### Leute vor einem Sensor

Ein `Tracker` verfolgt Menschen und liefert von jedem ein paar Punkte im Raum. `:api` nennt die Art des Sensors, etwa `:azure-kinect`, und `:filter (OneEuro :cutoff 2.0)` glättet jeden Punkt, bevor das Gerät liefert, wie am Stift ([[SRC-03]]); das Modell liest beide Werte nicht. Zwei Deklarationen mit derselben `:api` und demselben `:device` sind ein Gerät ([[DEVICE-59]]); nennt nur eine von beiden den Sensor, merkt es erst der Host. Was der Host aus einer Messung macht, zeigt `tracked` ([[TRACK-08]]).

![[TRACK-01]]

![[TRACK-02]]

![[TRACK-03]]

![[NR-239]]

![[TRACK-12]]

![[TRACK-13]]

![[TRACK-04]]

![[TRACK-05]]

![[TRACK-06]]

![[TRACK-07]]

![[TRACK-08]]

![[TRACK-09]]

![[TRACK-10]]

![[TRACK-11]]

### Timecode

Ein Tonpult oder ein Rechner sendet, an welcher Stelle das Stück ist, und die Show folgt: `(position tc)` ist die Stelle, an der man eine `Timeline` ([[LINE-09]]), einen Film oder einen Ton liest. Die Zeit kommt als Ton (LTC) oder über MIDI. Die Regeln `TC-n` stehen in [[ADR-0202]]. Was der Host aus dem macht, was er liest, zeigen Sitzungen: `read_timecode` aus den Bildern des Timecodes ([[TC-02]]). Wie er ein Bild aus dem Ton oder aus acht Nachrichten von MIDI liest, sagen die Normen der beiden (SMPTE 12M, MIDI Time Code), und das Modell rechnet es nicht.

![[TC-01]]

![[TC-03]]

![[TC-04]]

![[TC-11]]

![[TC-12]]

![[TC-13]]

![[TC-05]]

![[TC-06]]

![[TC-07]]

![[TC-14]]

![[TC-08]]

![[TC-09]]

![[TC-10]]

#### Vom Bild zum Stand

![[TC-15]]

![[TC-16]]

![[TC-02]]

![[TC-21]]

![[TC-20]]

![[TC-18]]

![[TC-19]]

![[TC-17]]

![[TC-22]]

![[TC-23]]

![[TC-24]]

![[TC-25]]

### Vorher und danach

![[DEVICE-37]]

![[DEVICE-40]]

## Ob ein Gerät da ist

`(ok? g)`, `(ready? g)` und `(age g)` fragen nach dem Gerät mit dem Namen `g`. `g` ist kein Name, den ein `let` bindet, wie das Ziel eines `send`. Anders geschrieben kennt das Modell sie nicht (Kasten `signatures` in [[20-expressions]]). Das Modell führt je Gerät zwei Ausgänge mit, die kein Programm nennt ([[72-sources]]): ob es da ist und dass es etwas geliefert hat; was dort steht, kommt an wie eine Nachricht.

```python
STATUS = ('ok?', 'ready?', 'age')


def scan_status(node, scope, owner, facts):
    if len(node.items) != 2 or not (is_name(node.items[1]) or begins_with_name(node.items[1])):
        leave_open(facts, 'signatures', f'{text_of(node)} in Zeile {node.line}')
        return
    facts.note('status-reads', node)


for word in (*STATUS, 'position'):
    SCANNERS[word] = scan_status


def is_shown_on(name, facts):
    """Is this an output for a picture that a screen shows? A device that sends one is there or not (NDI-09)."""
    sink = heads_in(facts).sinks.get(name)
    return sink is not None and sink.what == 'image' and not is_device(sink.node)


def output_status(facts):
    for node in facts.notes.get('status-reads', []):
        if node.items[0].text == 'ok?' and is_shown_on(node.items[1].text, facts):
            leave_open(facts, 'output-status', f'{text_of(node)} in Zeile {node.line}')


AFTER.append(output_status)
TYPERS['ok?'] = TYPERS['ready?'] = lambda node, t: BOOL
TYPERS['age'] = TYPERS['position'] = lambda node, t: DURATION


def last_arrived(turn, device, port):
    """The last letter of an output of a device that a tick of this island has read or reads now; None before the first.
    That a device delivered an event arrives with the event, on the sample clock a block later (ISLAND-33)."""
    letters = turn.islands.letters.get((device, port), [])
    late = '' if port == HEARD else None
    return next((l for l in reversed(letters) if turn.islands.arrival(l, turn, late if l.value else None) <= turn.k), None)


def since_heard(turn, device):
    """How long ago the device sent its last message, at the time of the tick; None before the first. A source from a
    file that was loaded when it came into the program has sent it then (FILE-70, FILE-71, MEDIA-02)."""
    last = last_arrived(turn, device, HEARD)
    if last is None:
        return turn.clock.time(turn.k) - turn.islands.since[device] if device in turn.islands.loaded else None
    return turn.clock.time(turn.k) - last.message.sent
```

```fuga clean open=signatures
(Gpio knopf :pin 17)
(ok? knopf 1)
```

> [!missing] output-status
> Was `ok?` an einem Bild-Ausgang sagt, etwa wenn der Beamer aus ist. Das gehört zu den Fenstern („Grenze“ im Dokument zu [[ADR-0124]]); bis dahin hält das Modell an.

```fuga clean open=output-status
(Venue Foyer (Output wand :display 1))
(ok? wand)
```

![[DEVICE-49]]

![[DEVICE-50]]

![[DEVICE-44]]

![[DEVICE-51]]

![[DEVICE-52]]

![[DEVICE-45]]

![[DEVICE-46]]

![[DEVICE-47]]

![[DEVICE-48]]

![[DEVICE-42]]

![[DEVICE-43]]

![[GONE-01]]

![[NR-218]]

![[DEVICE-81]]

### Nach einem Swap oder Neustart

![[DEVICE-53]]

![[DEVICE-54]]

![[PLUG-20]]

![[DEVICE-55]]

![[NR-242]]

![[PLUG-16]]

![[DEVICE-56]]

## Die Deklaration

![[DEVICE-57]]

![[DEVICE-58]]

![[DEVICE-59]]

![[PLUG-01]]

![[PLUG-02]]

![[PLUG-04]]

![[PLUG-03]]

![[PLUG-18]]

### In mehreren Modulen

Ein Gerät, eine `Venue` und ihre `Output` heißen im ganzen Programm, wie sie im Text heißen ([[MOD-15]]), auch wo eine Definition ihres Moduls denselben Namen trägt; ein Eintrag gehört zu seinem Gerät, und sein Typ kann aus dem Modul kommen:

```fuga clean value=[1.0|0.5|0.0]
(module haupt)
(use technik)
(AudioIn mic)
(defop mic [] -> Float 0.5)
[(if (ok? mic) 1.0 0.0) (mic) (port mic level)]
;; ---
(module technik)
```

```fuga clean value=[7|1]
(module haupt)
(use technik)
(defrecord Person (id Int))
(OscIn boden :port 9000 :out [(wer Person :init (Person :id 7)) (abstand Float :init 3.0)])
(defop abstand [] -> Float 0.5)
(let [p (port boden wer)] [p.id (if (< (abstand) (port boden abstand)) 1 0)])
;; ---
(module technik)
```

```fuga clean value=() effects=1x1[0.75]->wand size=1x1
(module haupt)
(use technik)
(Venue saal (Output wand :display 1))
(defop saal [] -> Float 0.5)
(defop wand [] -> Float 0.25)
(let [h (+ (saal) (wand))]
  (output wand (generate (rel 1.0) (fn [p] h))))
;; ---
(module technik)
```

Ein Gerät eines Moduls, das `use` nicht bringt, ist `E-NAME-07` ([[MOD-14]]), auch hinter `ok?` und als Ziel; der eigene Ausgang einer Island darf heißen wie es:

```fuga finding=E-NAME-07@3
(module haupt)
(use technik :only [an])
(ok? knopf)
;; ---
(module technik)
(defop an [] -> Int 1)
(Gpio knopf :pin 17)
```

```fuga finding=E-NAME-07@3
(module haupt)
(use technik :only [an])
(defisland a :tick 60 (output licht.front 0.5))
1
;; ---
(module technik)
(defop an [] -> Int 1)
(DmxOut licht :universe 1 :in [(front Float :at 1)])
```

```fuga finding=E-NAME-07@4
(module haupt)
(use technik :only [an])
(defisland a :tick 60 :out [(knopf Bool :init false)]
  (send (port knopf held) -> knopf))
(port a knopf)
;; ---
(module technik)
(defop an [] -> Int 1)
(Gpio knopf :pin 17)
```
```fuga finding=E-NAME-07@3 size=1x1
(module haupt)
(use technik :only [an])
(output wand (generate (rel 1.0) (fn [p] 1.0)))
;; ---
(module technik)
(defop an [] -> Int 1)
(Venue saal (Output wand :display 1))
```

```fuga clean value=0.0,0.5,0.5
(module haupt)
(use technik :only [an])
(defisland a :tick 60 :out [(knopf Float :init 0.0)]
  (send 0.5 -> knopf))
(port a knopf)
;; ---
(module technik)
(defop an [] -> Int 1)
(Gpio knopf :pin 17)
```
## Was hinausgeht

Welche Ausgänge und Geräte ein Programm hat, steht bei den Köpfen (`Sink` in [[61-ports]]); dass ein Ziel zu `output` oder `send` passt, sagen [[PORT-48]] und [[PORT-49]]. Was die Ticks an ein Ziel geben, legt `gave` mit der Zeit des Ticks ab, auch was eine Island an einen Ausgang mit `:to` sendet ([[PORT-45]]). Aus dieser Folge rechnen die Funktionen unten, was man sieht, hört und am Kabel misst.

```python
AT_BEGIN = []             # the kinds of device to which a message goes with the time at which its tick began (87-files)


def gave(islands, name, k, effects):
    """What a tick gave to outputs for a picture, sound and light and to devices that take messages."""
    head = islands.heads.get(name)
    own = {e.name.text: e.get(':to') for e in entries(head, ':out')} if head is not None else {}
    for port, value, line in effects:
        target = str(port) if isinstance(port, Shown) or port not in own else text_of(own[port]) if own[port] is not None else None
        if target in islands.heads.sinks:
            sink, clock = islands.heads.sinks[target], islands.clock(name)
            begins = sink.node is not None and sink.node.items[0].text in AT_BEGIN
            islands.given.setdefault(target, []).append((clock.begins(k) if begins else max(clock.leaves(k)[0], clock.time(k)), value))


TOLD.append(gave)


def run_until(text, ticks, size=None):
    """The islands of a program after the first ticks of main: what they gave stands there."""
    s = begin(read(text), {}, text=text)
    while s.done['main'] < ticks:
        next_instant(s.islands, s.cells, s.done, size)
    return s.islands


def type_of_given(target, value, got, node, t):
    """What a program gives an output or a device has a type it takes (DEVICE-67, DEVICE-76, DEVICE-82, DEVICE-90 and further)."""
    sink, how = heads_in(t.facts).sinks.get(target), node.items[0].text
    if sink is None or how == ('output' if sink.what == 'messages' else 'send'):         # PORT-48 or PORT-49 reports it
        return
    TAKEN[sink.what](sink, node if value is None else value, got, t)


TAKEN = {}                # what a Sink is -> function(sink, what gives the value, its type, typing)
GIVEN_TYPES.append(type_of_given)


def types_through_to(t):
    """An output of an island with :to gives what the island sends to it: its type is one the target takes (PORT-45)."""
    for node in t.facts.notes.get('islands', []):
        for e in entries(island_head(node), ':out'):
            if e.get(':to') is not None:
                type_of_given(text_of(e.get(':to')), None, value_type(e, t), e.node, t)


DEFINE.append(types_through_to)
```

Hier gibt `a` über `:to` an die Lampe aus und `main` sendet eine Zeile; ein Ausgang ohne `:to` und einer, der wie ein Ziel heißt, geben nichts hinaus ([[PORT-36]]):

```pycon
>>> islands = run_until('''(DmxOut licht :universe 1 :in [(front Float :at 1)])
... (Serial arduino :device "COM3" :out [(wert Float :init 0.0)])
... (defisland a :tick 60 :out [(hell Float :to licht.front) (arduino Int)] (send 0.5 -> hell) (send 3 -> arduino))
... (send "an" -> arduino)''', 2)
>>> islands.given
{'licht.front': [(0, 0.5), (4233600000, 0.5)], 'arduino': [(0, 'an'), (4233600000, 'an')]}
```

Rechnet ein Tick eine Weile ([[LAG-34]]), ist an seinem Ende da, was er ausgibt ([[ISLAND-07]]). Tick 1 von `main` beginnt hier bei 17 Millisekunden und endet bei 37, also zwischen Tick 4 und 5 von `show`:

```pycon
>>> islands = run_until('''(DmxOut licht :universe 1 :in [(front Float :at 1)])
... (let [n (+ (prev n 0) 1)] (when (= n 2) (output licht.front 0.5)))
... ;; @ 2 main :takes 0.020''', 2)
>>> [stands(islands, 'licht.front', SHOW.time(k)) for k in (2, 4, 5)]
[None, None, 0.5]
```

![[DEVICE-62]]

![[DEVICE-63]]

![[DEVICE-65]]

![[DEVICE-66]]

![[DEVICE-60]]

![[DEVICE-74]]

### Bild

![[DEVICE-72]]

![[DEVICE-73]]

![[DEVICE-67]]

![[DEVICE-68]]

![[DEVICE-69]]

![[DEVICE-70]]

![[DEVICE-97]]

![[DEVICE-71]]

### Ton

Eine Island, die Samples rechnet, gibt sie selbst aus. In `main` und in jeder anderen Island gibt ein Programm den Ton eines Films oder einer Datei als Ganzes aus: `(audio q t)` ist dort ein Wert vom Typ `Audio` ([[FILE-19]]), eine Reihe von Stimmen. Jede sagt, welcher Ton ab welcher Stelle wie laut klingt; der Host spielt sie ([[87-files]]). In einem Beispiel steht ein solcher Wert als `Ton[0.5*film@1.0|gong@0.0]`: der Film ab 1 s halb so laut und der Gong von Anfang an; Stille ist `Ton[]`. Rechnen, Stille und Lautstärke sagen [[FILE-20]] bis [[FILE-23]]. Hinter der Stelle steht in Klammern, wohin `pan` die Stimme gelegt hat ([[97-stereo]]), bei zweien hintereinander beide, die innere zuerst: `Ton[gong@1.0(0.5)(0.0)]`.

```python
@dataclass(frozen=True)
class Voice:
    """One sound that the host plays: of which film or sound, from which time in it, how loud, and which audio of the text, in which call and for which element, gives it."""
    name: str
    t: int                # in units since its beginning
    factor: float
    call: object
    places: tuple = ()    # where each pan has put it, the inner first (97-stereo)

    def __str__(self):
        return (f'{show_value(self.factor)}*' if self.factor != 1.0 else '') + f'{self.name}@{show_value(in_seconds(Duration(self.t)))}' + ''.join(
            f'({show_value(p)})' for p in self.places)


@dataclass(frozen=True)
class Audio:
    """A value of the type Audio: the voices that sound together, none for silence."""
    voices: tuple = ()

    def __str__(self):
        return f"Ton[{'|'.join(str(v) for v in self.voices)}]"


AUDIO = Con('Audio')
LIBRARY_TYPES['Audio'] = AUDIO
HOLDS['Audio'] = lambda value, args, holds: isinstance(value, Audio)


def clocks_at(node, facts):
    """How each island ticks whose ticks reach this place (sample_clocked)."""
    return {sample_clocked(head) for head, places in islands_reaching(facts) if any(lies_in(node.path, p) for p in places)}


def sound_where(node, t):
    """The type of audio and silence where they stand (FILE-19): Audio, in an island on the sample clock Stereo; on the
    block clock, and where islands of two kinds reach them, the model stops; where none does, any type is right."""
    clocks = clocks_at(node, t.facts)
    if 'block' in clocks or len(clocks) > 1:
        leave_open(t.facts, 'sound-types', f'{text_of(node)} in Zeile {node.line}')
        return ANY
    return SAMPLE if 'sample' in clocks else AUDIO if clocks else ANY
```

Ein Sample für zwei Lautsprecher ist ein `Stereo` ([[STEREO-56]]). Im Modell ist jedes, das eine Island liest, still ([[ADR-0124]], T3; [[ADR-0161]], T4): Kein Beispiel sagt, was in einer Datei klingt.

```python
@dataclass(frozen=True)
class Stereo:
    """A sample for two loudspeakers: (left, right) (STEREO-56)."""
    components: tuple

    def __str__(self):
        return '(' + ' '.join(show_value(c) for c in self.components) + ')'


SILENT = Stereo((0.0, 0.0))


def reads_samples(turn):
    """Does this island compute on the sample clock (FILE-19)?"""
    return turn.head is not None and clock_kind(turn.head) == 'sample'
```

![[DEVICE-76]]

![[DEVICE-77]]

![[DEVICE-78]]

![[DEVICE-79]]

![[DEVICE-98]]

![[DEVICE-64]]

### Licht

![[DEVICE-80]]

![[DEVICE-82]]

![[DEVICE-83]]

![[DEVICE-89]]

![[DEVICE-85]]

![[DEVICE-86]]

![[DEVICE-87]]

![[DEVICE-84]]

![[DEVICE-88]]

![[DEVICE-99]]

Womit und wohin der Host die Kanäle sendet, sagen ihm `:protocol` und `:address` und, mit Art-Net, die Antworten der Geräte. `protocol_of` und `receivers` sagen es zu einer Deklaration; das Fragen und das Senden selbst rechnet das Modell nicht.

![[LIGHT-01]]

![[LIGHT-02]]

![[LIGHT-03]]

![[LIGHT-06]]

![[NR-219]]

![[LIGHT-04]]

![[LIGHT-07]]

![[NR-220]]

![[NR-243]]

![[LIGHT-08]]

![[LIGHT-05]]

### Nachrichten

![[DEVICE-90]]

![[DEVICE-91]]

![[DEVICE-92]]

![[DEVICE-93]]

![[MIDI-01]]

![[NR-155]]

![[DEVICE-94]]

![[DEVICE-75]]

![[PLUG-19]]

### Wenn nichts Neues mehr kommt

Was ein Ausgang zeigt, wenn nichts Neues mehr kommt, sagt `:fallback` mit einer Kette aus Schritten. Welcher Schritt gilt, rechnet das Modell aus der Kette, den Sekunden seit dem letzten Bild oder Wert und dem Modus; das Blenden ist Sache des Hosts.

```python
STEPS = {'Output': ((':last-frame', ':black'), 'still'), 'DmxOut': ((':hold',), 'value')}


def chain_of(written, kind):
    """The steps of a chain behind :fallback, each with its seconds, None for one without an end (FALLBACK-02,
    FALLBACK-03); None where it is not written so (FALLBACK-12)."""
    words, form = STEPS[kind]
    out = []
    for item in written.items if isinstance(written, Seq) and written.open == '[' else ():
        if is_number(item) and out and out[-1][1] is None and number_of(item) > 0:
            out[-1] = out[-1][0], number_of(item)
        elif item.text in words if is_keyword(item) else is_form(item, form) and len(item.items) == 2 and (form == 'value' or is_string(item.items[1])):
            out.append((item, None))
        else:
            return None
    return out or None


@scanner('DmxOut')
def scan_lamps(node, scope, owner, facts):
    """The declaration as any device; the values in the chains of its entries are expressions."""
    scan_device(node, scope, owner, facts)
    if node in facts.notes.get('devices', []):
        for e in own_entries(node) or ():
            for step, lasts in chain_of(e.get(':fallback'), 'DmxOut') or ():
                if is_form(step, 'value'):
                    scan(step.items[1], scope, owner, facts)
```

![[FALLBACK-01]]

![[FALLBACK-02]]

![[FALLBACK-12]]

![[FALLBACK-03]]

![[FALLBACK-04]]

![[FALLBACK-05]]

![[FALLBACK-14]]

![[FALLBACK-06]]

![[FALLBACK-09]]

![[FALLBACK-10]]

![[FALLBACK-11]]

![[NR-165]]

![[FALLBACK-15]]

![[FALLBACK-16]]

![[FALLBACK-07]]

![[FALLBACK-08]]

![[FALLBACK-17]]

![[FALLBACK-19]]

![[FALLBACK-20]]

![[FALLBACK-13]]

![[FALLBACK-18]]

![[FALLBACK-21]]
