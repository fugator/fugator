---
type: chapter
title: "Dateien, Filme und Töne"
status: draft
date: 2026-12-23
needs:
  - "[[82-text]]"
  - "[[85-data]]"
  - "[[86-devices]]"
---
# Dateien, Filme und Töne

Bilder, Filme, Töne und Tabellen, die in Dateien liegen, und was ein Programm in Dateien schreibt. Die Sätze stehen in [[ADR-0133]]; die Nummer einer Regel `FILE-n` ist die ihres Satzes Nn dort. Die Sätze über die Uhr stehen in [[74-time]], die über den Ton in `main` in [[86-devices]] ([[DEVICE-100]] bis [[DEVICE-103]]); darum fehlen in der Reihe Nummern.

Eine Quelle aus einer Datei steht als Deklaration auf oberster Ebene, wie ein Gerät: Name, Datei und Angaben. Gelesen wird sie dort, wo das Programm sie braucht, immer in einer Klammer, die es sagt: `(texture film t)` und `(texture bilder i)` geben ein Bild, `(audio film t)` einen Ton, `(file termine)` einen Wert. Wo ein Film steht, sagt das Programm, mit einer Zeit; der Host hält Dateien und Entpacker im Vorrat.

## Die Arten

| Art | Angaben | liefert |
| --- | --- | --- |
| `Image` | `:file`, `:size`, `:fit`, `:watch`, `:preload` | `(texture x)` |
| `Images` | `:folder`, `:size`, `:fit`, `:watch` | `(texture x i)`, `(texture x name)`, `(count x)` |
| `Video` | `:file`, `:loop` (sonst falsch), `:size`, `:fit`, `:watch`, `:preload` | `(texture x t)`, `(audio x t)`, `(ended? x t)`, `(duration x)` |
| `Sound` | `:file`, `:loop` (sonst falsch), `:watch`, `:preload` | `(audio x t)`, `(ended? x t)`, `(duration x)` |
| `File` | `:file`, `:type`, `:else`, `:watch` | `(file x)` |
| `CsvLog` | `:file`, `:type`, `:separator` (sonst `","`), `:time` (sonst wahr) | nimmt Records ihres Typs |
| `Folder` | `:folder` | nimmt `(WriteImage name bild)` und `(WriteText name text)`; `(port x results)` |

Eine Angabe, die eine Art nicht kennt, ist `E-GERAET-01` ([[DEVICE-57]]). Ohne `:file` oder `:folder` ist eine Deklaration nicht eingerichtet, und `check` gibt `W-HINWEIS-23` ([[DEVICE-58]]); ein Name, der zweimal deklariert ist, ist `E-NAME-02` ([[MOD-15]]).

```fuga finding=E-GERAET-01@1
(Sound gong :file "gong.wav" :size :original)
(ok? gong)
```

```fuga finding=W-HINWEIS-23@1 value=false,false
(Video film)
(ok? film)
```

```fuga finding=E-NAME-02@2
(Sound gong :file "gong.wav")
(Image gong :file "gong.png")
(ok? gong)
```

Das Modell öffnet keine Datei ([[ADR-0133]], T1). Was in einer steht, schreibt das Drehbuch eines Beispiels ([[72-sources]]): Die Zeile `;; @ 4 termine […]` sagt, dass ab Tick 4 von `show` dieser Wert in `termine` steht, `:gone`, dass die Datei weg ist, und `:unreadable`, dass sich ihr neuer Inhalt nicht lesen lässt. Mit `@ 0` steht der Inhalt beim Start darin, und der erste Tick liest ihn schon. Ohne Zeile fehlt die Datei. Den Inhalt eines `File` schreibt die Zeile als Ausdruck in Fuga. Von Bild, Film, Ton und Ordner nennt sie die Maße:

| Zeile | heißt |
| --- | --- |
| `;; @ 0 logo (Image :size 2 1)` | ein Bild mit 2 × 1 Pixeln; im Modell ist es ein Grau vom Wert 1 |
| `;; @ 0 film (Video :fps 25 :duration 4.0 :size 2 1)` | ein Film; sein Bild Nummer n ist ein Grau vom Wert n |
| `;; @ 0 gong (Sound :duration 1.5)` | ein Ton |
| `;; @ 0 bilder (Images :size 2 1 :names "b.jpg" "a.jpg")` | ein Ordner mit diesen Dateien; das Bild in der k-ten, von 0 an, ist ein Grau vom Wert k. Hinter `:unreadable` stehen die Namen derer, die der Host nicht lesen kann |

So sieht man am Ergebnis, welches Bild es ist. `pictures` rechnet ein Programm und gibt je Tick das Grau jedes Texels von `main`, `None` für einen durchsichtigen, und wo alle gleich sind, eines für alle.

```python
@dataclass(frozen=True)
class Medium:
    """What stands in a picture, a film, a sound or a folder of pictures, as far as the model knows it."""
    kind: str
    size: tuple = ()      # (width, height) in pixels
    fps: tuple = ()       # the pictures of a film in a second, as (numerator, denominator)
    duration: int = 0     # of a film or a sound, in units of show time
    names: tuple = ()     # the files of a folder, in the order the script writes them
    unreadable: tuple = ()    # those of them that the host cannot read


MEASURES = {'Image': {':size'}, 'Images': {':size', ':names'}, 'Video': {':fps', ':duration', ':size'}, 'Sound': {':duration'}}


def medium(kind):
    """What a line of the script says stands in a source of this kind: function(tree), ValueError where it is not written so."""
    def content(node):
        words = measures(node) if is_form(node, kind) else {}
        if {*words} - {':unreadable'} != MEASURES[kind] or None in words.values():
            raise ValueError(text_of(node))
        return Medium(kind, **{word[1:]: value for word, value in words.items()})
    return content


def measures(node):
    """What stands behind each keyword of such a line, as the model computes with it; None where that is written otherwise."""
    items = node.items[1:]
    places = [k for k, item in enumerate(items) if is_keyword(item)] + [len(items)]
    return {items[k].text: measured(items[k].text, items[k + 1:end]) for k, end in zip(places, places[1:])}


def measured(word, values):
    if word in (':names', ':unreadable'):
        return tuple(string_of(v.text) for v in values) if all(is_string(v) for v in values) else None
    if len(values) != (2 if word == ':size' else 1) or not all(is_number(v) and number_of(v) > 0 for v in values):
        return None
    if word == ':size':
        return tuple(number_of(v) for v in values) if all(is_whole(v) for v in values) else None
    number, parts, negative = exact(values[0].text)
    return (number, parts) if word == ':fps' else number * SECOND // parts


MEDIUM = 'Medium{}'       # the type of what stands in such a source; no program can write it
LIBRARY_TYPES[MEDIUM] = ANY
HOLDS[MEDIUM] = lambda value, args, holds: isinstance(value, Medium)


def medium_kind(kind, *options):
    """A kind of source whose content the model knows by its measures."""
    return Kind(options, options[:1], (), delivers=outputs_named(**{CONTENT: (hidden(MEDIUM),)}), content=medium(kind))


def content_of_a_file(tree):
    """The value of a File is an entry with its :type, and :else is what holds before the first content; none where one of them is missing (FILE-42)."""
    typ, start = [option(read_parts(tree, 1)[1], word) for word in (':type', ':else')]
    return {} if typ is None or start is None else {CONTENT: Entry(tree, Atom(CONTENT, tree.line), typ, ((Atom(':init', tree.line), start),))}


FILES = {
    'Image': medium_kind('Image', ':file', ':size', ':fit', ':watch', ':preload'),
    'Images': medium_kind('Images', ':folder', ':size', ':fit', ':watch'),
    'Video': medium_kind('Video', ':file', ':loop', ':size', ':fit', ':watch', ':preload'),
    'Sound': medium_kind('Sound', ':file', ':loop', ':watch', ':preload'),
    'File': Kind((':file', ':type', ':else', ':watch'), (':file',), (), delivers=content_of_a_file, content=lambda tree: None),
}
DEVICES.update(FILES)
for name in FILES:
    SCANNERS[name] = scan_device
```

Eine Zeile, die anders geschrieben ist, lehnt das Werkzeug ab, wie jede des Drehbuchs:

```pycon
>>> def said(kind, line):
...     try:
...         return medium(kind)(read(line)[0])
...     except ValueError as wrong:
...         return f'falsch: {wrong}'
>>> said('Video', '(Video :fps 25 :duration 4.0 :size 2 1)')
Medium(kind='Video', size=(2, 1), fps=(25, 1), duration=1016064000000, names=(), unreadable=())
>>> said('Images', '(Images :size 2 1 :names "b.jpg" "a.jpg" :unreadable "a.jpg")')
Medium(kind='Images', size=(2, 1), fps=(), duration=0, names=('b.jpg', 'a.jpg'), unreadable=('a.jpg',))
>>> for line in ('(Image :size 2 1)', '1.5', '(Sound)', '(Sound :duration 0.0)', '(Sound :duration 1.0 2.0)', '(Sound :duration "lang")', '(Sound :duration 1.0 :size 2 1)'):
...     print(said('Sound', line))
falsch: (Image :size 2 1)
falsch: 1.5
falsch: (Sound)
falsch: (Sound :duration 0.0)
falsch: (Sound :duration 1.0 2.0)
falsch: (Sound :duration "lang")
falsch: (Sound :duration 1.0 :size 2 1)
>>> said('Image', '(Image :size 2.5 1)'), said('Images', '(Images :size 2 1 :names a)')
('falsch: (Image :size 2.5 1)', 'falsch: (Images :size 2 1 :names a)')
>>> run_session('(Sound gong :file "gong.wav")\n(ok? gong)\n;; @ 0 gong 1.5', 1)
Traceback (most recent call last):
    ...
ValueError: Zeile 3: ;; @ 0 gong 1.5 ist keine Zeile ;; @ k des Drehbuchs
>>> run_session('(Sound gong)\n(ok? gong)\n;; @ 0 gong (Sound :duration 1.5)', 1)
Traceback (most recent call last):
    ...
ValueError: Zeile 3: gong nennt keine Datei
```

Was in der Datei steht, wenn ein Tick rechnet, gibt `content_of`; dass sie weg ist, kommt an wie ihr Inhalt ([[FILE-65]]).

```python
def content_of(turn, name):
    """What stands in the file of a source, for this tick; None where it is not there or was never read."""
    last = last_arrived(turn, name, CONTENT)
    return turn.islands.loaded.get(name) if last is None else last.value
```

## Lesen

Hinter `texture`, `audio`, `file`, `ended?`, `duration` und `count` steht der Name einer Quelle. Er ist kein Name, den ein `let` bindet, wie hinter `ok?`; nur an `texture` und `count` meint ein gebundener Name seinen Wert, denn `count` zählt auch eine Liste ([[COLL-18]]). Den Namen, den nichts bindet und den keine Deklaration trägt, meldet [[FILE-76]], außer an `count`: Dort kann er auch eine Liste der Bibliothek meinen, und das Modell hält an wie an jedem solchen Namen (Kasten `library` in [[20-expressions]]).

```python
GIVES = {'texture': ('Image', 'Images', 'Video'), 'audio': ('Video', 'Sound'), 'ended?': ('Video', 'Sound'),
         'duration': ('Video', 'Sound'), 'count': ('Images',), 'file': ('File',)}    # a form that reads a source -> the kinds that give it


def kind_of(name, facts):
    """The kind of the source or device of this name; None where there is none."""
    tree = heads_in(facts).devices.get(name)
    return None if tree is None else tree.items[0].text


def reads_well(head, kind, args, options):
    """Is a read of a source of this kind written as the chapter knows it? A place in the folder or a name behind an
    Images, no time behind an Image, a time or :on behind a film or a sound, :else at a texture."""
    most = {'duration': 1, 'count': 1, 'file': 1, 'texture': {'Image': 1}.get(kind, 2)}.get(head, 2)
    least = 2 if head == 'texture' and kind == 'Images' else 1
    known = ({':else'} if head == 'texture' else set()) | ({':on'} if head == 'audio' or head == 'texture' and kind not in ('Image', 'Images') else set())
    return least <= len(args) <= most and set(options) <= known and not (':on' in options and len(args) == 2)


def reading_a_source(before):
    """The scanner of one of these forms; before: how the form is read where it names no source."""
    def scan_read_of_a_source(node, scope, owner, facts):
        head, (args, options) = node.items[0].text, call_parts(node) or (node.items[1:2], None)
        named = bool(args) and is_name(args[0])
        if before is not None and (not named or resolve(args[0], scope, owner).binding is not None
                                   or head == 'count' and kind_of(args[0].text, facts) is None):
            before(node, scope, owner, facts)
            return
        if not named or options is None or not reads_well(head, kind_of(args[0].text, facts), args, options):
            leave_open(facts, 'signatures', f'{text_of(node)} in Zeile {node.line}')
            return
        facts.note('file-reads', node)
        for x in (*args[1:], *options.values()):
            scan(x, scope, owner, facts)
    return scan_read_of_a_source


def no_texture_of_a_source(node, scope, owner, facts):
    leave_open(facts, 'library', f'Operator texture in Zeile {node.line}')


for head, before in {**dict.fromkeys(GIVES), 'texture': no_texture_of_a_source, 'count': SCANNERS['count']}.items():
    SCANNERS[head] = reading_a_source(before)


def reads_a_source(node, facts):
    return any(n.path == node.path for n in facts.notes.get('file-reads', []))


def source_and_kind(node, facts):
    name = node.items[1].text
    return name, kind_of(name, facts)
```

Was hinter dem Namen steht, prüft der Prüfer der Typen: eine `Duration` als Zeit, ein `Int` oder ein `String` an einem Ordner, Events hinter `:on` und ein Raster hinter `:else`.

```python
def typed_read(gives, before=None):
    """The typer of a form that reads a source: gives(node, typing) is the type of what it gives; before: the typer of
    the form where it reads none."""
    def type_read(node, t):
        if not reads_a_source(node, t.facts):
            return ANY if before is None else before(node, t)
        args, options = call_parts(node)
        name, kind = source_and_kind(node, t.facts)
        for x in args[1:]:
            got = type_of(x, t)
            if kind == 'Images':
                t.known(got, lambda got=got, x=x: seen(got, t) == STRING or t.expect(INT, got, x.line, f'ein Bild aus {name}'))
            else:
                t.expect(DURATION, got, x.line, f'die Zeit an {name}')
        for word, x in options.items():
            behind_option(word, x, type_of(x, t), t)
        return gives(node, t)
    return type_read


def behind_option(word, node, got, t):
    def check():
        typ = seen(got, t)
        if typ != ANY and not (is_raster(typ) if word == ':else' else typ.name == 'Events'):
            t.report('E-TYP-09', node.line, f'hinter {word} steht {show_type(typ)}, kein' + (' Raster' if word == ':else' else 'e Events'))
    t.at_end.append(check)
```

```fuga finding=E-TYP-09@2
(Video film :file "wal.mp4")
(texture film 2.0)
```

```fuga finding=E-TYP-09@2
(Images bilder :folder "fotos/" :watch true)
(texture bilder 2.0)
```

```fuga finding=E-TYP-09@2
(Video film :file "wal.mp4")
(texture film :else 0.5)
```

```fuga finding=E-TYP-09@3
(Sound gong :file "gong.wav")
(AudioOut boxen)
(output boxen (audio gong :on true))
```

```fuga clean open=signatures
(Images bilder :folder "fotos/" :watch true)
(texture bilder)
```

```fuga clean open=signatures
(Image logo :file "logo.png")
(texture logo (seconds 1.0))
```

```fuga clean open=signatures
(Image logo :file "logo.png")
(Gpio knopf :pin 17)
(texture logo :on (port knopf pressed))
```

```fuga clean open=signatures
(Video film :file "wal.mp4")
(Gpio knopf :pin 17)
(texture film (seconds 1.0) :on (port knopf pressed))
```

```fuga clean open=signatures
(Video film :file "wal.mp4")
(duration film (seconds 1.0))
```

```fuga clean open=signatures
(Video film :file "wal.mp4")
(texture film :else)
```

```fuga clean open=signatures
(audio "gong.wav")
```

Ein gebundener Name an `texture` ist ein Bild, das die Bibliothek kennt; an `count` ist es eine Liste, auch wenn eine Quelle ebenso heißt:

```fuga clean open=library
(let [x 1] (texture x))
```

```fuga clean open=library
(count bidler)
```

```fuga clean value=2
(Images bilder :folder "fotos/" :watch true)
(let [bilder [7 8]] (count bilder))
```

Eine Angabe, deren Wert das Kapitel nicht kennt, hält das Modell an: hinter `:loop`, `:watch` und `:time` steht `true` oder `false`, hinter `:fit` `:contain`, `:cover` oder `:stretch`, hinter `:size` `:original`, hinter `:preload` `:at-start`, `:on-cue` oder `:on-use`, hinter `:separator` `","` oder `";"`.

```python
TRUTHS = ('true', 'false')
CHOICES = {':loop': TRUTHS, ':watch': TRUTHS, ':time': TRUTHS, ':fit': (':contain', ':cover', ':stretch'), ':size': (':original',),
           ':preload': (':at-start', ':on-cue', ':on-use'), ':separator': ('","', '";"')}


def option_words(facts):
    for tree in facts.notes.get('devices', []):
        for key, value in read_parts(tree, 1)[1] if tree.items[0].text in FILES else ():
            if key.text in CHOICES and text_of(value) not in CHOICES[key.text]:
                leave_open(facts, 'signatures', f'{key.text} {text_of(value)} an {given_name(tree)} in Zeile {tree.line}')


AFTER.append(option_words)
```

```fuga clean open=signatures
(Video film :file "wal.mp4" :size [640 480])
(ok? film)
```

```fuga clean open=signatures
(Video film :file "wal.mp4" :loop 3)
(ok? film)
```

## Film und Bild

Welches Bild ein Film zu einer Zeit zeigt, rechnet `frame_at`; `eval_texture` macht daraus ein Raster der Größe, die gilt. Ob der Host ein Bild schon entpackt hat, rechnet das Modell nicht: Bei ihm ist jedes sofort da ([[FILE-06]]).

```python
def time_read(node, args, options, env, run):
    """The time since the beginning of a film or a sound that a read asks for; None before the first event behind :on (FILE-18)."""
    if ':on' in options:
        return since_event(node, options[':on'], env, run)
    return evaluate(args[1], env, run).units if len(args) == 2 else now(node, run).units      # FILE-02


def transparent(size):
    return Raster(size, (Color((0.0,) * 4),) * math.prod(size))


TYPERS['texture'] = typed_read(lambda node, t: RASTER)
GPU_FORMS['texture'] = lambda node, facts, seen_: 2 if reads_a_source(node, facts) else None


@form('texture')
def eval_texture(node, env, run):
    args, options = call_parts(node)
    tree, content = run.island.islands.heads.devices[args[0].text], content_of(run.island, args[0].text)
    kind, loop = tree.items[0].text, says(tree, ':loop', 'true')
    otherwise = evaluate(options[':else'], env, run) if ':else' in options else None
    which = evaluate(args[1], env, run) if kind == 'Images' else time_read(node, args, options, env, run) if kind == 'Video' else 0
    if content is None or kind == 'Images' and picture_in(content, which) is None:
        return transparent(reference_size(node, run)) if otherwise is None else otherwise     # FILE-24, FILE-35, FILE-36
    size, fit = content.size if says(tree, ':size', ':original') else reference_size(node, run), option(read_parts(tree, 1)[1], ':fit')    # FILE-26, FILE-27
    if which is None:
        return transparent(size)                                                              # FILE-18
    number = {'Image': lambda: 1, 'Images': lambda: picture_in(content, which), 'Video': lambda: frame_at(content, which, loop)}[kind]()
    return on_the_target(number, content.size, size, ':contain' if fit is None else fit.text)


def pictures(text, ticks, size=(1, 1)):
    """The greys main gives in each tick, with this reference size: None for a transparent texel, one for all where they are alike."""
    greys = [[None if texel.channels[3] == 0.0 else texel.channels[0] for texel in value.texels] for value, effects in run_session(text, ticks, size=size)]
    return [g[0] if len(set(g)) == 1 else g for g in greys]
```

![[FILE-01]]

![[FILE-02]]

![[FILE-03]]

![[FILE-04]]

![[FILE-05]]

![[FILE-06]]

![[FILE-24]]

### Größe

![[FILE-26]]

![[FILE-27]]

![[FILE-28]]

![[FILE-29]]

### Farbe und Lage

![[FILE-38]]

![[FILE-39]]

### Ein Ordner voller Bilder

![[FILE-31]]

![[FILE-32]]

![[FILE-30]]

![[FILE-33]]

![[FILE-34]]

![[FILE-35]]

![[FILE-36]]

![[FILE-37]]

## Ton

Was `(audio q t)` in `main` gibt, ist ein Wert vom Typ `Audio` ([[86-devices]]): welcher Ton an welcher Stelle, nicht seine Samples. Der Host spielt ihn. Was er von Tick zu Tick tut, rechnen Funktionen dieses Abschnitts in Sitzungen; wie Samples klingen, rechnet das Modell nicht.

```python
TYPERS['audio'] = typed_read(sound_where)


@form('audio')
def eval_audio(node, env, run):
    args, options = call_parts(node)
    t = time_read(node, args, options, env, run)
    if t is None or content_of(run.island, args[0].text) is None:
        return Audio()                                                                        # FILE-18, FILE-25
    return Audio((Voice(args[0].text, t, 1.0, node.path),))
```

![[FILE-07]]

![[FILE-19]]

![[FILE-10]]

![[FILE-08]]

![[FILE-09]]

![[FILE-11]]

![[FILE-12]]

![[FILE-13]]

![[FILE-25]]

## Länge und Ende

![[FILE-14]]

![[FILE-15]]

![[FILE-16]]

## Bei einem Event von vorn

![[FILE-17]]

![[FILE-18]]

## Wann eine Datei geladen wird

![[FILE-40]]
