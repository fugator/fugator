---
type: chapter
title: "Quellen: Geräte, Controls, Trigger und das Drehbuch"
status: draft
date: 2026-12-17
needs:
  - "[[20-expressions]]"
  - "[[54-types]]"
  - "[[60-islands]]"
  - "[[61-ports]]"
  - "[[65-stored]]"
---
# Quellen: Geräte, Controls, Trigger und das Drehbuch

Was ein Programm von außen liest: die Ausgänge eines Geräts, die Controls und Trigger der Island `show` und was die Show mit `Send` an einen Eingang ohne `:from` schickt. Die Sätze stehen in [[ADR-0090]]; wie ein Beispiel die Außenwelt schreibt, sagt [[ADR-0091]].

Im Modell geschieht außerhalb der Islands nur, was das Drehbuch eines Beispiels schreibt: was ein Gerät liefert, wohin ein Fader geht, was `show` an einen Eingang schickt und wann ein Trigger auslöst. Was es nicht schreibt, geschieht nicht ([[ADR-0090]], F5). Cues, Presets und Bindings rechnet das Modell nicht; ein Drehbuch schreibt, was ein Cue tut, als Zeile für einen Fader oder einen Eingang.

## Geräte

Ein Gerät ist eine Deklaration `(Art name angaben…)` auf oberster Ebene. Das Modell kennt die Arten, die `DEVICES` nennt ([[SRC-03]]); von einer Deklaration liest es den Namen und die Art, und an jeder Angabe hält es am Kasten `sources` an (P8 in [[ADR-0090]]): Was eine Angabe wie `:filter` tut, ist geschehen, bevor das Gerät liefert. Eine Deklaration, die nicht so dasteht, kennt es nicht (Kasten `library` in [[20-expressions]]).

![[SRC-01]]

![[SRC-03]]

```python
def scan_device(node, scope, owner, facts):
    """(Art name angaben…) on the top level: its name and kind; at each option the model stops (P8)."""
    if len(node.items) < 2 or not is_name(node.items[1]) or len(node.path) != 1:
        leave_open(facts, 'library', f'{node.items[0].text} in Zeile {node.line}')
        return
    facts.note('devices', node)
    if node.items[2:]:
        leave_open(facts, 'sources', f'die Angaben des Geräts {node.items[1].text} in Zeile {node.line}')


for kind in DEVICES:
    scanner(kind)(scan_device)
```

```fuga open=sources
(Pen huion :api :wintab)
(count (port huion pen))
```

Ebenso eine einzelne Angabe:

```fuga open=sources
(Pen stift :druck)
(count (port stift pen))
```

```pycon
>>> gather(read('(Pen huion :api :wintab)')).undetermined
['sources: die Angaben des Geräts huion in Zeile 1']
```

```fuga open=library
(Pen)
```

Die Ausgänge der Geräte, der Controls und der Trigger stehen bei den Köpfen der Islands, damit `port`, `:from` und die Regeln von [[61-ports]] sie finden wie die Ausgänge einer Island: `show` hat einen Ausgang je Control und je Trigger, ein Gerät die, die seine Art nennt.

```python
def with_sources(trees, heads):
    """The outputs of show, of the devices and the triggers, each as an entry (SRC-01, SRC-19, Z1 in ADR-0090)."""
    outside, triggers = {}, {}
    for t in trees:
        if not is_call(t) or len(t.items) < 2 or not is_name(t.items[1]):
            continue
        kind, name = t.items[0].text, t.items[1]
        if kind == 'Control' and read_parts(t, 1) is not None:
            default = option(read_parts(t, 1)[1], ':default')
            outside.setdefault(('show', name.text), Entry(t, name, Atom('Control', t.line), () if default is None else ((Atom(':init', t.line), default),)))
        elif kind == 'Trigger' and len(t.items) == 2:
            triggers.setdefault(name.text, Entry(t, name, type_tree('(Events Unit)'), ()))
            outside.setdefault(('show', name.text), triggers[name.text])
        elif kind in DEVICES:
            for port, typ in DEVICES[kind].items():
                outside.setdefault((name.text, port), Entry(t, Atom(port, t.line), type_tree(typ), ()))
    heads.outside, heads.triggers = outside, triggers


def type_tree(text):
    return read(text)[0]


HEAD_PARTS.append(with_sources)
```

![[SRC-02]]

![[SRC-04]]

![[SRC-05]]

![[NR-103]]

![[SRC-06]]

![[SRC-07]]

## Was die Show an einen Eingang schickt

![[SRC-08]]

## Controls

Von einer Deklaration `(Control name angaben…)` kennt das Modell `:default` ([[PORT-29]]), `:range`, `:slew` und `:owner`. Jede andere Angabe, etwa `:persist`, `:combine` oder `:release`, hält am Kasten `library` an, bis ihr Paket sie bringt (Z5 in [[ADR-0090]]); ebenso ein `:range`, dessen Grenzen nicht als `[lo hi]` dastehen oder dessen Control keinen `:default` hat, ein `:range` an einem `:default`, der keine Zahl ist, ein `:slew` an einem `:default`, der kein `Float` ist, und ein `:owner`, hinter dem kein Schlüsselwort steht. Den `:default`, die Grenzen und `:slew` wertet der Host außerhalb eines Ticks aus ([[PORT-37]], [[PORT-38]], [[PORT-39]]); was in ihnen liest, Zustand hat oder wirkt, ist `E-FREI-01` ([[PURE-58]]).

```python
OPTIONS = (':default', ':range', ':slew', ':owner')


def bounds_of(written):
    """The two bounds of :range [lo hi]; none where it is not written so."""
    return written.items if isinstance(written, Seq) and written.open == '[' and len(written.items) == 2 else ()


def option_stops(facts):
    """What the model does not know of a declaration Control (Z5, SRC-10, SRC-14, SRC-18)."""
    for node in facts.notes.get('controls', []):
        pairs = read_parts(node, 1)[1]
        default, bounds, slew, owner = (option(pairs, word) for word in OPTIONS)
        what = f'des Control in Zeile {node.line}'
        if any(key.text not in OPTIONS for key, value in pairs) or twice(pairs):
            leave_open(facts, 'library', f'eine Angabe {what}')
        if bounds is not None and (default is None or not bounds_of(bounds)):
            leave_open(facts, 'library', f':range {what}')
        if owner is not None and not is_keyword(owner):
            leave_open(facts, 'library', f':owner {what}')


AFTER.append(option_stops)
```

```fuga open=library
(Control hell :default 0.5 :persist true)
```

```fuga open=library
(Control hell :range [0 1])
```

```fuga open=library
(Control hell :default "a" :range ["a" "b"])
```

```fuga open=library
(Control hell :default 1 :range [0 2] :slew 0.2)
```

```fuga open=library
(Control hell :range [0 1] :slew 0.2)
```

```fuga finding=E-FREI-01@2
(defisland a :tick 60 :out [(n Float :init 0.0)] (send 1.0 -> n))
(Control hell :default 0.5 :range [0 (port a n)])
```

Den `:default`, die Grenzen und `:slew` rechnet der Prüfer, wo ihre Typen passen ([[SRC-12]], [[SRC-13]], [[SRC-17]]); `numbers_of` gibt ihre Werte oder nichts. Wo `:range` oder `:slew` steht, ist der `:default` eine Zahl; sonst hält das Modell an. Ohne beide kann er auch etwas anderes sein, etwa ein Enum wie im Korpus ([[ENUM-02]]); vor der ersten Nachricht aus `show` liest `control` ihn ([[PORT-29]]):

```fuga clean value=(Ruhe),(Ruhe),(Ruhe)
(defenum Modus (Ruhe) (Sturm))
(Control modus :default (Ruhe))
(control modus)
```

```python
def numbers_of(node, facts):
    """The values of :default, the bounds and :slew of a control, None for what is not written, where the checker
    computes them: no finding of the types in the declaration and nothing that stops (option_stops)."""
    key = ('numbers', node.path)
    if key not in facts.notes:
        facts.notes[key] = computed_options(node, facts)
    return facts.notes[key]


def computed_options(declaration, program):
    node, facts = by_itself(declaration, program)
    pairs = read_parts(node, 1)[1]
    default, bounds, slew = (option(pairs, word) for word in OPTIONS[:3])
    t, places, lines = typing(facts), environment_places(facts), {n.line for n in inside(node)}
    parts = [x for x in (default, slew) + bounds_of(bounds) if x is not None]
    if (default is None or bounds is None and slew is None or any(line in lines for code, line in t.found) or stops_in(lines, facts)
            or incomplete(node, facts) or any(found_in(x, places, facts) for x in parts)):
        return None
    typ = final_type(default, t)
    if typ not in (INT, FLOAT) or slew is not None and typ != FLOAT:
        leave_open(program, 'library', f'der :default des Control in Zeile {declaration.line} ist keine Zahl, die :range oder :slew kennt')
        return None
    run = Run({}, {}, types=types_of(tuple(facts.top)))
    value = lambda x: None if x is None else evaluate(x, defined_env(facts.top), run)
    return (value(default),) + tuple(value(b) for b in bounds_of(bounds) or (None, None)) + (value(slew),)


def by_itself(node, facts):
    """The declaration beside the definitions alone and on lines of its own: what else is wrong in the program or stops
    the checker there does not matter, not even in the same line (FIND-02)."""
    trees = [t for t in facts.top if is_call(t) and t.items[0].text in DEFINITIONS] + [mirrored(node)]
    trees = tuple(placed(t, (k,)) for k, t in enumerate(trees))
    return trees[-1], gather(trees)


def mirrored(node):
    """The same tree on lines no other has, below zero."""
    if isinstance(node, Atom):
        return Atom(node.text, -node.line)
    return Seq(node.open, tuple(mirrored(item) for item in node.items), -node.line)


def stops_in(lines, facts):
    """Whether the checker stops in one of the lines: a stop in an expression ends with its line."""
    return any(stop.endswith(f' in Zeile {line}') for stop in facts.undetermined for line in lines)
```

Eine Angabe, die falsch geschrieben ist, rechnet das Modell nicht aus; der Befund steht an ihr:

```fuga finding=E-FORM-02@1
(Control w :default 0.25 :range [0 1] :slew (if 0.2 1))
```

```fuga finding=E-FORM-03@1
(Control w :default 0.25 :range [0 1] :slew (prev))
```

```fuga finding=E-FORM-03@1
(Control w :default 0.25 :range [0 (every 1)])
```

Ob eine Deklaration für sich stimmt, hängt nicht davon ab, was neben ihr steht, auch nicht in derselben Zeile ([[FIND-02]]):

```fuga finding=E-QUELLE-01@1 open=library
(punkte 1) (Control hell :default 1.5 :range [0 1])
```

```fuga finding=E-TYP-09@1,E-QUELLE-01@1
(+ 1 true) (Control hell :default 1.5 :range [0 1])
```

```fuga finding=E-TYP-09@1,E-QUELLE-01@1
(defop f [] -> Int true) (Control hell :default 1.5 :range [0 1])
```

Was sie aufruft, rechnet das Modell mit:

```fuga finding=E-QUELLE-01@2
(defop f [] -> Float 1.5)
(Control hell :default (f) :range [0.0 1.0])
```

![[SRC-09]]

![[SRC-10]]

![[SRC-25]]

![[NR-134]]

Bis zur Antwort hat für den Prüfer jeden Typ, was ein Leser von einem Control ohne `:default` liest ([[NR-134]]). Damit das Modell an der Frage anhält, wo sie etwas ändert, liest der Prüfer ein solches Programm ein zweites Mal, und dabei geben alle Leser eines solchen Controls ihm zusammen einen Typ. Kommt beim zweiten Mal ein Befund oder ein Halt dazu, fällt ein Befund weg oder ist eine Zahl ohne Punkt nur einmal ein `Float`, hängt an der Antwort, was das Programm gibt.

```python
def typed_together(facts):
    """Does what the checker says depend on the type of a Control without a :default (NR-134)? It types the program a
    second time, where the readers of such a Control give it one type together: a finding more or less, a stop more,
    or a number literal of another type, and the model stops."""
    bare = {n.path for n in facts.notes.get('controls', []) if option(read_parts(n, 1)[1], ':default') is None}
    if not bare:
        return
    first = typing(facts)
    second = typed_again(first, {'open-controls': bare})
    kinds = {n.path: resolved(v) for n, v in second.literals}
    differs = ([f'{code} in Zeile {line}' for code, line in first.found.keys() ^ second.found.keys() if code != 'E-TYP-01' or (code, line) in first.found]
               + [f'{n.text} in Zeile {n.line}' for n, v in first.literals if (resolved(v) == FLOAT) != (kinds[n.path] == FLOAT)]
               + [stop for stop in second.facts.undetermined if stop not in facts.undetermined])
    if differs:
        leave_open(facts, 'NR-134', f'an dem Typ eines Controls ohne :default hängt: {min(differs)}')


AFTER.append(typed_together)
```

Wo beide Male dasselbe herauskommt, ist das Programm bestimmt:

```fuga clean value=[1|2],[1|2]
(Control c)
[(control c :init 1) 2]
```

```fuga clean value=true,true
(Control c)
(control c :init true)
```

```fuga clean open=NR-134
(Control c)
[(control c :init 1.0) 2]
```

Fehlt an einem Leser ein Teil des Typs, ist das heute `E-TYP-01`; nennt ihn ein anderer Leser, hinge an der Antwort, ob der Befund bleibt, und das Modell nennt beides. Ebenso hängt an ihr, ob einem `match` ein Fall fehlt ([[MATCH-06]]):

```fuga finding=E-TYP-01@2
(Control c)
(count (control c :init []))
```

```pycon
>>> facts = gather(read('(Control c)\n(let [a (control c :init []) b (control c :init [1])] 1)'))
>>> [code for code, line in typing(facts).found], [stop.split(':')[0] for stop in facts.undetermined]
(['E-TYP-01'], ['NR-134'])
```

```fuga clean open=NR-134
(defenum Tor (Auf) (Zu))
(Control c)
(match (control c :init (Auf))
  ((Auf) 1))
```

![[SRC-11]]

![[SRC-12]]

![[SRC-13]]

![[SRC-14]]

![[SRC-15]]

![[SRC-16]]

![[SRC-17]]

![[SRC-18]]

Was `show` in einem Tick von einem Control sendet, rechnet `control_value` aus dem Fader, dem `:default`, `:range` und `:slew`; `show_sends` sendet es, wenn es sich gegen das vorige ändert ([[PORT-24]]). Den `:default` und die Angaben rechnet das Modell einmal im Lauf, denn sie lesen nichts ([[PORT-37]] bis [[PORT-39]]). Ein Fader, der einen Wert eines anderen Typs hat als der `:default` ([[SRC-25]]), hält an wie ein gesendeter Wert ([[PORT-17]]).

```python
def of_control(islands, default, value, start):
    """Has the value the type of the control, that of its :default (SRC-25)? Where the model does not know the values
    of the type (PORT-17), it compares their kinds."""
    known = holds(value, read(types_of(islands.trees)[default.path])[0], program_types(islands.trees))
    return type(value) is type(start) if known is None else known


def control_value(islands, declared, k):
    """The value show computes of a control in its tick k; None where it sends nothing (SRC-09)."""
    name, pairs = declared.items[1].text, read_parts(declared, 1)[1]
    default, bounds, slew = (option(pairs, word) for word in OPTIONS[:3])
    turn = turn_of(islands, 'show', k, ())
    start = None if default is None else once(islands, default, turn)
    f = fader_of(islands, name, k, start)
    if f is None:
        return None
    if start is not None and not of_control(islands, default, f, start):
        not_modelled('signatures', f'der Fader von {name} steht auf {show_value(f)}, der :default ist {show_value(start)}')
    if bounds is None:
        return f
    lo, hi = (once(islands, b, turn) for b in bounds_of(bounds))
    f = clamped(f, lo, hi)
    if slew is None:
        return f
    return slewed(slew_from(islands, name, start), f, step_of(lo, hi, once(islands, slew, turn)))


def show_sends(islands, k):
    """What show sends in tick k (PORT-24): each control whose value changes, in the order of the declarations; then
    what the script lets it send in this tick, in the order of its lines: an event of a trigger (SRC-19), a value for
    an input without :from (SRC-08)."""
    sent = []
    for declared in islands.controls:
        name = declared.items[1].text
        value = control_value(islands, declared, k)
        if not same_value(islands.shown.get(name), value):
            sent.append((name, value))
        islands.shown[name] = value
    for line in islands.script:
        if line.k == k and line.kind in ('trigger', 'island'):
            sent.append((line.port, UNIT if line.kind == 'trigger' else line.value))
    return sent


def same_value(before, value):
    return show_value(before) == show_value(value)


SHOW_SENDS.append(show_sends)
```

Nach einem Swap geht `:slew` von dem aus, was `show` zuletzt von dem Control gesendet hat:

![[SRC-24]]

![[NR-99]]

Dass `show` ein Control nur sendet, wenn sich sein Wert ändert, ändert nicht, was ein Leser liest: Mit `:latest` liest er die letzte Nachricht, und `:read :all` gibt es an einem Control nicht ([[PORT-41]]; [[ADR-0091]], T3).

Sehen lässt es sich nur an dem, was `show` sendet: das Control in seinem ersten Tick, danach erst wieder, wenn der Fader es bewegt, hier in Tick 2 ([[PORT-24]]):

```pycon
>>> islands = islands_of(read('(Control c :default 0.5) (control c)'), {'c': {2: 0.75}})
>>> [show_sends(islands, k) for k in range(4)]
[[('c', 0.5)], [], [('c', 0.75)], []]
```

## Trigger

Ein Trigger ist eine Deklaration `(Trigger name)` auf oberster Ebene; eine mit Angaben kennt das Modell nicht (Kasten `library`).

```python
@scanner('Trigger')
def scan_trigger(node, scope, owner, facts):
    if len(node.items) != 2 or not is_name(node.items[1]) or len(node.path) != 1:
        leave_open(facts, 'library', f'Trigger in Zeile {node.line}')
        return
    facts.note('triggers', node)
```

```fuga open=library
(Trigger leeren :key "L")
```

`(fired? t)` liest die Events eines Triggers; was es nicht so geschrieben findet, sagt die Signatur von `fired?`, und die kennt das Modell nicht (Kasten `signatures` in [[20-expressions]]). Liest es, gehört es zu dem, was ein Tick liest ([[PORT-22]], [[ISLAND-34]]), und im Körper eines `every-when` ist es ein Fehler ([[EVERY-11]]).

```python
@scanner('fired?')
def scan_fired(node, scope, owner, facts):
    if len(node.items) != 2 or not is_name(node.items[1]):
        return unread(node, scope, facts, 'signatures', f'Zeile {node.line}: fired? ist nicht als (fired? t) geschrieben')
    facts.note('fired-reads', node)


@typer('fired?')
def type_fired(node, t):
    return BOOL
```

```fuga open=signatures
(Trigger leeren)
(fired? leeren 2)
```

![[SRC-19]]

![[SRC-23]]

![[NR-69]]

![[SRC-20]]

![[SRC-21]]

![[SRC-22]]

## Das Drehbuch eines Beispiels

Wie ein Beispiel ein Drehbuch schreibt, sagt [[ADR-0091]] (T1); für Fuga ist jede Zeile ein Kommentar. Eine Zeile beginnt mit `;; @ k`; `k` zählt die Ticks von `show` ([[PORT-27]]) und wächst von Zeile zu Zeile oder bleibt gleich. Was danach steht, sagt das erste Wort:

| Zeile | heißt |
| --- | --- |
| `;; @ k g n v` | das Gerät `g` liefert `v` an seinem Ausgang `n` |
| `;; @ k i p v` | `show` schickt `v` an den Eingang `p` der Island `i`, der kein `:from` hat |
| `;; @ k c v` | der Fader des Controls `c` steht ab Tick `k` auf `v` |
| `;; @ k t` | der Trigger `t` löst in Tick `k` aus |

`v` ist ein Ausdruck in Fuga, umgebungsfrei wie ein `:init` ([[PORT-22]]), mit den Definitionen des Programms; das Modell rechnet ihn, wenn der Lauf beginnt. Zeilen mit demselben `k` gelten in der Folge, in der sie stehen. Eine Zeile, die mit `;; @` beginnt und nicht so geschrieben ist, ein Wort, das kein Gerät, keine Island, kein Control und kein Trigger des Programms ist, ein Ausgang, den das Gerät nicht hat, ein Eingang, den die Island nicht hat, ein Wert, der nicht genau ein Ausdruck ist, und ein Drehbuch in einem Block mit Trennzeilen ([[ADR-0076]]) lehnt das Werkzeug ab, wie die Trennzeilen eine falsch geschriebene ablehnen. Was die Show mit `Send` an einen Eingang mit `:from` schickt, prüft das Paket der Show-Engine (P2 in [[ADR-0090]]); dort hält der Lauf am Kasten `show-engine` in [[63-transitions]] an.

```python
SCRIPT = ';; @'


@dataclass
class ScriptLine:
    k: int                # the tick of show
    line: int             # the line of the block
    kind: str             # 'device', 'island', 'control' or 'trigger'
    word: str             # the device, the island, the control or the trigger
    port: object          # the output of the device, (island, input), the control or the trigger
    written: object       # the value as a tree; None at a trigger
    value: object = None  # what the run computed of it


def script_words(trees):
    """What a word of a line names: each device, island, control and trigger of the program by its name."""
    words = {}
    for t in trees:
        if is_call(t) and len(t.items) > 1 and is_name(t.items[1]):
            kind = 'device' if t.items[0].text in DEVICES else {'defisland': 'island', 'Control': 'control', 'Trigger': 'trigger'}.get(t.items[0].text)
            if kind is not None:
                words.setdefault(t.items[1].text, (kind, t))
    return words


def written_script(text, trees):
    """The lines of the script a block writes, in their order; ValueError where one is not written as T1 says."""
    lines = [(n, line) for n, line in enumerate(text.split('\n'), 1) if line.split()[:2] == SCRIPT.split()]
    if lines and len(versions(text)) > 1:
        raise ValueError(f'Zeile {lines[0][0]}: ein Drehbuch steht nicht in einem Block mit Trennzeilen')
    words, out = script_words(trees), []
    for n, line in lines:
        out.append(script_line(n, line, words, out[-1].k if out else 0))
    return out


def script_line(n, line, words, before):
    parts = line.split(None, 3)[2:]
    wrong = ValueError(f'Zeile {n}: {line.strip()} ist keine Zeile ;; @ k des Drehbuchs')
    if len(parts) < 2 or not parts[0].isdecimal() or not parts[0].isascii() or int(parts[0]) < before:
        raise wrong
    k, (word, _, rest) = int(parts[0]), parts[1].strip().partition(' ')
    if word not in words:
        raise ValueError(f'Zeile {n}: {word} ist kein Gerät, keine Island, kein Control und kein Trigger des Programms')
    kind, tree = words[word]
    if kind == 'trigger':
        if rest.strip():
            raise wrong
        return ScriptLine(k, n, kind, word, word, None)
    port = None
    if kind in ('device', 'island'):
        port, _, rest = rest.strip().partition(' ')
        head = island_head(tree) if kind == 'island' else None
        inputs = entries(head, ':in') if head is not None else None    # an island not written so has E-FORM-03 (FORM-01)
        names = DEVICES[tree.items[0].text] if kind == 'device' else None if inputs is None else [e.name.text for e in inputs]
        if names is not None and port not in names:
            raise ValueError(f'Zeile {n}: {word} hat keinen ' + ('Ausgang ' if kind == 'device' else 'Eingang ') + port)
    try:
        written = read('\n' * (n - 1) + rest)
    except ReadError:
        raise wrong from None
    if len(written) != 1:
        raise wrong
    return ScriptLine(k, n, kind, word, (word, port) if kind == 'island' else port if kind == 'device' else word, written[0])
```

```pycon
>>> [(l.k, l.kind, l.port) for l in written_script('(Control c :default 0.0)\n;; @ 1 c 0.5\n;; @ 1 c 1.0', read('(Control c :default 0.0)'))]
[(1, 'control', 'c'), (1, 'control', 'c')]
>>> [l.written.text for l in written_script('(Control c :default "rot")\n;; @ 1 c "grün"', read('(Control c :default "rot")'))]
['"grün"']
>>> written_script('1\n;; @ 1 nirgends 1.0', read('1'))
Traceback (most recent call last):
    ...
ValueError: Zeile 2: nirgends ist kein Gerät, keine Island, kein Control und kein Trigger des Programms
>>> written_script('(Control c :default 0.0)\n;; @ 2 c 0.5\n;; @ 1 c 1.0', read('(Control c :default 0.0)'))
Traceback (most recent call last):
    ...
ValueError: Zeile 3: ;; @ 1 c 1.0 ist keine Zeile ;; @ k des Drehbuchs
>>> written_script('(Control c :default 0.0)\n;; @ 1 c 0.5 0.6', read('(Control c :default 0.0)'))
Traceback (most recent call last):
    ...
ValueError: Zeile 2: ;; @ 1 c 0.5 0.6 ist keine Zeile ;; @ k des Drehbuchs
>>> written_script('(Control c :default 0.0)\n;; @ 1 c (+ 1.0', read('(Control c :default 0.0)'))
Traceback (most recent call last):
    ...
ValueError: Zeile 2: ;; @ 1 c (+ 1.0 ist keine Zeile ;; @ k des Drehbuchs
>>> written_script('(Trigger t)\n;; @ 1 t 1', read('(Trigger t)'))
Traceback (most recent call last):
    ...
ValueError: Zeile 2: ;; @ 1 t 1 ist keine Zeile ;; @ k des Drehbuchs
>>> written_script('(Pen stift)\n;; @ 1 stift tinte 1', read('(Pen stift)'))
Traceback (most recent call last):
    ...
ValueError: Zeile 2: stift hat keinen Ausgang tinte
>>> written_script('(defisland w :tick 60 :in [(x Int :init 0)] x)\n;; @ 1 w y 1', read('(defisland w :tick 60 :in [(x Int :init 0)] x)'))
Traceback (most recent call last):
    ...
ValueError: Zeile 2: w hat keinen Eingang y
>>> written_script('(Control c :default 0.0)\n(control c)\n;; === swap 2\n(control c)\n;; @ 1 c 0.5', ())
Traceback (most recent call last):
    ...
ValueError: Zeile 5: ein Drehbuch steht nicht in einem Block mit Trennzeilen
```

Ist der Kopf der Island nicht so geschrieben, wie [[60-islands]] ihn liest, prüft die Zeile ihren Eingang nicht; den Fehler meldet der Prüfer an der Island (`E-FORM-03`, [[FORM-01]]):

```fuga finding=E-FORM-03@2
(defisland a :tick 60 :out [(x Int :init 0)] (send 1 -> x))
(defisland b :tick 60 :in [(x Int :from )a] x)
;; @ 1 b x 5
```

Wenn ein Lauf beginnt, rechnet das Modell die Werte des Drehbuchs: Ein Fader steht ab Tick `k` auf seinem Wert, und was `show` an einen Eingang schickt oder ein Trigger auslöst, sendet `show` in ihrem Tick `k` (`show_sends`). Was `faders=` an `island_values` sagt, gilt wie eine Zeile für einen Fader ([[61-ports]]); was dort steht, liest das Modell wie ein Literal ([[NUM-10]]). Ein Wert hat den Typ des Ports, an den er geht, wie ein gesendeter Wert ([[PORT-17]]); was das Drehbuch schreibt, sieht der Prüfer der Typen nicht, und wo es nicht passt, hält das Modell an, wenn der Lauf beginnt.

Was ein Gerät liefert, kann das Modell noch nicht zustellen: Der einzige Ausgang, den es kennt, ist `pen` vom Typ `(Events PenEvent)`, und Werte dieses Typs kennt das Modell erst mit den Typen von [[SRC-04]]; ein Port hält nur Werte der Typen, die das Modell kennt ([[PORT-17]]). Am Port eines Geräts zählen dabei die Typen der Bibliothek, nicht die des Programms, auch wo das Programm einen Typ gleichen Namens definiert ([[MOD-04]]). An einer Zeile für ein Gerät hält der Lauf darum an ([[SRC-06]]).

```python
def begin_script(islands, text):
    """The script of the block, its values computed, when the islands of a run begin; the faders it moves added to
    those faders= names."""
    faders = {c: {j: number_of(read(repr(v))[0]) for j, v in moves.items()} for c, moves in islands.faders.items()}
    script = written_script(text, islands.trees) if text is not None else []
    own = set(checked(tuple(islands.trees) + (behind(islands.trees, read('0')[0]),))[0].undetermined) if script else set()
    for line in script:
        if line.kind != 'trigger':
            line.value = script_value(islands, line, own)
        if line.kind == 'control':
            faders.setdefault(line.word, {})[line.k] = line.value
        elif line.kind == 'device':                       # no device value the model can hold yet (SRC-04, PORT-17); the
            of_port(islands.heads.outside[(line.word, line.port)], line.value, f'Zeile {line.line}: {line.word} liefert', ())   # types of the library, not the program's (MOD-04)
        elif line.kind == 'island':
            entry = next(e for e in entries(islands.heads[line.word], ':in') if e.name.text == line.port[1])
            if entry.get(':from') is not None:
                not_modelled('show-engine', f'Zeile {line.line}: Send an den Eingang {line.port[1]} mit :from')
            line.value = of_port(entry, line.value, f'show schickt an {line.port[1]}', islands.trees)
    islands.faders, islands.script = faders, script


def script_value(islands, line, own):
    """The value of a line, checked as an expression of the program and computed like an :init (PORT-22): what reads,
    has state or acts, also in the body of an operator it calls, and what has a finding is no value of a script; what
    the checker leaves open in it, beyond what it leaves open in the program with a number in its place (own), stops there."""
    written = behind(islands.trees, line.written)
    (facts, findings), value = checked(tuple(islands.trees) + (written,)), written.items[1]
    if found_in(value, environment_places(facts), facts):
        raise ValueError(f'Zeile {line.line}: {text_of(value)} liest, hat Zustand oder wirkt und ist kein Wert des Drehbuchs')
    for f in findings:
        if f.line == line.line:                           # the line of a script is a comment of the program
            raise ValueError(f'Zeile {line.line}: {text_of(value)} hat den Befund {f.code} und ist kein Wert des Drehbuchs')
    for open_ in facts.undetermined:
        if open_ not in own:
            box, _, what = open_.partition(': ')
            not_modelled(box, what)
    trees = tuple(islands.trees) + (written,)          # the types tell [7], a list, from (list Int), a type (COLL-05)
    return evaluate(value, defined_env(islands.trees), Run({}, {}, types=types_of(trees), island=turn_of(islands, 'show', line.k, ())))


def behind(trees, value):
    """The value as one more expression after the program."""
    return placed(Seq('(', (Atom('do', value.line), value), value.line), (len(trees),))


def checked(trees):
    """The facts of the trees and the findings of every rule, as check in 90-program has them."""
    facts = gather(trees)
    return facts, [f for rule in RULES.values() for f in rule(facts)]


BEGUN.append(begin_script)
```

Der Prüfer liest einen Wert wie einen Ausdruck des Programms in der Zeile des Drehbuchs. Was liest, Zustand hat oder wirkt, auch im Körper eines Operators, den der Wert aufruft, und was einen Befund hat, ist kein Wert des Drehbuchs, und das Werkzeug lehnt die Zeile ab; was der Prüfer an ihm offen lässt, hält den Lauf an. Rechnet der Wert nur, gilt er, auch mit Formen und Operatoren des Programms:

```pycon
>>> island_values('(defop doppelt [(x Float)] -> Float (* 2.0 x))\n(Control c :default 0.0)\n(control c)\n;; @ 1 c (let [h 0.125] (doppelt h))', 'main', 2)
[0.0, 0.25]
```

Eine Liste mit einem Element ist eine Liste wie in einem Ausdruck des Programms ([[COLL-05]]), kein Typ:

```fuga clean value=0,1,1
(Control leute :default (list Int))
(count (control leute))
;; @ 1 leute [7]
```


```pycon
>>> island_values('(Control c :default 0.0)\n(control c)\n;; @ 1 c (control c)', 'main', 2)
Traceback (most recent call last):
    ...
ValueError: Zeile 3: (control c) liest, hat Zustand oder wirkt und ist kein Wert des Drehbuchs
>>> island_values('(defop zaehle [] -> Float (+ (prev z 0.0) 1.0))\n(Control c :default 0.0)\n(control c)\n;; @ 1 c (zaehle)', 'main', 2)
Traceback (most recent call last):
    ...
ValueError: Zeile 4: (zaehle) liest, hat Zustand oder wirkt und ist kein Wert des Drehbuchs
>>> island_values('(Control c :default 0.0)\n(control c)\n;; @ 1 c (+ 1.0 true)', 'main', 2)
Traceback (most recent call last):
    ...
ValueError: Zeile 3: (+ 1.0 true) hat den Befund E-TYP-09 und ist kein Wert des Drehbuchs
>>> island_values('(Control c :default 0.0)\n(control c)\n;; @ 1 c (smooth 1.0)', 'main', 2)
Traceback (most recent call last):
    ...
NotModelled: library: Operator smooth in Zeile 3
```

Was der Prüfer im Programm selbst offen lässt, hält an keinem Wert des Drehbuchs an; den Lauf hält es erst an, wo er es erreicht:

```pycon
>>> island_values('(defop f [] -> Float (smooth 1.0))\n(Control c :default 0.0)\n(control c)\n;; @ 1 c 0.5', 'main', 2)
[0.0, 0.5]
```

Einen Wert, der nicht endlich ist, gibt das Drehbuch nicht (Z7 in [[ADR-0090]]): Wo ein Literal zu Unendlich gerundet wird ([[NUM-10]]) oder eine Rechnung keinen endlichen Wert gibt, hält das Modell an (Kasten `non-finite` in [[20-expressions]]):

```pycon
>>> island_values('(Control c :default 0.0)\n(control c)\n;; @ 1 c 340282356779733661637539395458142568448.0', 'main', 2)
Traceback (most recent call last):
    ...
NotModelled: non-finite: das Literal 340282356779733661637539395458142568448.0 wird zu Unendlich gerundet
>>> island_values('(Control c :default 0.0)\n(control c)\n;; @ 1 c (/ 1.0 0.0)', 'main', 2)
Traceback (most recent call last):
    ...
NotModelled: non-finite: / mit 1.0 und 0.0
```

Ein Fader, der einen Wert eines anderen Typs hat als der `:default`, hält an, auch wo sich der Typ erst in einem `Option` unterscheidet:

```fuga open=signatures
(Control c :default 0.5)
(control c)
;; @ 1 c 1
```

```fuga open=signatures
(Control c :default (Some 0.5))
(or-else (control c) 0.0)
;; @ 1 c (Some 1)
```

Wo das Modell die Werte eines Typs nicht kennt ([[PORT-17]]), hier `Keyword`, zählt ihre Art:

```fuga value=:rot,:rot,:blau
(Control c :default :rot)
(control c)
;; @ 2 c :blau
```

Ein Eingang mit `:from` bekommt nichts aus dem Drehbuch:

```fuga open=show-engine
(defisland a :tick 60 :out [(x Int :init 0)] (send 1 -> x))
(defisland b :tick 60 :in [(x Int :from a)] x)
;; @ 1 b x 5
```
