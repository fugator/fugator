---
type: chapter
title: "Ports, Controls und der Lauf der Islands"
status: draft
date: 2026-12-11
needs:
  - "[[56-records]]"
  - "[[60-islands]]"
---
# Ports, Controls und der Lauf der Islands

Eine Island liest über Ports, was andere Islands senden, und sendet an ihre eigenen Ausgänge (kern 7 Nr. 7 und 8). Ein Control liest jede Island aus der eingebauten Island `show`. Dieses Kapitel bringt die Regeln des Pakets Islands zu Ports und Controls ([[ADR-0056]]) und rechnet die Islands eines Programms nebeneinander: Jede rechnet ihre Ticks in ihrem Takt ([[60-islands]]), jeder Tick liest, was ihm zugestellt ist, und was er sendet, geht ab, wenn er fertig ist. So rechnet das Modell auch `main`, und den Wert von `main` gibt es als Wert des Programms aus ([[TICK-01]]).

## Einträge im Kopf

Was der Prüfer an den Einträgen unter `:in` und `:out` aufschreibt, steht in [[60-islands]].

![[PORT-01]]

![[PORT-02]]

![[PORT-21]]

## Lesen

`(port q n angaben…)` liest den Ausgang `n` der Island `q`, `(control c angaben…)` das Control `c`. Danach stehen Paare aus einem Schlüsselwort und seinem Wert. Der Prüfer liest das `:init` eines Lesers dort, wo der Leser steht; `q`, `n` und `c` sind keine Namen, die ein `let` bindet, sondern nennen eine Island, ihren Ausgang und eine Deklaration.

```python
def read_parts(node, count):
    """The names and the pairs of a read, (port q n pairs…) with count 2 and (control c pairs…) with count 1;
    None if it is not written so."""
    names, rest = node.items[1:1 + count], node.items[1 + count:]
    if len(names) < count or not all(is_name(n) for n in names) or len(rest) % 2 or not all(is_keyword(k) for k in rest[0::2]):
        return None
    return names, tuple(zip(rest[0::2], rest[1::2]))


def option(pairs, word):
    return next((value for key, value in pairs if key.text == word), None)


def scan_read(node, scope, owner, facts, count, key):
    parts = read_parts(node, count)
    if parts is None:
        leave_open(facts, 'signatures', f'Zeile {node.line}: das Lesen ist nicht als (port q n angaben…) oder (control c angaben…) geschrieben')
        return
    facts.note(key, node)
    if option(parts[1], ':init') is not None:
        scan(option(parts[1], ':init'), scope, owner, facts)


@scanner('port')
def scan_port(node, scope, owner, facts):
    scan_read(node, scope, owner, facts, 2, 'port-reads')


@scanner('control')
def scan_control(node, scope, owner, facts):
    scan_read(node, scope, owner, facts, 1, 'control-reads')


@typer('port', 'control')
def type_read(node, t):
    """A reader of an output of an island of the program: what it reads and its :init have the type of the port
    (PORT-17). Of main, show, a Control (control_type), a trigger and a device it reads any type (box signatures in
    20-expressions), or events of any type, and its :init is typed like any expression."""
    parts = read_parts(node, 2 if node.items[0].text == 'port' else 1)
    if parts is None:
        return ANY
    entry = island_output(parts[0], t) if node.items[0].text == 'port' else None
    init = option(parts[1], ':init')
    if entry is None:
        if init is not None:
            type_of(init, t)
        if len(parts[0]) == 2 and events_read(node, heads_of(t)):
            return SOME_EVENTS
        return control_type(parts[0][-1].text, t) if parts[0][0].text == 'show' or len(parts[0]) == 1 else ANY
    if init is not None:
        init_type(entry, init, init.line, f'das :init am Leser von {entry.name.text}', t)
    return read_type(entry, parts[1], t)
```

Welchen Typ hat, was ein Leser von einem Control liest? Das fragt [[NR-137]], und bis zur Antwort hat es für den Prüfer jeden Typ. Damit das Modell an der Frage anhält, wo sie etwas ändert, liest der Prüfer ein Programm mit einem `:default` zweimal: einmal so, und einmal hat, was ein Leser liest, den Typ des `:default`, wie er für sich steht. Kommt beim zweiten Mal ein Befund oder ein Halt dazu, fällt ein Befund weg oder hat eine Zahl ohne Punkt einen anderen Typ, hängt an der Antwort, was das Programm gibt.

```python
from dataclasses import replace


def control_type(name, t):
    """The type of what a reader of this Control reads: any type, and in the second typing (typed_controls) that of its
    :default, where it has one."""
    return t.facts.notes.get('control-types', {}).get(name, ANY)


def typed_controls(facts):
    """Does what the checker says depend on the type of what a reader of a Control reads (NR-137)? It types the program
    a second time with the type of each :default, which the declaration alone fixes: a finding more or less, a stop
    more, or a number literal of another type, and the model stops."""
    defaults = {n.items[1].text: option(read_parts(n, 1)[1], ':default') for n in facts.notes.get('controls', [])}
    if not any(defaults.values()):
        return
    again = replace(facts, notes={k: list(v) if isinstance(v, list) else v for k, v in facts.notes.items()}, undetermined=[])
    first = typing(facts)
    again.notes['control-types'] = {name: final_type(d, first) for name, d in defaults.items() if d is not None}
    second = typing(again)
    kinds = {n.path: resolved(v) for n, v in second.literals}
    differs = ([f'{code} in Zeile {line}' for code, line in first.found.keys() ^ second.found.keys()]
               + [f'{n.text} in Zeile {n.line}' for n, v in first.literals if resolved(v) != kinds[n.path]]
               + [stop for stop in again.undetermined if stop not in facts.undetermined])
    if differs:
        leave_open(facts, 'NR-137', f'an dem Typ dessen, was ein Leser eines Controls liest, hängt: {min(differs)}')


AFTER.append(typed_controls)
```

Liest ein Leser einen Ausgang einer Island des Programms, haben, was er liest, und sein `:init` den Typ des Ports ([[PORT-17]]). Sonst liest der Prüfer der Typen das `:init` eines Lesers wie jeden Ausdruck, auch an einem `control`; ein Name, den dort nichts bindet, hält an `library`. Ein Control, das das Programm nicht deklariert, wäre `E-PORT-03` ([[PORT-18]]):

```fuga clean open=library
(Control hue)
(control hue :init (prev zz 0.0))
```

Steht ein Leser nicht so da, sagt die Signatur von `port`, was gilt, und die kennt das Modell nicht (Kasten `signatures` in [[20-expressions]]):

```fuga open=signatures
(port a)
```

Ein Leser mit zwei Angaben; vor der ersten Nachricht liest er sein `:init`:

```fuga clean value=7,1,1
(defisland a :tick 30 :out [(n Int)] (send 1 -> n))
(port a n :read :latest :init 7)
```

Das `:init` liest der Prüfer, wo der Leser steht, hier im Wert des Namens, an den das `let` den Leser bindet. Das ist ein Kreis ohne `prev` ([[CYCLE-01]]):

```fuga finding=E-KAUSAL-01@2
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(let [v (port a n :init v)]
  v)
```

Von einer Deklaration `(Control name angaben…)` liest das Modell den Namen, `:default` ([[PORT-29]]) und die Angaben `:range`, `:slew` und `:owner` ([[72-sources]]); die Ausdrücke hinter `:default`, `:range` und `:slew` liest der Prüfer auf oberster Ebene. Liest einer, hat er Zustand oder wirkt er, meldet der Prüfer `E-FREI-01`, denn der Host wertet sie außerhalb eines Ticks aus ([[PORT-37]] bis [[PORT-39]]).

```python
@scanner('Control')
def scan_control_declaration(node, scope, owner, facts):
    parts = read_parts(node, 1)
    if parts is None or len(node.path) != 1:
        leave_open(facts, 'library', f'Control in Zeile {node.line}')
        return
    facts.note('controls', node)
    for word in (':default', ':range', ':slew'):
        if option(parts[1], word) is not None:
            scan(option(parts[1], word), scope, owner, facts)
```

Eine Deklaration, die nicht so dasteht oder nicht auf oberster Ebene steht, kennt das Modell nicht (Kasten `library`):

```fuga open=library
(Control c :default)
```

Wo das Modell anhält, weil es eine Quelle, eine Angabe oder einen Typ nicht kennt, legt es fest, wenn der Gang fertig ist: Eine Quelle, die weder eine Island des Programms noch `show`, ein Gerät, das das Modell kennt, oder ein Trigger ist ([[72-sources]]), und `:to` und `:on` halten am Kasten `sources` unten; eine Island, die falsch geschrieben ist, ist eine Island des Programms, und der Prüfer meldet sie ([[ISLAND-14]], [[PORT-01]]), `:read :interpolated` am Kasten `library` in [[20-expressions]]. Was das Modell von einer Deklaration `Control` nicht kennt, sagt [[72-sources]]. Eine Angabe, die zweimal steht, eine, die ein Leser nicht kennt, eine Lese-Art, die es nicht gibt, und ein `:offset`, das keine Zahl ist, sagt die Signatur von `port`, und die kennt das Modell nicht (Kasten `signatures` in [[20-expressions]]). `:read :all` an einem Control meldet die Signatur auch ([[PORT-41]]).

```python
READS = (':read', ':init', ':offset')


def twice(pairs):
    words = [key.text for key, value in pairs]
    return next((w for w in words if words.count(w) > 1), None)


def how_read(pairs, facts, what):
    """The way of reading after :read; where the model stops: :interpolated and every other keyword."""
    how = option(pairs, ':read')
    if how is None or (is_keyword(how) and how.text in (':latest', ':all')):
        return
    if is_keyword(how) and how.text == ':interpolated':
        leave_open(facts, 'library', f':read :interpolated an {what}')
    else:
        leave_open(facts, 'signatures', f':read {text_of(how)} an {what}')


def options_known(pairs, known, facts, what):
    word = twice(pairs) or next((key.text for key, value in pairs if key.text not in known), None)
    if word is not None:
        leave_open(facts, 'signatures', f'{word} an {what}')
    offset = option(pairs, ':offset')
    if offset is not None and not is_number(offset):
        leave_open(facts, 'signatures', f':offset {text_of(offset)} an {what}')
    how_read(pairs, facts, what)


def known_source(heads, name, written):
    """A source the model knows: an island of the program, main, show, a device or a trigger (72-sources)."""
    return name in written or name == 'show' or any(q == name for q, n in heads.outside) or name in heads.triggers


def reading_stops(facts):
    heads, written = island_heads(facts.top), written_islands(facts.top) + ['main']    # main has outputs (PORT-32)
    for node in facts.notes.get('islands', []):
        head = island_head(node)
        for side in (':in', ':out'):
            for e in entries(head, side):
                what = f'dem Eintrag {e.name.text} der Island {head.name.text} in Zeile {e.node.line}'
                options_known(e.options, WORDS[side], facts, what)
                source = text_of(e.get(':from')) if e.get(':from') is not None else None
                if e.get(':to') is not None or e.get(':on') is not None or (side == ':in' and source is not None and not known_source(heads, source, written)):
                    leave_open(facts, 'sources', what)
                elif side == ':in' and source == 'show':
                    all_from_show(e.options, facts, what, heads.outside.get(('show', e.name.text)))
    for node in facts.notes.get('port-reads', []):
        (q, n), pairs = read_parts(node, 2)
        options_known(pairs, READS, facts, f'port in Zeile {node.line}')
        if q.text in heads.triggers:
            continue                            # E-PORT-03 (SRC-23)
        if not known_source(heads, q.text, written):
            leave_open(facts, 'sources', f'(port {q.text} {n.text}) in Zeile {node.line}')
        elif q.text == 'show':
            all_from_show(pairs, facts, f'port in Zeile {node.line}', heads.outside.get(('show', n.text)))
    for node in facts.notes.get('control-reads', []):
        (c,), pairs = read_parts(node, 1)
        if any(key.text not in (':init', ':read') for key, value in pairs) or twice(pairs):
            leave_open(facts, 'library', f'Angaben an control in Zeile {node.line}')
        how_read(pairs, facts, f'control in Zeile {node.line}')
        if all_read(pairs):
            leave_open(facts, 'signatures', f':read :all an control in Zeile {node.line} (PORT-41)')


def all_from_show(pairs, facts, what, entry):
    """:read :all at a control, read as (port show c) or (c Typ :from show): no way to read a control (PORT-41),
    which the signatures report; a trigger gives events anyway."""
    if all_read(pairs) and entry is not None and not is_events(entry):
        leave_open(facts, 'signatures', f':read :all an {what} (PORT-41)')


AFTER.append(reading_stops)
```

Eine Lese-Art, die es nicht gibt, eine Angabe zum zweiten Mal und ein `:offset`, das keine Zahl ist:

```fuga open=signatures
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(port a n :read :manchmal)
```

```fuga open=signatures
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(port a n :read (+ 1 2))
```

```fuga open=signatures
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(port a n :init 1 :init 2)
```

```fuga open=signatures
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defisland klang :tick 48000 :block 256 :out [(m Int :init 0)] (send (count (port takt e :offset viel)) -> m))
```

An `control` kennt das Modell nur `:init` und `:read`:

```fuga open=library
(Control c :default 0.5)
(control c :offset 1)
```

Ein Control, das das Programm nicht deklariert, ist kein Ausgang von `show`, und der Prüfer meldet es ([[PORT-18]], [[PORT-26]]):

```fuga finding=E-PORT-03@1
(control c)
```

Ein Leser liest den Ausgang einer Island. Für die Regeln unten findet der Prüfer zu jedem Leser den Eintrag, den er liest, und zu jedem Namen, was an seiner Stelle steht.

```python
def output_of(heads, island, port):
    """The entry under :out of the island with this name, or None; of main, the output a send of it gives (PORT-32);
    of show and of a device, the output 72-sources gives it."""
    if island == 'main':
        return getattr(heads, 'main', {}).get(port)
    head = heads.get(island)
    if head is None:
        return heads.outside.get((island, port))
    return next((e for e in entries(head, ':out') if e.name.text == port), None)


def input_source(heads, island, e):
    """What an input of this island reads: (sender, port, the entry of what it reads). With :from q the output of q
    named like it; without :from what the show sends to it (SRC-08); with :from a trigger its events (SRC-22)."""
    source = e.get(':from')
    if source is None:
        return 'show', (island, e.name.text), e
    if text_of(source) in heads.triggers:
        return 'show', text_of(source), heads.triggers[text_of(source)]
    return text_of(source), e.name.text, output_of(heads, text_of(source), e.name.text)


def main_outputs(trees, types=None):
    """The outputs of main by name (PORT-32): each target of a send in the expressions of main, also in a fn there, that
    is no island, no declaration and neither show nor system; not one in the body of a defop. Its type is that of
    the first send to it (PORT-34), as the typing gives it to the run; before the run the model does not need it."""
    islands, out = set(written_islands(trees)), {}
    declared = declared_names(trees)
    for node in (n for tree in expressions(trees) for n in inside(tree)):
        if is_call(node) and node.items[0].text == 'send' and len(node.items) == 4 and is_name(node.items[3]):
            target = node.items[3]
            if target.text not in islands | declared | {'show', 'system'}:
                out.setdefault(target.text, Entry(node, target, Atom((types or {}).get(node.items[1].path, '?'), target.line), ()))
    return out


def declared_names(trees):
    """The names the declarations among these trees declare."""
    return {text_of(t.items[1]) for t in trees if is_declaration(t) and len(t.items) > 1}


def with_main(trees, heads):
    heads.main = main_outputs(trees)


HEAD_PARTS.append(with_main)


def tree_at(facts, path):
    node = facts.top[path[0]]
    for k in path[1:]:
        node = node.items[k]
    return node


def inside(node):
    """The node and everything that stands in it."""
    yield node
    for item in getattr(node, 'items', ()):
        yield from inside(item)
```

![[PORT-03]]

![[PORT-04]]

![[PORT-05]]

Events sind eine Sammlung, aber keine Liste ([[48-for-each]]). Die Aggregate wie `count` nehmen sie wie jede Sammlung (kern 5.3, [[COLL-46]]), ebenso `fold` ([[COLL-34]]), und `append` hängt ihre Elemente an eine Liste an ([[COLL-22]]):

```fuga clean value=[5],[5|1|1],[5|1|1]
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(append [5] (port takt e))
```

Was ein Leser als Events liest, hat für den Prüfer den Typ `(Events T)` ([[PORT-17]]). Ob Events auch dort stehen dürfen, wo eine Liste erwartet wird, sagt kein entschiedener Satz; an `first` und an einem Parameter vom Typ `(List Int)` hält das Modell an (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(first (port takt e))
```

```fuga clean open=signatures
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defop f [(xs (List Int))] -> Int
  (count xs))
(let [es (port takt e)]
  (f es))
```

Ebenso, wo die Events in einer Liste stecken:

```fuga clean open=signatures
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defop f [(xs (List (List Int)))] -> Int
  (count xs))
(f [(port takt e)])
```

An jeder anderen Stelle ist es der Typfehler, der dort sonst gilt, etwa in einer Rechnung:

```fuga finding=E-TYP-09@2
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(+ (port takt e) 1)
```

Was sonst mit Events geschieht, sagt das Modell noch nicht, und es hält am selben Kasten an: als Ziel von `append`, das [[COLL-23]] nur für Liste, `Seq` und Pool nennt, auch wo ein `for-each` über Events wieder Events gibt ([[EACH-03]]), in `filter` und `bounded` und als Element einer Liste:

```fuga clean open=signatures
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(append (port takt e) [7])
```

```fuga clean open=signatures
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(append (for-each [x (port takt e)] (+ x 1)) [7])
```

```fuga clean open=signatures
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(filter (port takt e) (fn [x] (< 0 x)))
```

```fuga clean open=signatures
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(bounded (port takt e) 1)
```

```fuga clean open=signatures
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(count (list (port takt e) (port takt e)))
```

Ein `prev` über Events ist ein Fehler, denn Events leben einen Tick; wo der Prüfer die Events nicht sieht, hält das Modell an ([[PORT-05]]):

![[PREV-13]]

Auch wo der Name, über dem das `prev` steht, erst danach an die Events gebunden ist, ist das der einzige Befund; der Typ der Zelle sagt nichts dazu:

```fuga finding=E-ZUSTAND-01@2
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(let [z  (prev es 0)
      es (port takt e)]
  (count es))
```

```fuga finding=E-ZUSTAND-01@3
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defisland b :tick 60 :in [(e (Events Int) :from takt)] :out [(n Int :init 0)]
  (let [z  (prev es 0)
        es e]
    (send (count es) -> n)))
```

![[NR-86]]

![[PORT-06]]

![[PORT-09]]

![[PORT-07]]

![[PORT-08]]

![[PORT-17]]

![[NR-136]]

![[PORT-18]]

![[PORT-19]]

![[PORT-20]]

![[NR-135]]

![[PORT-16]]

![[NR-76]]

![[PORT-23]]

![[PORT-22]]

![[PORT-31]]

![[PORT-40]]

![[NR-74]]

## Senden

`send` ist eine Wirkung; wie das Modell sie liest und ablegt, sagt [[62-effects]] ([[ADR-0041]]): Hinter dem Wert stehen `->` und der Name eines Ziels ([[PORT-13]]). Steht das `send` im Körper einer Island, auch in einem `fn`, der dort steht, prüft der Prüfer das Ziel mit `island_target`. Ein eigener Ausgang ist ein Ziel; was der Tick an ihn sendet, hat den Typ des Ports ([[PORT-17]]) und geht als Nachricht an die Leser des Ports, in der Folge des Sendens; `island_target` merkt sich dazu den Kopf der Island. An `show` und `system` und an einer Deklaration hält das Modell an; heißt ein eigener Ausgang wie eine Deklaration, meint das `send` den Ausgang ([[PORT-36]]). Jeder andere Name ist kein Ziel ([[PORT-15]]), auch eine Island eines anderen Moduls nicht; benutzt das Modul ein Modul, das nicht im Programm steht, kann ein solcher Name von dort kommen, und der Prüfer meldet ihn nicht ([[MOD-52]]). Ein `use` eines Moduls der Bibliothek bringt ohne `:as` keinen Namen ([[MOD-06]]) und ändert daran nichts. In einem Ausdruck von `main` ist ein Ziel, das keine Island und keine Deklaration ist, ein Ausgang von `main` ([[PORT-32]]); `main_target` merkt sich, welches `send` an einen solchen Ausgang sendet und welches an eine Island ([[PORT-33]]). Wo keine Wirkung stehen darf, im Körper eines `fn` ([[FN-02]]), im Startwert eines `prev` ([[PREV-10]]), im `:init` eines Lesers ([[PORT-31]]), hinter `:key` ([[COLL-58]]) und in einem Delegate ([[COLL-30]]), meldet das Modell ein `send` nicht als unrein ([[PURE-06]]); es hält dort an (Kasten `effect-purity` in [[62-effects]]), auch an einem `send` an den eigenen Ausgang.

```python
def island_of(scope):
    """The head of the island whose body is being read; None outside one."""
    return next((frame.island for frame in reversed(scope) if isinstance(frame, Inputs)), None)


def island_target(node, target, head, facts):
    """A target in the body of an island: an own output, show or system, a declaration, or none."""
    outputs = [e.name.text for e in entries(head, ':out')]
    declared = target in declared_names(facts.top)
    if target in ('show', 'system'):
        leave_open(facts, 'builtin-targets', f'send an {target} in Zeile {node.line}')
    elif target in outputs:                               # the own output, also where a declaration has its name (PORT-36)
        facts.note('own-sends', (node, head))
    elif declared:
        leave_open(facts, 'sources', f'send an {target} in Zeile {node.line}')
    elif not from_outside(node, facts):                   # else the module may bring it (MOD-52)
        facts.note('unknown-targets', node)


def from_outside(node, facts):
    """Does the module of the node name in a use a module that is not in the program (70-modules)?"""
    return facts.modules is not None and any(node.path[:1] in m.places for m in facts.modules.outside)
```

Im Körper der Island, auch im Körper eines `for-each` dort, darf das `send` stehen; das Modell rechnet es, in der Folge der Elemente ([[EFFECT-16]]):

```fuga clean value=0,2,2
(defisland takt :tick 120 :out [(e Int :init 0)]
  (for-each [x [1 2]] (send x -> e)))
(port takt e)
```

Hier nennt `use` Module der Bibliothek ([[LIB-01]]); ohne `:as` bringt ein solches `use` keinen Namen ([[MOD-06]]), und `files` ist kein Ziel ([[PORT-15]]):

```fuga finding=E-PORT-04@3
(use core show files)
(defisland w :tick 60 :out [(p Float :init 0.0)]
  (send 1.0 -> files))
```

Ein `send` an eine Deklaration, hier das Gerät `qlab` aus 34-protokolle:

```fuga open=sources
(OscOut qlab :address "10.0.0.5" :port 53000)
(defisland a :tick 60 :out [(n Int :init 0)] (send 1.0 -> qlab))
```

![[PORT-13]]

![[PORT-14]]

![[PORT-15]]

![[PORT-36]]

![[NR-58]]

![[PORT-32]]

![[PORT-33]]

![[PORT-34]]

![[PORT-35]]

![[PORT-12]]

![[PORT-10]]

![[PORT-11]]

## Controls und die Island `show`

![[PORT-24]]

![[PORT-27]]

![[PORT-25]]

![[PORT-26]]

![[NR-137]]

![[PORT-41]]

![[NR-75]]

![[PORT-29]]

![[PORT-37]]

![[PORT-38]]

![[PORT-39]]

![[NR-73]]

![[PORT-30]]

![[PORT-28]]

## Events im Körper eines `every-when`

Events im Körper eines `every-when` zu lesen ist ein Fehler ([[EVERY-09]] bis [[EVERY-11]]). Der Prüfer sucht im Körper, in den Operatoren, die er aufruft, und in den Funktionen, deren Namen er liest (`reached` in [[52-defop]]), nach einem Leser, der Events liest, und nach einem Namen, der für Events steht: einem Eingang mit Events, einem Namen, den ein `let` außen an Events bindet, und einem Namen, der für einen solchen Namen steht. Was die Art eines Ausdrucks ist, sieht das Modell nur an seiner Form: Ein Leser liest Events, wenn sein Port Events hat oder er `:read :all` sagt. Ein `if` hat Events, wenn ein Zweig sie hat, ein `let`, wenn sein Körper sie hat, und `count` rechnet Events zu einer Zahl (kern 5.3); jeder andere Aufruf, der Events bekommt, hat eine Art, die das Modell nicht sieht, und dort hält es an, wenn ein `every-when` ihn liest (Kasten `signatures` in [[20-expressions]]).

```python
def all_read(pairs):
    how = option(pairs, ':read')
    return how is not None and is_keyword(how) and how.text == ':all'


def events_read(node, heads):
    """Does this read of a port give events?"""
    (q, n), pairs = read_parts(node, 2)
    entry = output_of(heads, q.text, n.text)
    return entry is not None and (is_events(entry) or all_read(pairs))


def either(found):
    return True if True in found else None if None in found else False


def has_events(node, facts, heads, seen=()):
    """True if the value of this expression is events, False if it is not, None if the model does not see it."""
    head = node.items[0].text if is_call(node) else None
    if head == 'port':
        return events_read(node, heads)
    if is_name(node):
        b = next((u.binding for u in facts.uses if u.path == node.path), None)
        return False if b is None else bound_events(b, facts, heads, seen)
    if head == 'if':
        return either([has_events(x, facts, heads, seen) for x in node.items[2:]])
    if head == 'let':
        return has_events(node.items[-1], facts, heads, seen)
    if head in ('count', 'control') or not is_call(node):
        return False
    return False if all(has_events(x, facts, heads, seen) is False for x in node.items[1:]) else None


def bound_events(b, facts, heads, seen):
    """Is the value of a name events: an input with events, a name a let binds to events, a defop that gives events?"""
    entry = next((e for i, e in facts.notes.get('inputs', []) if i is b), None)
    owner = tree_at(facts, b.place)
    if entry is not None:
        return is_events(entry) or all_read(entry.options)
    if b in seen:
        return None
    head = owner.items[0].text if is_call(owner) else None   # a branch of a match has its pattern first
    if head == 'let' and b.index is not None:
        return has_events(let_parts(owner)[1][b.index], facts, heads, seen + (b,))
    if head == 'defop' and b.index is None:
        return text_of(defop_parts(owner)[2]).startswith('(Events')
    return None


@rule('EVERY-11')
def events_in_every_when(facts):
    heads = island_heads(facts.top)
    names = [tree_at(facts, u.path) for u in facts.uses if u.binding is not None]
    fired = facts.notes.get('fired-reads', [])            # (fired? t) reads the events of a trigger (SRC-20)
    if not fired and not any(has_events(n, facts, heads) for n in facts.notes.get('port-reads', []) + names):
        return                                           # where nothing gives events, no every-when reads them
    for w in facts.notes.get('every-whens', []):
        places = reached([e.path for e in w.items[2:]], facts)
        found = [has_events(n, facts, heads) for n in facts.notes.get('port-reads', []) + names
                 if any(lies_in(n.path, p) for p in places)] + [True for n in fired if any(lies_in(n.path, p) for p in places)]
        if True in found:
            yield Finding('E-TAKT-01', w.line, 'im Körper eines every-when liest der Tick Events; sammle sie außen')
        elif None in found:
            not_modelled('signatures', f'ob der Körper des every-when in Zeile {w.line} Events liest')
```

`f` rechnet Events zu einer Zahl, aber das sieht der Prüfer der Form des Aufrufs `(f es)` nicht an:

```fuga open=signatures
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(let [f (fn [x] (count x))
      es (port takt e)
      n (f es)]
  (every-when true n))
```

Ein Name steht für Events, wenn gibt, woran das `let` ihn bindet: ein `if`, dessen Zweige Events geben, oder ein `let`, dessen Wert Events sind:

```fuga finding=E-TAKT-01@3
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(let [es (if true (port takt e) (port takt e))]
  (every-when true (count es)))
```

```fuga finding=E-TAKT-01@3
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(let [es (let [k 1] (port takt e))]
  (every-when true (count es)))
```

Ein `if`, dessen Zweige keine Events geben, gibt keine, auch wenn ein Zweig einen Namen liest, den nichts bindet; ein Operator gibt Events nur, wenn sein Typ es sagt. Gelesen werden die Events hier außerhalb des `every-when`. Das Programm liest `tick-rate`, und `(count (port takt e))` ist nicht klein; ob `check` dort `W-KOSTEN-02` gibt, leitet das Modell nicht ab, und es hält an (Kasten `rates` in [[71-incremental]]):

```fuga clean open=rates
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defisland zaehler :tick 60 :out [(n Int :init 0)] (send (count (port takt e)) -> n))
(let [x (if true tick-rate 1.0)]
  (every-when true x))
```

```fuga clean value=1,3,3
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defop f [] -> Int 1)
(+ (count (port takt e)) (every-when true (f)))
```

Die Typen der Parameter liest der Prüfer nicht (Kasten `signatures`). Ob `x` Events trägt, weiß er also nicht, auch nicht in einem Zweig eines `if`:

```fuga clean open=signatures
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defop g [(x Int)] -> Int
  (let [y (if true x 0)] (every-when true y)))
(+ (count (port takt e)) (g 1))
```

## Der Lauf der Islands

Eine Nachricht, wie der Lauf sie trägt, hat außer Sender, Tick, Nummer und Sendezeit ([[60-islands]]) einen Port, einen Wert und den Augenblick, in dem sie abgeht: Im Modell ist das der Beginn des Ticks, der sie sendet.

```python
@dataclass(frozen=True)
class Letter:
    message: object       # Message: sender, tick, number, send time
    port: object          # the output of the sender; of show, the control, the trigger or (island, input) (72-sources)
    value: object
    leaves: int           # when it leaves
```

Was die Islands eines Programms teilen, während sie laufen: das Programm, die Köpfe der Islands, die Controls, was jeder Fader tut, das Drehbuch ([[72-sources]]), was bisher gesendet ist, je Sender und Port in der Folge des Sendens, in welchem Tick jede Island im Lauf zuerst rechnete ([[75-identity]]), was in die `Stored` gespeichert ist und was sie beim Beginn des Laufs hielten ([[65-stored]]), und welche `every-when` nach einem Swap einmal laufen ([[69-swap]]). Welcher Tick einer Island eine Nachricht liest, sagt ihre Uhr ([[ISLAND-32]], [[ISLAND-33]]); Events an eine Island im Sample-Takt gehen ohne `:offset` eine Blocklänge später ([[ISLAND-33]]); ihren eigenen Ausgang liest sie wie mit Blöcken von einem Sample ([[ISLAND-36]]).

```python
@dataclass
class Islands:
    trees: list
    heads: dict           # name -> the head of each island written in the program
    controls: list        # the declarations (Control name …) on the top level
    faders: dict          # control -> {tick of show: value} from which on the fader stands there
    letters: dict = field(default_factory=dict)     # (sender, port) -> its letters, in the order they were sent
    script: list = field(default_factory=list)      # the lines of the script, each with its value (72-sources)
    shown: dict = field(default_factory=dict)       # control -> the value show computed of it last (72-sources)
    held: dict = field(default_factory=dict)        # place -> the value of an expression of a declaration, computed once (72-sources)
    arrivals: dict = field(default_factory=dict)    # (letter, receiver, offset) -> the tick of the receiver that reads it
    starts: dict = field(default_factory=dict)      # (island, FIRST) -> its first tick in the run (75-identity)
    saves: list = field(default_factory=list)       # a Letter for each Save, its port the name of the Stored (65-stored)
    kept: dict = field(default_factory=dict)        # name of a Stored -> what it held when the run began (65-stored)
    forced: dict = field(default_factory=dict)      # island -> written places of the every-when that run in its first tick after a swap (69-swap)

    def clock(self, name):
        return DISPLAY if name == 'main' else SHOW if name == 'show' else clock_of(self.heads[name])

    def post(self, letter):
        self.letters.setdefault((letter.message.sender, letter.port), []).append(letter)

    def arrival(self, letter, turn, offset):
        key = (letter, turn.name, offset)
        if key not in self.arrivals:
            self.arrivals[key] = arrival(own_clock(turn, letter.message.sender), letter.message.sent, letter.leaves, offset)
        return self.arrivals[key]
```

Ein Tick einer Island ist für `tick` ([[TICK-01]]) ein `Turn`: welche Island ihn rechnet, ihre Uhr, `tick-dt` in diesem Tick und was sie liest. Zu Beginn gibt er dem Körper die Namen der Eingänge ([[PORT-20]]). Rechnet `main` allein, wie die Treiber es tun, hat sie keinen Eingang und bekommt keine Nachricht; ihre Ticks zählt dann niemand, und ihr `tick-dt` ist in jedem Tick die Periode der Anzeige ([[ISLAND-23]]).

```python
@dataclass
class Turn:
    name: str
    k: int                # the number of the tick; None for main alone
    clock: object
    dt: int               # tick-dt of the island in this tick
    body: object = None   # what it computes; None: the expressions on the top level
    head: object = None   # the head of its defisland; None for main
    islands: object = None

    def enter(self, env, run):
        for e in entries(self.head, ':in') if self.head else ():
            place = self.head.name.path                   # the cell of an input belongs to its island (PREV-02)
            env.values[e.name.text] = read_entry(self, e, env, run)
            env.places[e.name.text] = place
            run.fresh[(place, e.name.text)] = env.values[e.name.text]


ALONE.append(Turn('main', None, DISPLAY, DISPLAY.time(1)))
```

```pycon
>>> tick(read('tick-rate'), {})[0]
60.0
```

Die Islands laufen in der Zeit der Show: Zu jeder Zeit, zu der ein Tick einer Island beginnt, beginnen alle Ticks, die dann beginnen; dann rechnen sie, die Ticks eines Blocks nacheinander, und was sie senden, geht ab ([[60-islands]]). Jede Island rechnet mit ihren eigenen Zellen ([[ISLAND-19]]). `run_islands` gibt, was die Island mit dem Namen `name` in ihren ersten Ticks rechnet, je Tick ihren Wert und ihre Wirkungen: von `main` den Wert des Programms, von jeder anderen Island den Wert ihres Körpers. Was eine Island an ihre Ausgänge sendet, geht als Nachricht ab, auch was `main` an ihre Ausgänge sendet ([[PORT-32]]); das legt das Modell zudem als Wirkung ab ([[62-effects]]). Ein Ausgang von `main` hat keinen Kopf, also kein `:init`, und seine Werte haben den Typ, den die Typprüfung ihnen gibt ([[PORT-34]]). Nach jedem Tick sagt `compute` jeder Funktion in `TOLD`, was der Tick getan hat; so legt [[65-stored]] jedes `Save` ab. `next_instant` rechnet die Ticks, die zur nächsten Zeit beginnen; ein Lauf über Neustart und Swap ([[65-stored]]) rechnet mit ihm weiter.

```python
TOLD = []                 # functions(islands, name, k, effects) told what a tick of an island did (65-stored)
SHOW_SENDS = []           # the function(islands, k) that gives what show sends in tick k: (port, value) each (72-sources)
BEGUN = []                # functions(islands, text) told when the islands of a program begin, with its text where a run has it (72-sources)


def turn_of(islands, name, k, body):
    clock, head = islands.clock(name), islands.heads.get(name)
    return Turn(name, k, clock, tick_dt_of(clock, k, head is not None and is_exact(head)), body, head, islands)


def compute(islands, name, k, cells, size=None):
    """Tick k of the island: its value, its cells afterwards and its effects; what it sends to its outputs leaves now."""
    clock = islands.clock(name)
    if name == 'show':
        value, effects, sent = None, [], SHOW_SENDS[0](islands, k)
    else:
        head = islands.heads.get(name)
        value, cells, effects = tick(islands.trees, cells, turn_of(islands, name, k, head.body if head else None), size)
        outputs = {e.name.text: e for e in entries(head, ':out')} if head else islands.heads.main
        sent = [(port, of_port(outputs[port], v, f'{name} sendet', islands.trees) if head else v) for port, v, line in effects if port in outputs]
    for n, (port, v) in enumerate(sent):
        islands.post(Letter(Message(name, k, n, clock.time(k)), port, v, clock.begins(k)))
    for told in TOLD:
        told(islands, name, k, effects)
    return value, cells, effects


def islands_of(trees, faders=None, text=None, **more):
    """The islands of a program at its start, the outputs of main with the types the typing gives them (PORT-34); with
    the text of the program, the script it writes (72-sources)."""
    islands = Islands(trees, island_heads(trees), [t for t in trees if is_call(t) and t.items[0].text == 'Control'], faders or {}, **more)
    islands.heads.main = main_outputs(trees, types_of(trees))
    for begun in BEGUN:
        begun(islands, text)
    return islands


def names_of(islands):
    """The islands that run: main, those the program writes, and show where it has controls or a script."""
    return ['main'] + list(islands.heads) + (['show'] if islands.controls or islands.script else [])


def run_islands(trees, name, ticks, faders=None, size=None, text=None):
    islands = islands_of(trees, faders, text)
    names = names_of(islands)
    assert name in names, f'there is no island {name}'
    cells, done, seen = {n: {} for n in names}, {n: 0 for n in names}, []
    while len(seen) < ticks:
        seen += [(value, effects) for n, value, effects in next_instant(islands, cells, done, size) if n == name]
    return seen[:ticks]


def next_time(islands, done):
    """The next time at which a tick of an island begins, each island with how many ticks it has begun."""
    return min(islands.clock(n).begins(done[n]) for n in done)


def next_instant(islands, cells, done, size=None):
    """The ticks that begin at the next time at which a tick begins, the islands in the order of their names, each
    with its cells and how many ticks it has begun: (island, value, effects) for each tick."""
    now = next_time(islands, done)
    out = []
    for n in sorted(done):
        while islands.clock(n).begins(done[n]) == now:
            value, cells[n], effects = compute(islands, n, done[n], cells[n], size if n == 'main' else None)
            out.append((n, value, effects))
            done[n] += 1
    return out


def island_values(text, name, ticks, faders=None):
    """The values of the first ticks of one island, with the faders of show and the script the text writes; the
    program is not checked."""
    return [value for value, _ in run_islands(read(text), name, ticks, faders, text=text)]


SCHEDULE.append(run_islands)
```

## Was das Modell weglässt

> [!missing] sources
> Quellen, die keine Island des Programms sind (kern 7 Nr. 7, NG), soweit [[72-sources]] sie nicht kennt: Geräte einer anderen Art als `Pen` und die Angaben eines Geräts, ein Name hinter `:from` oder `port`, den das Programm nicht deklariert und eine Deklaration als Quelle, die weder Gerät noch Trigger ist ([[ADR-0090]], P7 und P8). Dazu `:to` an einem Ausgang, `:on` an einem Eingang und ein Ziel, das eine Deklaration ist. Was ein Programm von ihnen liest und was es an sie sendet, kennt das Modell nicht; es hält dort an.
