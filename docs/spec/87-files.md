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

Bilder, Filme, Töne und Tabellen, die in Dateien liegen, und was ein Programm in Dateien schreibt. Die Sätze stehen in [[ADR-0133]]; die Nummer einer Regel `FILE-n` ist die ihres Satzes Nn dort. Die Sätze über die Uhr stehen in [[74-time]] und [[DEVICE-96]]; darum springt die Reihe von FILE-92 zu Satz N121, der [[FILE-93]] ist, und den Sätzen N123 bis N126 aus den Nachträgen, [[FILE-94]] bis [[FILE-97]].

Eine Quelle aus einer Datei steht als Deklaration auf oberster Ebene, wie ein Gerät: Name, Datei und Angaben. Gelesen wird sie dort, wo das Programm sie braucht, immer in einer Klammer, die es sagt: `(texture film t)` und `(texture bilder i)` geben ein Bild, `(audio film t)` einen Ton, `(file termine)` einen Wert. Wo ein Film steht, sagt das Programm, mit einer Zeit; der Host hält Dateien und Entpacker im Vorrat.

## Die Arten

| Art | Angaben | liefert |
| --- | --- | --- |
| `Image` | `:file`, `:size`, `:fit`, `:watch`, `:preload` | `(texture x)` |
| `Images` | `:folder`, `:size`, `:fit`, `:watch` | `(texture x i)`, `(texture x name)`, `(count x)` |
| `Video` | `:file`, `:loop` (sonst falsch), `:size`, `:fit`, `:watch`, `:preload` | `(texture x t)`, `(audio x t)`, `(ended? x t)`, `(duration x)` |
| `Sound` | `:file`, `:loop` (sonst falsch), `:watch`, `:preload` | `(audio x t)`, `(ended? x t)`, `(duration x)` |
| `Font` | `:file`, `:watch`, `:preload` | die Schrift hinter `:font` ([[96-lettering]]) |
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
| `;; @ 0 schrift (Font)` | eine Schrift; das Modell rechnet jede mit denselben Maßen ([[LETTER-24]]) |
| `;; @ 4 film :late 26 :shows 25` | wer in einem Tick, der in Tick 4 von `show` beginnt, Bild 26 des Films liest, sieht noch Bild 25; ohne `:shows` ist keines da ([[MEDIA-05]], [[MEDIA-06]]) |
| `;; @ 4 bilder :late "a.jpg"` | wer dann dieses Bild des Ordners liest, findet es noch nicht geladen; ein `:shows` gibt es hier nicht, denn dann gilt [[FILE-24]] |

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


MEASURES = {'Image': {':size'}, 'Images': {':size', ':names'}, 'Video': {':fps', ':duration', ':size'}, 'Sound': {':duration'}, 'Font': set()}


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
    return (number, parts) if word == ':fps' else number * SECOND // parts or None    # shorter than one unit: no duration


MEDIUM = 'Medium{}'       # the type of what stands in such a source; no program can write it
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
    'Font': medium_kind('Font', ':file', ':watch', ':preload'),
    'File': Kind((':file', ':type', ':else', ':watch'), (':file',), (), delivers=content_of_a_file, content=lambda tree: None),
    'CsvLog': Kind((':file', ':type', ':separator', ':time'), (':file',), (), {':separator': '","', ':time': 'true'}, takes=takes('messages')),
    'Folder': Kind((':folder',), (':folder',), (), delivers=outputs_named(results=('(Events (Result String))',)), takes=takes('messages')),
}
DEVICES.update(FILES)


def scan_source(node, scope, owner, facts):
    """Read like a device (72-sources); what stands behind the :else of a File is an expression."""
    scan_device(node, scope, owner, facts)
    otherwise = option((read_parts(node, 1) or ((), ()))[1], ':else')
    if otherwise is not None:
        scan(otherwise, scope, owner, facts)


for name in FILES:
    SCANNERS[name] = scan_source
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
>>> said('Sound', '(Sound :duration 0.000000000001)'), said('Sound', '(Sound :duration 0.000000001)').duration
('falsch: (Sound :duration 0.000000000001)', 254)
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
    most = {'duration': 1, 'count': 1, 'file': 1, 'model': 1, 'texture': {'Image': 1}.get(kind, 2)}.get(head, 2)
    least = 2 if head == 'texture' and kind == 'Images' else 1
    known = ({':else'} if head == 'texture' else set()) | ({':on'} if head == 'audio' or head == 'texture' and kind not in ('Image', 'Images') else set())
    return least <= len(args) <= most and set(options) <= known and not (':on' in options and len(args) == 2)


def stands_for_a_value(word, scope, owner, facts):
    """Does a let, a parameter or a pattern bind this name here? Then it comes before a source or a Timeline of the name
    (ADR-0133, LINE-38); a definition binds nothing."""
    binding = resolve(word, scope, owner).binding
    return binding is not None and not names_definition(binding, facts)


def reading_a_source(before):
    """The scanner of one of these forms; before: how the form is read where it names no source."""
    def scan_read_of_a_source(node, scope, owner, facts):
        head, (args, options) = node.items[0].text, call_parts(node) or (node.items[1:], None)
        named = bool(args) and is_name(args[0])
        kind = kind_of(args[0].text, facts) if named and not isinstance(args[0], Prefixed) else None
        well = named and options is not None and reads_well(head, kind, args, options)
        if before is not None and (not named or stands_for_a_value(args[0], scope, owner, facts)
                                   or head == 'count' and kind is None):
            before(node, scope, owner, facts)
            return
        if not well and head == 'count':
            facts.note('miscounted-source', node)                # one argument, as with a list (DEFOP-34)
            return
        if not well:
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


READERS.append(lambda facts: [(n.line, n.path, text_of(n)) for n in facts.notes.get('file-reads', [])])


def source_and_kind(node, facts):
    name = node.items[1].text
    return name, kind_of(name, facts)
```

![[FILE-76]]

In einem Programm aus mehreren Modulen heißt eine Quelle überall, wie sie im Text heißt ([[MOD-15]]), auch wo ein Modul eine Definition mit ihrem Namen hat; eine aus einem Modul, das `use` nicht bringt, ist `E-NAME-07` ([[MOD-14]]):

```fuga clean value=[0.0|1.0|7.0]
(module haupt)
(use technik)
(defop film [] -> Float 0.0)
(defop a [] -> Float 1.0)
[(+ (film) (seconds (duration film))) (if (ended? film) (a) 2.0) (file a)]
;; ---
(module technik)
(Video film :file "wal.mp4")
(File a :file "a.json" :type Float :else 7.0 :watch true)
```

```fuga clean value=0
(module haupt)
(use technik :as t)
(count t/bilder)
;; ---
(module technik)
(Images bilder :folder "fotos/" :watch true)
```

```fuga finding=E-NAME-07@3,E-NAME-07@4,E-NAME-07@5,E-NAME-07@6,E-NAME-07@7,E-NAME-07@8 size=1x1
(module haupt)
(use technik :only [an])
(let [bild (texture film)
      ton (audio film)]
  [(count bilder)
   (round-int (seconds (duration film)))
   (if (ended? film) 1 0)
   (file a)])
;; ---
(module technik)
(defop an [] -> Int 1)
(Video film :file "wal.mp4")
(Images bilder :folder "fotos/" :watch true)
(File a :file "a.json" :type Int :else 1 :watch true)
```

Eine Quelle lesen ist lesen ([[PURE-49]]); wo umgebungsfrei verlangt ist, steht es nicht ([[PURE-21]]):

```fuga finding=E-FREI-01@2
(Video film :file "wal.mp4")
(defisland a :tick 60 :out [(lang Float :init (seconds (duration film)))] (send 1.0 -> lang))
```

```fuga clean value=0.0
(Video film :file "wal.mp4")
(defop laenge [] -> Float :pure (seconds (duration film)))
(laenge)
```

```pycon
>>> tick_inputs(read('(Video film :file "wal.mp4")\n(ended? film (duration film))\n(ok? film)'))
{'main': ('duration film', 'ended? film', 'ok? film')}
```

Was hinter dem Namen steht, prüft der Prüfer der Typen: eine `Duration` als Zeit, ein `Int` oder ein `String` an einem Ordner, Events hinter `:on` und ein Raster hinter `:else`.

```python
def typed_read(gives, before=None):
    """The typer of a form that reads a source: gives(node, typing) is the type of what it gives; before: the typer of
    the form where it reads none."""
    def type_read(node, t):
        if node in t.facts.notes.get('miscounted-source', []):
            t.miscalled(node, 'count nimmt ein Argument')
            return INT
        if not reads_a_source(node, t.facts):
            return ANY if before is None else before(node, t)
        args, options = call_parts(node)
        name, kind = source_and_kind(node, t.facts)
        if kind not in GIVES[node.items[0].text]:                                             # FILE-76
            t.give_up(*[type_of(x, t) for x in (*args[1:], *options.values())])
            return ANY
        for x in args[1:]:
            got = type_of(x, t)
            if kind == 'Images':
                t.known(got, lambda got=got, x=x: seen(got, t) == STRING or t.expect(INT, got, x, f'ein Bild aus {name}'))
            else:
                t.expect(DURATION, got, x, f'die Zeit an {name}')
        for word, x in options.items():
            behind_option(word, x, type_of(x, t), t)
        return gives(node, t)
    return type_read


def behind_option(word, node, got, t):
    def check():
        if seen(got, t) != ANY and seen(got, t).name != 'Events':
            t.report('E-TYP-09', t.origin(node).line, ':on nimmt Events')

    if word == ':else':
        t.expect(PICTURE, got, node, 'was ein Bild ersetzt')
    else:
        t.known(got, check)
```

```fuga finding=E-TYP-09@2 size=1x1
(Video film :file "wal.mp4")
(texture film 2.0)
```

```fuga clean open=signatures
(Video film :file "wal.mp4")
(texture film (seconds 1.0) (seconds 2.0))
```

```fuga clean open=signatures
(Video film :file "wal.mp4")
(audio film (seconds 1.0) (seconds 2.0))
```

`:on` steht an einem Film und an einem Ton, nicht an einem Bild und nicht an `ended?`:

```fuga clean value=1x1 size=1x1
(Trigger los)
(Video film :file "wal.mp4")
(size-of (texture film :on (port show los)))
```

```fuga clean open=signatures
(Trigger los)
(Video film :file "wal.mp4")
(ended? film :on (port show los))
```

`count` nimmt genau ein Argument, eine Liste wie einen Ordner ([[DEFOP-34]]):

```fuga finding=E-AUFRUF-01@2
(Images bilder :folder "fotos/" :watch true)
(count bilder 1)
```

```fuga finding=E-TYP-09@2 size=1x1
(Images bilder :folder "fotos/" :watch true)
(texture bilder 2.0)
```

```fuga finding=E-TYP-09@2 size=1x1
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

Eine Definition bindet keinen Namen in einem `let`. Ein `defop`, der wie eine Quelle heißt, verdeckt sie deshalb auch an `texture` und `count` nicht, wie an `file` und wie ein Control ([[ADR-0133]], [[MOD-15]]):

```fuga clean size=1x1
(Image logo :file "logo.png")
(defop logo [] -> Int 1)
(texture logo)
```

```fuga clean value=0
(Images bilder :folder "fotos/" :watch true)
(defop bilder [] -> Int 1)
(count bilder)
```

```fuga clean value=0
(module haupt)
(use fotos)
(defop bilder [] -> Int 1)
(count bilder)
;; ---
(module fotos)
(Images bilder :folder "fotos/" :watch true)
```

```fuga clean value=2
(module haupt)
(use fotos)
(defop bilder [] -> Int 1)
(let [bilder [7 8]] (count bilder))
;; ---
(module fotos)
(Images bilder :folder "fotos/" :watch true)
```

Eine Island ist keine Quelle. Heißt eine wie der `defop`, meint der Name an `count` den `defop`, und der gibt keine Sammlung:

```fuga finding=E-TYP-07@4
(module haupt)
(use lib)
(defisland liste :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(count liste)
;; ---
(module lib)
(defop liste [] -> Int 1)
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

Welches Bild ein Film zu einer Zeit zeigt, rechnet `frame_at`; `eval_texture` macht daraus ein Raster der Größe, die gilt. Ob der Host ein Bild schon entpackt hat, rechnet das Modell nicht: Bei ihm ist jedes sofort da ([[FILE-06]]), außer wo das Drehbuch sagt, dass es fehlt ([[MEDIA-05]]).

```python
def time_read(node, args, options, env, run):
    """The time since the beginning of a film or a sound that a read asks for; None before the first event behind :on (FILE-18)."""
    if ':on' in options:
        return since_event(node, options[':on'], env, run)
    return evaluate(args[1], env, run).units if len(args) == 2 else now(node, run).units      # FILE-02


CLEAR = Color((0.0,) * 4)


def transparent(size):
    return Raster(size, (CLEAR,) * math.prod(size))


PICTURE = Con('Texture', (COLOR,))
TYPERS['texture'] = typed_read(lambda node, t: PICTURE)


@form('texture')
def eval_texture(node, env, run):
    args, options = call_parts(node)
    kind = run.island.islands.heads.devices[args[0].text].items[0].text

    def asked():
        return evaluate(args[1], env, run) if kind == 'Images' else time_read(node, args, options, env, run) if kind == 'Video' else None
    given = {word: evaluate(options[word], env, run) if word == ':else' else asked()
             for word in (options if ':on' in options else ['', *options])}                  # in the order of the text (FAIL-19)
    otherwise, which = given.pop(':else', None), *given.values()
    return picture_of(args[0].text, which, node, run, otherwise)


def size_of_island(node, run):
    """The size of reference of the island, for a picture without its own (FILE-26, LINE-31); one texel where it has none,
    for the source of a file that is not there (MEDIA-08)."""
    return reference_size(node, run) or (1, 1)


def picture_of(name, which, node, run, otherwise=None, own_size=True):
    """What a source gives: an image, a film at the time which, None before the first event, a folder at this place or
    under this name; otherwise: what stands for it where it is not there; own_size: does its :size count (95-timeline)?"""
    tree, content = run.island.islands.heads.devices[name], content_of(run.island, name)
    kind, loop = tree.items[0].text, says(tree, ':loop', 'true')
    READ[0]((last_arrived(run.island, name, CONTENT), which, text_of(tree)), run)      # a Clip names it, not the form that reads (95-timeline)
    if content is None or kind == 'Images' and picture_in(content, which) is None:
        return transparent(size_of_island(node, run)) if otherwise is None else otherwise     # FILE-24, FILE-35, FILE-36
    size = content.size if own_size and says(tree, ':size', ':original') else size_of_island(node, run)    # FILE-26, FILE-27
    fit = option(read_parts(tree, 1)[1], ':fit')
    if kind == 'Video' and which is None:
        return transparent(size)                                                              # FILE-18
    number = {'Image': lambda: 1, 'Images': lambda: picture_in(content, which), 'Video': lambda: frame_at(content, which, loop)}[kind]()
    number = picture_that_stands(run.island, name, number, content.names)
    READ[0](number, run)                                                                      # another one may stand for it (MEDIA-05)
    if number is None:
        return transparent(size) if otherwise is None else otherwise                          # FILE-24, MEDIA-05
    return on_the_target(number, content.size, size, ':contain' if fit is None else fit.text)


def pictures(text, ticks, size=(1, 1)):
    """The greys main gives in each tick, with this reference size: None for a transparent texel, one for all where they are alike."""
    greys = [[None if texel.channels[3] == 0.0 else max(texel.channels[:3]) for texel in value.texels] for value, effects in run_session(text, ticks, size=size)]
    return [g[0] if len(set(g)) == 1 else g for g in greys]
```

```pycon
>>> show_value(transparent((2, 1)))
'2x1[(0.0 0.0 0.0 0.0);(0.0 0.0 0.0 0.0)]'
```

Der Text zeigt, dass `(texture …)` ein Raster mit zwei Dimensionen ist ([[66-gpu]]):

```fuga finding=E-GROESSE-01@2 size=1x1
(Image logo :file "logo.png")
(+ (texture logo) (generate (vox 2 2 2) (fn [p] 1.0)))
```

![[FILE-01]]

![[FILE-02]]

![[FILE-03]]

![[FILE-04]]

![[FILE-05]]

![[FILE-06]]

![[FILE-24]]

![[MEDIA-05]]

![[MEDIA-06]]

![[NR-237]]

### Größe

![[FILE-26]]

![[FILE-27]]

![[MEDIA-07]]

![[MEDIA-08]]

![[NR-246]]

![[FILE-28]]

![[FILE-29]]

### Farbe und Lage

![[FILE-38]]

![[MEDIA-03]]

![[NR-235]]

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
    if reads_samples(run.island):
        return SILENT                                                                         # FILE-19
    if t is None or content_of(run.island, args[0].text) is None:
        return Audio()                                                                        # FILE-18, FILE-25
    return Audio((Voice(args[0].text, t, 1.0, in_element(node.path, run)),))
```

![[FILE-07]]

![[FILE-19]]

![[MEDIA-10]]

![[FILE-20]]

![[FILE-21]]

![[FILE-22]]

![[FILE-23]]

![[FILE-10]]

![[MEDIA-11]]

![[FILE-08]]

![[FILE-09]]

![[FILE-11]]

![[FILE-12]]

![[FILE-96]]

![[MEDIA-09]]

![[MEDIA-01]]

![[NR-234]]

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

## Daten

Was ein `File` gibt, ist ein Wert des Programms. Sein Typ sagt, was aus dem Text der Datei wird; ihre Endung sagt, wie der Text geschrieben ist.

![[FILE-41]]

![[FILE-42]]

![[FILE-43]]

`:else` rechnet der Host, wenn der Lauf beginnt, außerhalb eines Ticks. Darum ist es umgebungsfrei ([[PURE-58]]):

```fuga finding=E-FREI-01@1
(File a :file "a.json" :type Float :else tick-rate :watch true)
(file a)
```

```fuga finding=E-FREI-01@2
(Stored s :type Int :else 0)
(File a :file "a.json" :type Int :else (stored s) :watch true)
(file a)
```

```python
@rule('PURE-58')
def else_of_a_file(facts):
    """The host computes the :else of a File outside of a tick."""
    places = environment_places(facts)
    for tree in declared(facts, 'File'):
        otherwise = option(read_parts(tree, 1)[1], ':else')
        if otherwise is not None and found_in(otherwise, places, facts):
            yield Finding('E-FREI-01', otherwise.line, f':else von {given_name(tree)} ist nicht umgebungsfrei')


def declared(facts, *kinds):
    """The declarations of these kinds, in the order of the text."""
    return [tree for tree in facts.notes.get('devices', []) if tree.items[0].text in kinds]


def path_of(tree):
    """The path of the file or the folder a declaration names; None where none stands there."""
    for word in PATHS:
        written = option(read_parts(tree, 1)[1], word)
        if written is not None and is_string(written):
            return string_of(written.text)
    return None


PATHS = (':file', ':folder')
```

### Welche Typen aus einer Datei kommen

![[FILE-48]]

![[FILE-50]]

![[FILE-51]]

### Vom Text zum Wert

Das Modell liest die Datei nicht, aber es rechnet, was aus ihrem Text wird ([[ADR-0133]], T2): `read_file` nimmt den Namen einer Datei, ihren Text, einen Typ und die Definitionen des Programms und gibt den Wert, wie ein Beispiel ihn schreibt, oder die Meldung ([[FILE-45]]). Der Rechner steht dabei in Berlin, im Winter. Ein Teil einer Datei, eine Zelle oder ein Wert in JSON, ist ein `Part`; was sich nicht lesen lässt, ist ein `Unreadable` mit der Zeile, in der es beginnt.

```python
@dataclass(frozen=True)
class Part:
    """What stands at one place of a file: a cell of a table or a value in JSON."""
    kind: str             # 'cell', 'text', 'number', 'word' (true, false, null), 'list' or 'object'
    value: object         # the text of a cell, a text or a number; the parts of a list; (name, part) for each part of an object
    line: int             # where it begins


class Unreadable(Exception):
    """A part of a file has no value of its type: the line in which it begins, and why."""


@dataclass(frozen=True)
class Reading:
    """What the host knows when it reads a file: its name, the program, the separator of a table and the time zone of the computer."""
    file: str
    trees: tuple
    separator: str = ''
    zone: object = fixed_zone(3600)

    @property
    def found(self):
        return program_types(self.trees)


def value_in_file(file, text, typ, program=''):
    """What a File of this type gives once this text stands in its file; Unreadable where it is not to be read so."""
    typ, trees = read(typ)[0], tuple(read(program))
    if text_of(typ) == 'String':
        return text                                                                           # FILE-49
    if file.endswith('.csv'):
        return rows_of(file, text, typ.items[1], trees)
    return value_of(typ, json_of(text), Reading(file, trees))


def read_file(file, text, typ, program=''):
    try:
        return show_value(value_in_file(file, text, typ, program))
    except Unreadable as wrong:
        return message(file, wrong)
```

![[FILE-62]]

![[FILE-49]]

Aus einem Teil wird ein Wert nach dieser Tabelle. Leerzeichen am Rand einer Zelle zählen nur an einem `String`; ein Objekt, das ein Feld oder einen Schlüssel zweimal nennt, lässt sich nicht lesen.

| Typ | in einer Zelle | in JSON |
| --- | --- | --- |
| `String` | der Text, wie er dasteht | ein Text |
| `Int` | eine Zahl ohne Punkt nach [[READ-06]] | eine Zahl ohne Bruchteil, auch `12.0` |
| `Float` | eine Zahl nach [[READ-06]]; trennt nicht das Komma, auch `21,5` | jede Zahl |
| `Bool` | `true`, `wahr`, `1` und `false`, `falsch`, `0`, ohne Groß und Klein | `true`, `false` |
| ein Enum ohne Payload | der Name eines Falls, verglichen wie ein Feldname ([[FILE-53]]) | derselbe als Text |
| `WallTime`, `Date`, `TimeOfDay` | die Texte der Tabelle in [[74-time]] | derselbe als Text, `WallTime` auch als Zahl ([[TIME-40]]) |
| `Vec2`, `Vec3` | nicht in einer Zelle | eine Liste von zwei oder drei Zahlen |
| ein Record | nicht in einer Zelle | ein Objekt |
| eine Liste, eine `Map` | nicht in einer Zelle | eine Liste, ein Objekt |
| eine `Option` | leer ist `(None)` | `null` ist `(None)` |
| ein `Result` | `(Ok …)` mit dem Wert; lässt er sich nicht lesen, `(Err …)` mit der Meldung | ebenso |

Liegt eine Zahl außerhalb des Bereichs von `Int` oder `Float`, lässt sie sich nicht lesen, wie bei `parse-int` ([[TEXT-28]]).

![[FILE-61]]

![[FILE-44]]

![[FILE-45]]

![[FILE-46]]

### Felder

![[FILE-53]]

![[FILE-54]]

![[FILE-55]]

### Tabellen

`table_of` zerlegt den Text einer Tabelle in ihre Zeilen, jede die Folge ihrer Zellen. Eine Zeile endet mit `\n`, `\r\n` oder `\r`.

![[FILE-60]]

![[FILE-59]]

![[FILE-52]]

![[FILE-56]]

![[FILE-58]]

![[FILE-57]]

### JSON

Was JSON ist, sagt RFC 8259. `json_of` liest den Text einer solchen Datei; was dort nicht so geschrieben ist, lässt sich nicht lesen.

```python
JSON_WORDS = {'true': True, 'false': False, 'null': None}
JSON_SPACE = (' ', '\t', '\n', '\r')
JSON_ESCAPES = {'"': '"', '\\': '\\', '/': '/', 'b': '\b', 'f': '\f', 'n': '\n', 'r': '\r', 't': '\t'}


def json_of(text):
    """The value a JSON text writes, as a Part."""
    part, i = json_part(text, 0)
    i = after_space(text, i)
    if i < len(text):
        raise Unreadable(line_at(text, i), 'hinter dem Wert steht noch etwas')
    return part


def line_at(text, i):
    return text[:i].replace('\r\n', '\n').replace('\r', '\n').count('\n') + 1


def after_space(text, i):
    while text[i:i + 1] in JSON_SPACE:
        i += 1
    return i


def json_part(text, i):
    """(the value that begins here or behind some space, the place behind it)."""
    i = after_space(text, i)
    line, first, end = line_at(text, i), text[i:i + 1], i
    if first == '"':
        written, end = json_text(text, i)
        return Part('text', written, line), end
    if first == '[':
        return json_parts('list', ']', text, i, json_part)
    if first == '{':
        return json_parts('object', '}', text, i, json_member)
    while text[end:end + 1] not in ('', ',', ':', ']', '}', *JSON_SPACE):
        end += 1
    word = text[i:end]
    if word not in JSON_WORDS and json_number(word) is None:
        raise Unreadable(line, f'hier steht ‚{word}‘, kein Wert' if word else 'hier fehlt ein Wert')
    return Part('word', JSON_WORDS[word], line) if word in JSON_WORDS else Part('number', word, line), end


def json_parts(kind, close, text, start, part_at):
    """A list or an object: what stands between its brackets, with a comma between two."""
    parts, i = [], after_space(text, start + 1)
    while text[i:i + 1] != close or parts:
        part, i = part_at(text, i)
        parts.append(part)
        i = after_space(text, i)
        if text[i:i + 1] == close:
            break
        i = behind_sign(',', text, i)
    return Part(kind, tuple(parts), line_at(text, start)), i + 1


def json_member(text, i):
    """(name, value) in an object."""
    name, i = json_text(text, after_space(text, i))
    part, i = json_part(text, behind_sign(':', text, i))
    return (name, part), i


def behind_sign(sign, text, i):
    i = after_space(text, i)
    if text[i:i + 1] != sign:
        raise Unreadable(line_at(text, i), f'hier fehlt ‚{sign}‘')
    return i + 1


def json_text(text, i):
    """(the text between two quotes, each escape as its character, the place behind it)."""
    i, units, line = behind_sign('"', text, i), [], line_at(text, i)
    while text[i:i + 1] != '"':
        if i == len(text) or text[i] < ' ':
            raise Unreadable(line, 'ein Text hat kein Ende in seiner Zeile')
        unit, i = (text[i], i + 1) if text[i] != '\\' else json_escape(text, i, line)
        units.append(unit)
    try:
        return ''.join(units).encode('utf-16', 'surrogatepass').decode('utf-16'), i + 1    # two halves are one character
    except UnicodeDecodeError:
        raise Unreadable(line, 'ein Text enthält ein halbes Zeichen') from None


def json_escape(text, i, line):
    letter, code = text[i + 1:i + 2], text[i + 2:i + 6]
    if letter in JSON_ESCAPES:
        return JSON_ESCAPES[letter], i + 2
    if letter != 'u' or len(code) != 4 or not set(code) <= set('0123456789abcdefABCDEF'):
        raise Unreadable(line, f'‚{text[i:i + 2]}‘ ist kein Zeichen eines Textes')
    return chr(int(code, 16)), i + 6


def json_number(word):
    """The value of a number as exact gives it; None where the word is none. No zero stands before another digit."""
    number, e, power = word.partition('e' if 'e' in word else 'E')
    size = power[1:] if power[:1] in ('+', '-') else power
    whole = number.lstrip('-').partition('.')[0]
    if not is_number(Atom(number, None)) or e and not of_digits(size) or whole[0] == '0' and len(whole) > 1:
        return None
    num, den, negative = exact(number)
    shift = 10 ** int(size or 0)
    return (num, den * shift, negative) if power[:1] == '-' else (num * shift, den, negative)
```

```pycon
>>> def json(text):
...     try:
...         return json_of(text)
...     except Unreadable as wrong:
...         return wrong.args
>>> json(' {"a": [1, -2.5e+1], "b" : null}\n')
Part(kind='object', value=(('a', Part(kind='list', value=(Part(kind='number', value='1', line=1), Part(kind='number', value='-2.5e+1', line=1)), line=1)), ('b', Part(kind='word', value=None, line=1))), line=1)
>>> json('[]'), json('{ }')
(Part(kind='list', value=(), line=1), Part(kind='object', value=(), line=1))
>>> json('"a\\u00e4\\n\\ud83d\\ude00\\/"').value
'aä\n😀/'
>>> [json(text) for text in ('', '[1,]', '[1 2]', '{"a" 1}', '{a: 1}', '1 2', '[1,\n 2')]
[(1, 'hier fehlt ein Wert'), (1, 'hier fehlt ein Wert'), (1, 'hier fehlt ‚,‘'), (1, 'hier fehlt ‚:‘'), (1, 'hier fehlt ‚"‘'), (1, 'hinter dem Wert steht noch etwas'), (2, 'hier fehlt ‚,‘')]
>>> [json(text) for text in ('"ab', '"a\nb"', '"\\x"', '"\\u00g1"', '"\\u00e', '"\\ud83d"')]
[(1, 'ein Text hat kein Ende in seiner Zeile'), (1, 'ein Text hat kein Ende in seiner Zeile'), (1, '‚\\x‘ ist kein Zeichen eines Textes'), (1, '‚\\u‘ ist kein Zeichen eines Textes'), (1, '‚\\u‘ ist kein Zeichen eines Textes'), (1, 'ein Text enthält ein halbes Zeichen')]
>>> [json_number(word) for word in ('12', '-0.5', '1.5e2', '15E-1', '0', '0.0', '01', '1.', '1e', '1e+', '+1', 'NaN')]
[(12, 1, False), (5, 10, True), (1500, 10, False), (15, 10, False), (0, 1, False), (0, 10, False), None, None, None, None, None, None]
>>> read_file('a.json', '[[], [1], []]', '(List (List Int))', '')
'[[]|[1]|[]]'
```

### Wann ein neuer Inhalt gilt

![[FILE-47]]

![[MEDIA-04]]

![[NR-236]]

![[FILE-65]]

![[MEDIA-02]]

![[NR-232]]

![[FILE-66]]

![[FILE-67]]

![[FILE-68]]

![[FILE-63]]

![[FILE-64]]

### Ob eine Datei da ist

![[FILE-69]]

![[FILE-70]]

![[FILE-71]]

### Wo eine Datei liegt

![[FILE-73]]

![[FILE-74]]

![[FILE-75]]

![[FILE-72]]

## Schreiben

In eine Datei schreibt ein Programm über ein Gerät: Es sendet an ein `CsvLog` oder einen `Folder` wie an jedes, das Nachrichten nimmt ([[DEVICE-62]]). Der Host schreibt nebenher; was dann in der Datei steht, rechnen Funktionen in Sitzungen.

### Ein Protokoll

Eine Zeile einer Tabelle schreibt der Host, wie die Tabelle oben eine Zelle liest: einen Text, eine Zahl mit den Ziffern ihres Texts ([[TEXT-07]], [[TEXT-09]]), `true` und `false`, den Namen eines Falls, eine Zeit wie [[TIME-43]], und an einer `Option` das, was in ihr steht, oder nichts. Eine Zeile endet mit `\n`. `log_file` rechnet ein Programm und gibt den Text, der danach in der Datei steht; `before` ist, was schon darin stand.

```python
def log_file(text, ticks, name, before=None):
    """What stands in the file of a CsvLog after the first ticks of a program, by the name of the file: the file itself
    and one that the host has put aside (FILE-82)."""
    islands = run_until(text, ticks)
    tree = islands.heads.devices[name]
    files = begun({} if before is None else {path_of(tree): before}, tree, islands.trees)
    for at, record in islands.given.get(name, []):
        files[path_of(tree)] += row_of(tree, record, islands, at) if GUARD['finite'](record) else ''        # DEVICE-99
    return files


def separator_at(tree):
    return ';' if says(tree, ':separator', '";"') else ','


def fields_of_a_log(tree, trees):
    """(name, type) for each field of the records a CsvLog takes."""
    return [(f.text, typ) for f, typ, options in program_types(trees).records[text_of(option(read_parts(tree, 1)[1], ':type'))][1]]
```

![[FILE-77]]

![[FILE-80]]

![[FILE-78]]

![[FILE-79]]

![[FILE-81]]

![[FILE-82]]

![[FILE-97]]

![[FILE-84]]

![[FILE-85]]

![[FILE-83]]

![[FILE-86]]

![[FILE-87]]

### Bilder und Texte

![[FILE-88]]

![[FILE-92]]

![[FILE-90]]

![[FILE-89]]

![[FILE-91]]

![[FILE-94]]

### Zeichen

![[FILE-95]]

## In welchem Modul die Namen liegen

![[FILE-93]]
