---
type: chapter
title: "Quellen: Geräte, Controls, Trigger und das Drehbuch"
status: draft
date: 2026-12-17
needs:
  - "[[70-modules]]"
  - "[[20-expressions]]"
  - "[[54-types]]"
  - "[[60-islands]]"
  - "[[61-ports]]"
  - "[[65-stored]]"
---
# Quellen: Geräte, Controls, Trigger und das Drehbuch

Was ein Programm von außen liest: die Ausgänge eines Geräts, die Controls und Trigger der Island `show` und was die Show mit `Send` an einen Eingang ohne `:from` schickt. Die Sätze stehen in [[ADR-0090]]; wie ein Beispiel die Außenwelt schreibt, sagt [[ADR-0091]].

Im Modell geschieht außerhalb der Islands nur, was das Drehbuch eines Beispiels schreibt: was ein Gerät liefert, wohin ein Fader geht, was `show` an einen Eingang schickt und wann ein Trigger auslöst. Was es nicht schreibt, geschieht nicht ([[ADR-0090]], F5). Was Presets, Cue-Listen und die Belegung des Pults daraus machen, rechnet [[99-cues]]; das Drehbuch schreibt dann nur noch, wann jemand drückt oder dreht.

## Geräte

Ein Gerät ist eine Deklaration `(Art name angaben…)` auf oberster Ebene, mit Paaren aus einem Schlüsselwort und seinem Wert. Das Modell kennt die Arten, die `DEVICES` nennt: `Pen` ([[SRC-03]]) und die aus [[86-devices]]; welche Angaben eine Art hat, steht dort. Was eine Angabe wie `:filter` tut, ist geschehen, bevor das Gerät liefert; der Prüfer liest ihren Wert nicht. Eine Deklaration, die nicht so dasteht, kennt es nicht (Kasten `library` in [[20-expressions]]).

```python
def type_tree(written):
    """A type or a start value the model gives a device, from its text or as a tree; it has no place in the program."""
    return placed(read(written)[0] if isinstance(written, str) else written, (-math.inf,))


def outputs_named(**outputs):
    """What a kind delivers without being told: for each output its type and, where it is a value, what it is before
    the first message, both as a program writes them, or as a tree."""
    def delivers(tree):
        return {port: Entry(tree, Atom(port, tree.line), type_tree(typ), tuple((Atom(':init', tree.line), type_tree(s)) for s in start))
                for port, (typ, *start) in outputs.items()}
    return delivers
```

![[SRC-01]]

![[SRC-03]]

```python
def given_name(declaration):
    """The name of a device or of another declaration (Art name …)."""
    return declaration.items[1].text


def scan_device(node, scope, owner, facts):
    """(Art name angaben…) on the top level: its name, its kind and its options; the :init of its own entries is an
    expression."""
    parts = read_parts(node, 1)
    if parts is None or len(node.path) != 1:
        leave_open(facts, 'library', f'{text_of(node)} in Zeile {node.line}')
        return
    facts.note('devices', node)
    if twice(parts[1]) is not None:
        leave_open(facts, 'signatures', f'{twice(parts[1])} zweimal an {given_name(node)} in Zeile {node.line}')
    for entry in own_entries(node) or ():
        if entry.get(':init') is not None:
            scan(entry.get(':init'), scope, owner, facts)


scanner('Pen')(scan_device)
```

```fuga clean value=0,0,0
(Pen huion :api :wintab)
(count (port huion pen))
```

Eine Angabe ohne Wert und eine, die zweimal dasteht:

```fuga open=library
(Pen stift :druck)
(count (port stift pen))
```

```fuga clean open=signatures
(Pen stift :api :wintab :api :ink)
(count (port stift pen))
```

```pycon
>>> gather(read('(Pen stift :api :wintab :api :ink)')).undetermined
['signatures: :api zweimal an stift in Zeile 1']
```

```fuga open=library
(Pen)
```

Auch dort, wo eine Zeile des Drehbuchs für ein Gerät steht, das so nicht geschrieben ist:

```fuga open=library
(OscIn sensor :port 9000 :out)
;; @ 3 sensor abstand 0.8
1
```

```fuga open=library
(AudioIn mic mic)
;; @ 3 mic :gone
1
```

Die Ausgänge der Geräte, der Controls und der Trigger stehen bei den Köpfen der Islands, damit `port`, `:from` und die Regeln von [[61-ports]] sie finden wie die Ausgänge einer Island: `show` hat einen Ausgang je Control und je Trigger, ein Gerät die, die seine Art nennt.

```python
def with_sources(trees, heads):
    """The outputs of show, of the devices and the triggers, each as an entry (SRC-01, SRC-19, Z1 in ADR-0090), the
    devices, and what the program gives something to beside the outputs of its islands (61-ports)."""
    outside, triggers, devices, sinks = {}, {}, {}, {}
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
        elif kind in DEVICES and read_parts(t, 1) is not None and name.text not in devices:
            devices[name.text] = t
            outside.update({(name.text, port): entry for port, entry in DEVICES[kind].delivers(t).items()})
            sinks.update(DEVICES[kind].takes(t))
    for more in SOURCES:
        sinks.update(more(trees))
    heads.outside, heads.triggers, heads.devices, heads.sinks = outside, triggers, devices, sinks


HEAD_PARTS.append(with_sources)
```

![[SRC-02]]

![[SRC-04]]

![[SRC-05]]

![[NR-103]]

![[SRC-30]]

![[SRC-31]]

![[NR-221]]

![[SRC-32]]

![[SRC-35]]

![[NR-222]]

![[SRC-36]]

![[SRC-06]]

![[SRC-07]]

![[SRC-26]]

![[SRC-27]]

![[SRC-37]]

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


def written_options(node):
    """What stands behind :default, :range and :slew of a control, and whether the checker computes a part of it that is no number."""
    pairs = read_parts(node, 1)[1]
    default, bounds, slew = (option(pairs, word) for word in OPTIONS[:3])
    return default, bounds, slew, not all(is_number(x) for x in (default, slew) + bounds_of(bounds) if x is not None)


def computed_options(declaration, program):
    default, bounds, slew, computed = written_options(declaration)
    if default is None or bounds is None and slew is None:
        return None
    (node,), facts = by_itself([declaration], program, computed)
    default, bounds, slew, computed = written_options(node)
    facts.notes[('numbers', node.path)] = None           # the rules that compare these numbers wait for them
    t, lines = typing(facts), {n.line for n in inside(node)}
    if any(line in lines for code, line in t.found) or stops_in(lines, facts) or incomplete(node, facts) or computed and faulty(node.path, facts):
        return None
    typ = final_type(default, t)
    if typ not in (INT, FLOAT) or slew is not None and typ != FLOAT:
        leave_open(program, 'library', f'der :default des Control in Zeile {declaration.line} ist keine Zahl, die :range oder :slew kennt')
        return None
    value = lambda x: None if x is None else checked_value(x, facts, program)
    try:
        numbers = [value(x) for x in (default, *(bounds_of(bounds) or (None, None)), slew)]
        return None if any(isinstance(x, NoValue) for x in numbers) else tuple(numbers)
    except (Unspecified, RecursionError) as stop:         # the stack of Python ends before the limit of PURE-59
        leave_open(program, getattr(stop, 'question', 'depth'), f'was das Modell für den Control in Zeile {declaration.line} rechnet')


def checked_value(x, facts, program):
    """What x is worth beside the definitions alone, where the checker computes it; the NoValue where it needs a hole
    (eval_catch). A name that is like a hole in the program is one here too (bind_holes), and so is one with a prefix that the
    reader has left, as it means nothing the program names (unseen)."""
    holes = {a.text for tree in facts.top for a in atoms(tree) if is_prefixed(a.text)}
    holes = holes.union(*(f.notes.get('like-holes', ()) for f in (facts, program)))
    trees = tuple(facts.top)
    run = Run({}, {}, types={**types_of(trees), HOLES: holes})
    return tried(evaluate, x, bind_holes(run, defined_env(trees)), run)


def faulty(place, facts):
    """Does the checker report a fault in the declaration at this place and what it computes, or stop there, or does it
    compute something whose type the checker does not know, or ask for an instance that it does not read (FIND-12, FIND-15)?"""
    t = with_merges(typing(facts))
    places = computing_for([place], facts, t)
    there = [n for place in places for n in inside(node_at(facts, place))]
    lines = {n.line for n in there}
    unread = [n for n in there if n.path in t.types and final_type(n, t) == ANY and in_use(n.path, t)]
    unread += [typ for interface, typ in asked_at(places, t) if None in givers(interface, typ, t)]
    return bool(unread) or any(is_error(f) and f.line in lines for rule in RULES.values() for f in rule(facts)) or stops_in(lines, facts)


def in_use(path, t):
    """Not in a fn that nobody uses: there the types stay open, and nothing computes."""
    return not any(lies_in(path, place) for place in t.exempt)


def asked_at(places, t):
    """The interface and the type wherever something at these places asks a type for an interface (where_holds, note_yes)."""
    asks = t.facts.notes.get('asks', []) + [(node, interface, typ) for interface, typ, node in t.facts.notes.get('has', [])]
    return [(interface, typ) for node, interface, typ in asks if in_use(node.path, t) and any(lies_in(node.path, p) for p in places)]


def givers(interface, typ, t):
    """The places of the instances and derives that give a type an interface, also one written for its value on the GPU
    (where_holds), and what a type in it has, where the library asks for that; None among them where the type is not known, or
    only one that is not written as it must be may say so (may_give), or two definitions have the name of the interface."""
    if interface in t.facts.notes.get('like-holes', ()):
        return [None]
    table, derived = t.facts.notes['instance-of'], t.facts.notes['derived'].get(interface, {})
    places, todo, seen = [], [typ], []
    while todo:
        typ = resolved(todo.pop())
        if open_vars(typ) or typ == ANY:
            return [None]
        if typ in seen:
            continue
        seen.append(typ)
        on_gpu = Con('GpuValue', (typ,))
        own = instance_for(interface, typ, table)
        if own is not None:
            places.append(own.path)
            continue
        if (interface, show_type(on_gpu)) in table:
            places.append(table[(interface, show_type(on_gpu))].path)
        if typ.name in derived:
            places.append(derived[typ.name].path)
        elif asks_the_program(interface, typ, t) and (may_give(interface, typ, t.facts) or may_give(interface, on_gpu, t.facts)):
            places.append(None)
        if interface in HAS:
            todo += [part for of in PARTS for part in of(typ, t) or ()] + list(typ.args)
    return places


def asks_the_program(interface, typ, t):
    """Does only the program say whether this type has the interface? Any type may have one of its own, and what stands for a
    type variable the call says; one of the library has a record, but for Eq (IFACE-01) an enum, and for Lerp any type the
    library does not mix itself."""
    if interface not in HAS:
        return not is_variable(typ)
    return is_record(typ, t) or is_enum(typ, t) and interface != 'Eq' or interface == 'Lerp' and (interface, show_type(typ)) not in LIBRARY_INSTANCES


def with_merges(t):
    """The types with what each merge gives, which the first typing leaves open (typed_readers in 61-ports)."""
    merges = {port: None for port in t.facts.notes.get('unseen-reads', ()) if port[0] == 'merge'}
    return typed_again(t, {'given-types': merges}) if merges else t


def computing_for(places, facts, t):
    """These places, the bodies they reach (52-defop), but for a fn that nobody uses, each instance and derive that
    something there asks for and what it reads in a declaration (READ_THERE), again for those."""
    places = reached(places, facts, t.exempt)
    more = {place for interface, typ in asked_at(places, t) for place in givers(interface, typ, t)}
    more = more.union(*(read(places, facts) for read in READ_THERE)) - {None, *places}
    return computing_for(places + sorted(more), facts, t) if more else places


FIXED = []                # heads of declarations whose values hang on nothing but the definitions (95-timeline)
READ_THERE = []           # functions(places, facts) -> the places in such declarations that something at these places reads (95-timeline)


def by_itself(nodes, facts, computed=True):
    """These declarations beside the definitions and what is FIXED alone, each part of them all on a line of its own: what
    else is wrong in the program or stops the checker there does not matter, not even in the same line (FIND-02). They
    stand first, so that a name of theirs that one of the others has too is a finding there (PORT-02). Where nothing in
    them is computed, they stand alone."""
    lines, given = itertools.count(), [t for t in facts.top if computed and (is_definition(t, facts.top) or is_call(t) and t.items[0].text in FIXED)]
    trees = tuple(placed(on_own_lines(t, lines), (k,)) for k, t in enumerate(nodes + given))
    return trees[:len(nodes)], gather(trees)


def on_own_lines(node, lines):
    line = next(lines)
    if isinstance(node, Atom):
        return replace(node, line=line)
    return Seq(node.open, tuple(on_own_lines(item, lines) for item in node.items), line)


def stops_in(lines, facts):
    """Whether the checker stops in one of the lines, which a stop names."""
    return any(f'Zeile {line}{end}' in stop + ' ' for stop in facts.undetermined for line in lines for end in ' ):,;(')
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

Auch was nur über eine Methode einen falsch geschriebenen Operator braucht, rechnet es nicht aus ([[FIND-12]]):

```fuga finding=E-FORM-03@3
(definterface Teil [t] (teile [(x t)] -> Float))
(instance Teil Float (teile [x] (halb x)))
(defop halb [x] -> Float (* 0.5 x))
(Control w :default (teile 1.0) :range [0 1])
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

![[SRC-29]]

![[NR-134]]

![[SRC-11]]

![[SRC-12]]

![[SRC-13]]

![[SRC-34]]

Was ein Startwert ist, der endlich sein muss, und welche Literale darin stehen, sagt [[FINITE-19]]; die Funktionen stehen hier, weil sie Köpfe, Leser und Controls lesen:

```python
BUILDERS = {'list', 'vec2', 'vec3', 'rgb', 'rgba', 'Some', 'Ok', 'Err', 'pair', 'pose', 'camera', 'curve', 'mesh', 'anim', 'clip', 'score', 'Insert', 'Remove', 'Replace'}    # what makes a value of the values one writes in it, beside records and enums


def written_starts(facts):
    """The start values a program writes for what refuses a number that is not finite: of a prev and a readback, except in
    what only islands with :nan-guard false compute (ISLAND-43), and what counts like one (FINITE-18)."""
    heads = [island_head(node) for node in facts.notes.get('islands', [])]
    places = [(head is not None and takes_everything(head), reached(paths, facts)) for head, paths in island_bodies(facts.top, facts)] if any(map(takes_everything, heads)) else []

    def without_guard(place):
        users = [off for off, inside in places if any(lies_in(place, p) for p in inside)]
        return bool(users) and all(users)
    return ([p.start for p in facts.notes.get('prevs', []) if p.start is not None and not without_guard(p.place)]
            + reader_inits(facts)
            + [e.get(':init') for head in heads for side in (':in', ':out') for e in entries(head, side) if e.get(':init')]
            + [value for kind, word in (('controls', ':default'), ('stored', ':else')) for node in facts.notes.get(kind, [])
               if (value := option(read_parts(node, 1)[1], word)) is not None])


def endless_in(node, facts):
    """The literals that round to infinity in a start value: itself, or a component, a field or an element of what it builds."""
    if is_number(node):
        if math.isinf(as_float(node) if '.' not in node.text else number_of(node)) and final_type(node, typing(facts)) == FLOAT:
            yield node
    elif isinstance(node, Seq):
        head = node.items[0].text if is_call(node) else None
        if node.open in '[{' or built_in(node, facts) in BUILDERS | set(LIBRARY_RECORDS) or head in defined_in(facts).records or head in defined_in(facts).cases:
            for item in node.items[node.open == '(':]:
                yield from endless_in(item, facts)
```

![[SRC-14]]

![[SRC-15]]

![[SRC-16]]

![[SRC-28]]

![[SRC-17]]

![[SRC-18]]

Was `show` in einem Tick von einem Control sendet, rechnet `control_value` aus dem Fader, dem `:default`, `:range` und `:slew`; `show_sends` sendet es, wenn es sich gegen das vorige ändert ([[PORT-24]]). Den `:default` und die Angaben rechnet das Modell einmal im Lauf, denn sie lesen nichts ([[PORT-37]] bis [[PORT-39]]). Ein Fader, der einen Wert eines anderen Typs hat als der `:default` ([[SRC-25]], [[SRC-28]]), hält an wie ein gesendeter Wert ([[PORT-17]]); an einem Control ohne `:default` zählt der Typ, den ihm seine Leser zusammen geben ([[SRC-29]]).

```python
def of_type(islands, place, value):
    """Has the value the type the checker found at this place? None where the model does not know its values (PORT-17)."""
    return has_type(value, types_of(islands.trees)[place], islands.trees)


def of_control(islands, default, value, start):
    """Has the value the type of the control, that of its :default (SRC-25)? Where the model does not know the values
    of the type, it compares their kinds."""
    known = of_type(islands, default.path, value)
    return type(value) is type(start) if known is None else known


def control_value(islands, declared, k):
    """The value show computes of a control in its tick k; None where it sends nothing (SRC-09)."""
    name, pairs = declared.items[1].text, read_parts(declared, 1)[1]
    default, bounds, slew = (option(pairs, word) for word in OPTIONS[:3])
    turn = turn_of(islands, 'show', k, ())
    start = None if default is None else tried(lambda: as_start(once(islands, default, turn)))
    f = fader_of(islands, name, k, start)
    if f is None:
        return None
    all_of([f])
    if not isinstance(start, (NoValue, type(None))) and not of_control(islands, default, f, start):
        not_modelled('signatures', f'der Fader von {name} steht auf {show_value(f)}, der :default ist {show_value(start)}')
    if default is None and declared.path in types_of(islands.trees) and not of_type(islands, declared.path, f):
        not_modelled('signatures', f'der Fader von {name} steht auf {show_value(f)}, seine Leser geben ihm den Typ {types_of(islands.trees)[declared.path]}')
    if bounds is None:
        return f
    lo, hi = (once(islands, b, turn) for b in bounds_of(bounds))
    f = clamped(f, lo, hi)
    if slew is None:
        return f
    return slewed(slew_from(islands, name, start), f, step_of(lo, hi, once(islands, slew, turn)))


def lines_sent(islands, k):
    """What the lines of the script for tick k let show send, in their order (SRC-08, SRC-19)."""
    return [sent for line in lines_for(islands, k) for sent in line_sent(line)]


def lines_for(islands, k):
    """The lines of the script that hold from tick k of show on: those for it and those for ticks it left out before (LAG-13)."""
    return [line for line in islands.script if islands.clock('show').left_out(k) <= line.k <= k]


def line_sent(line):
    """(port, value) for a line that sends an event of a trigger or a value for an input without :from."""
    return [(line.port, UNIT if line.kind == 'trigger' else line.value)] if line.kind in ('trigger', 'island') else []


LINES_SENT = [lines_sent]  # the function(islands, k) that gives what show sends in tick k beside its controls, asked first (99-cues)


def show_sends(islands, k):
    """What show sends in tick k (PORT-24): each control whose value changes, in the order of the declarations; then
    what the script lets it send in this tick, in the order of its lines: an event of a trigger (SRC-19), a value for
    an input without :from (SRC-08)."""
    more, sent = LINES_SENT[0](islands, k), []
    for declared in islands.controls:
        name = declared.items[1].text
        value = tried(control_value, islands, declared, k)
        if isinstance(value, NoValue):                    # it has nothing to send (FAIL-02)
            continue
        if not same_value(islands.shown.get(name), value):
            sent.append((name, value))
        islands.shown[name] = value
    return sent + more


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
| `;; @ k g n v` | das Gerät `g` liefert `v` an seinem Ausgang `n`; an einem vom Typ `(Events Unit)` steht kein `v` |
| `;; @ k g :gone`, `;; @ k g :back` | das Gerät `g` verschwindet oder kommt wieder ([[ADR-0124]]) |
| `;; @ k q v` | in der Datei oder dem Ordner der Quelle `q` steht ab jetzt `v`; mit `@ 0` steht es beim Start darin und gilt in Tick 0 ([[87-files]], [[ADR-0133]]) |
| `;; @ k q :gone`, `;; @ k q :unreadable` | sie ist weg, oder ihr neuer Inhalt lässt sich nicht lesen |
| `;; @ k q :late n`, `;; @ k q :late n :shows m` | Bild `n` des Films `q` ist in Tick `k` noch nicht da; es steht keines oder Bild `m` ([[87-files]], [[ADR-0165]]) |
| `;; @ k q :late "a.jpg"` | dieses Bild des Ordners `q` ist in Tick `k` noch nicht da |
| `;; @ k i p v` | `show` schickt `v` an den Eingang `p` der Island `i`, der kein `:from` hat |
| `;; @ k c v` | der Fader des Controls `c` steht ab Tick `k` auf `v` |
| `;; @ k t` | der Trigger `t` löst in Tick `k` aus |
| `;; @ k (Go l)`, `;; @ k (Go l :cue c)`, `;; @ k (Panic)` | jemand löst in Tick `k` diese Aktion aus ([[99-cues]]) |
| `;; @ k b (key :space)`, `;; @ k b (midi-cc 1) v` | an der Belegung `b` drückt jemand diese Taste, oder dieser Regler geht auf `v` zwischen 0 und 1 ([[99-cues]]) |
| `;; @ k wall-clock z` | die Wanduhr steht in Tick `k` auf `z`; hinter Kommas folgen die Umstellungen ihrer Zone ([[74-time]]) |
| `;; @ 0 x :stored v` | als der Lauf begann, lag unter dem Namen `x` für ein `Stored` der Wert `v` ([[STORE-34]]) |
| `;; @ k :stands s`, `;; @ k i :stands s` | ab Tick `k` rechnet `s` Sekunden lang nichts, oder die Island `i` nicht ([[LAG-27]]) |
| `;; @ k i :takes s` | der Tick der Island `i`, der ab Tick `k` als nächster beginnt, rechnet `s` Sekunden lang ([[LAG-34]]) |
| `;; @ k g :shows r` | ab Tick `k` zeigt der Bildschirm des `Output` `g` `r` Bilder in der Sekunde, bei 0 keines ([[LAG-28]]) |

`v` ist ein Ausdruck in Fuga, umgebungsfrei wie ein `:init` ([[PORT-22]]), mit den Definitionen des Programms; das Modell rechnet ihn, wenn der Lauf beginnt. Zeilen mit demselben `k` gelten in der Folge, in der sie stehen. Eine Zeile, die mit `;; @` beginnt und nicht so geschrieben ist, ein Wort, das kein Gerät, keine Island, kein Control, kein Trigger und keine Belegung des Programms ist, ein Ausgang, den das Gerät nicht hat, ein Eingang, den die Island nicht hat, ein Wert, der nicht genau ein Ausdruck ist, und ein Drehbuch in einem Block mit Trennzeilen ([[ADR-0076]]), das mehr sagt als `:stands`, `:takes`, `:shows` und `:stored`, lehnt das Werkzeug ab, wie die Trennzeilen eine falsch geschriebene ablehnen. In einem Block mit Trennzeilen nennen die vier, was in der ersten Fassung steht. An einem Eingang mit `:from` ist `Send` ein Fehler ([[CUE-38]]); eine Zeile für ihn hält den Lauf am Kasten `show-engine` in [[63-transitions]] an.

```python
SCRIPT, BEFORE = ';; @', ':stored'      # what a line of the script begins with; the word of one that says what a Stored held before the run (STORE-34)


@dataclass
class ScriptLine:
    k: int                # the tick of show
    line: int             # the line of the block
    kind: str             # 'device', 'island', 'control', 'trigger', BEFORE or a word of SCRIPT_WORDS
    word: str             # the device, the island, the control or the trigger
    port: object          # the output of the device, (island, input), the control or the trigger
    written: object       # the value as a tree; None at a trigger, at an event without a value and at :gone and :back
    value: object = None  # what the run computed of it


SCRIPT_KINDS = {}         # head of a declaration -> function(its tree, the rest of a line that names it) -> the value of the line; ValueError where it is not written so (99-cues)


def script_words(trees):
    """What a word of a line names: each device, island, control and trigger of the program by its name."""
    words = {}
    for t in trees:
        if is_call(t) and len(t.items) > 1 and is_name(t.items[1]):
            head = t.items[0].text
            kind = 'device' if head in DEVICES else head if head in SCRIPT_KINDS else {'defisland': 'island', 'Control': 'control', 'Trigger': 'trigger'}.get(head)
            if kind is not None:
                words.setdefault(t.items[1].text, (kind, t))
    return words


def written_script(text, trees):
    """The lines of the script a block writes, in their order; ValueError where one is not written as T1 says."""
    lines = [(n, line) for n, line in enumerate(text.split('\n'), 1) if line.split()[:2] == SCRIPT.split()]
    others = [n for n, line in lines if not {*line.split()[3:5]} & {*HOST_LINES, BEFORE}]
    if others and len(versions(text)) > 1:
        raise ValueError(f'Zeile {others[0]}: ein Drehbuch steht nicht in einem Block mit Trennzeilen')
    words, out = script_words(trees), []
    for n, line in lines:
        out.append(script_line(n, line, words, out[-1].k if out else 0, trees))
    return out


def script_line(n, line, words, before, trees):
    parts = line.split(None, 3)[2:]
    wrong = ValueError(f'Zeile {n}: {line.strip()} ist keine Zeile ;; @ k des Drehbuchs')
    if len(parts) < 2 or not parts[0].isdecimal() or not parts[0].isascii() or int(parts[0]) < before:
        raise wrong
    k, (word, _, rest) = int(parts[0]), parts[1].strip().partition(' ')
    said, _, behind = rest.strip().partition(' ')
    if word in HOST_LINES:
        word, said, behind = None, word, rest
    if said in HOST_LINES:
        try:
            return ScriptLine(k, n, said, word, None, None, HOST_LINES[said][0](word, behind.strip(), trees))
        except ValueError as why:
            raise ValueError(f'Zeile {n}: {why}') from None
    if said == BEFORE:
        if k:
            raise ValueError(f'Zeile {n}: was vorher gespeichert war, sagt eine Zeile ;; @ 0')
        if not any(word in sources(trees, name) for name in declarations(trees)):
            raise ValueError(f'Zeile {n}: {word} ist kein Stored des Programms und steht hinter keinem :was')
        return ScriptLine(k, n, BEFORE, word, None, one_expression(n, behind, wrong))
    if word in SCRIPT_WORDS and word not in words:
        value = SCRIPT_WORDS[word][0](rest.strip())
        if value is None:
            raise wrong
        return ScriptLine(k, n, word, word, None, None, value)
    if word not in words:
        raise ValueError(f'Zeile {n}: {word} ist kein Gerät, keine Island, kein Control und kein Trigger des Programms')
    kind, tree = words[word]
    if kind == 'trigger':
        if rest.strip():
            raise wrong
        return ScriptLine(k, n, kind, word, word, None)
    if kind in SCRIPT_KINDS:
        try:
            return ScriptLine(k, n, kind, word, word, None, SCRIPT_KINDS[kind](tree, rest.strip()))
        except ValueError as why:
            raise ValueError(f'Zeile {n}: {why}') from None
    port = None
    if kind in ('device', 'island'):
        port, _, rest = rest.strip().partition(' ')
        head = island_head(tree) if kind == 'island' else None
        inputs = entries(head, ':in') if head is not None else None    # an island not written so has E-FORM-03 (FORM-01)
        known = kind == 'device' and read_parts(tree, 1) is not None    # one not written so stops the model at the box library
        outputs = DEVICES[tree.items[0].text].delivers(tree) if known else {}
        if kind == 'device' and DEVICES[tree.items[0].text].content is not None:
            return content_line(k, n, word, tree, (port + ' ' + rest).strip(), wrong)
        names = [':gone', ':back', *outputs] if known else None if inputs is None else [e.name.text for e in inputs]
        if names is not None and port not in names:
            raise ValueError(f'Zeile {n}: {word} hat keinen ' + ('Ausgang ' if kind == 'device' else 'Eingang ') + port)
        if port in (':gone', ':back') or port in outputs and text_of(outputs[port].type) == '(Events Unit)':
            if rest.strip():
                raise wrong
            return ScriptLine(k, n, kind, word, port, None, UNIT)
    return ScriptLine(k, n, kind, word, (word, port) if kind == 'island' else port if kind == 'device' else word, one_expression(n, rest, wrong))


def one_expression(n, text, wrong):
    """The expression a line of the script writes."""
    try:
        written = read('\n' * (n - 1) + text, ())
    except ReadError:
        raise wrong from None
    if len(written) != 1:
        raise wrong
    return written[0]


LATE = ':late'            # what the script says of a picture that is not there yet


def late_picture(kind, text):
    """(the picture that is not there, the one that stands instead or None for none), as such a line names them: a film
    by their numbers, a folder one by its name; None where the line is written otherwise."""
    try:
        items = read(text)
    except ReadError:
        return None
    words, given = [[text_of(item) for item in items[n::2]] for n in (0, 1)]
    if kind == 'Images' and words == [LATE] and len(given) == 1 and is_string(items[1]):
        return string_of(given[0]), None
    if kind == 'Video' and words in ([LATE], [LATE, ':shows']) and len(given) == len(words) and all(map(str.isdecimal, given)):
        return (*map(int, given), None)[:2]
    return None


CONTENT, UNREADABLE = ':content', ':unreadable'      # the output of a source from a file that no program names: what stands in it; what the script says of a content that no one can read


def content_line(k, n, word, tree, text, wrong):
    """A line for a source from a file (T1 in ADR-0133): what stands in it from then on, that it is gone, or that its new content cannot be read."""
    if text in (':gone', UNREADABLE):
        return ScriptLine(k, n, 'device', word, text, None, UNIT)
    if text.startswith(LATE):
        value = late_picture(tree.items[0].text, text)
        if value is None:
            raise wrong
        return ScriptLine(k, n, 'device', word, LATE, None, value)
    written = one_expression(n, text, wrong)
    try:
        value = DEVICES[tree.items[0].text].content(written)
    except ValueError:
        raise wrong from None
    if value is None or isinstance(value, type(written)):    # an expression: as it is written, or written out (870-models)
        return ScriptLine(k, n, 'device', word, CONTENT, written if value is None else value)
    return ScriptLine(k, n, 'device', word, CONTENT, None, value)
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
>>> written_script('1\n;; @ 0 wall-clock 19:47', read('1'))
Traceback (most recent call last):
    ...
ValueError: Zeile 2: ;; @ 0 wall-clock 19:47 ist keine Zeile ;; @ k des Drehbuchs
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
>>> gespeichert = '(Stored n :type Int :else 0)'
>>> [(l.kind, l.word, l.written.text) for l in written_script(gespeichert + '\n;; @ 0 n :stored 5', read(gespeichert))]
[(':stored', 'n', '5')]
>>> written_script(gespeichert + '\n;; @ 1 n :stored 5', read(gespeichert))
Traceback (most recent call last):
    ...
ValueError: Zeile 2: was vorher gespeichert war, sagt eine Zeile ;; @ 0
>>> written_script(gespeichert + '\n;; @ 0 m :stored 5', read(gespeichert))
Traceback (most recent call last):
    ...
ValueError: Zeile 2: m ist kein Stored des Programms und steht hinter keinem :was
>>> written_script(gespeichert + '\n;; @ 0 n :stored', read(gespeichert))
Traceback (most recent call last):
    ...
ValueError: Zeile 2: ;; @ 0 n :stored ist keine Zeile ;; @ k des Drehbuchs
>>> written_script('1\n;; === swap 2\n1\n;; @ 1 osc "/a" :stands', ())
Traceback (most recent call last):
    ...
ValueError: Zeile 4: ein Drehbuch steht nicht in einem Block mit Trennzeilen
```

Ist der Kopf der Island nicht so geschrieben, wie [[60-islands]] ihn liest, prüft die Zeile ihren Eingang nicht; den Fehler meldet der Prüfer an der Island (`E-FORM-03`, [[FORM-01]]):

```fuga finding=E-FORM-03@2
(defisland a :tick 60 :out [(x Int :init 0)] (send 1 -> x))
(defisland b :tick 60 :in [(x Int :from )a] x)
;; @ 1 b x 5
```

Wenn ein Lauf beginnt, rechnet das Modell die Werte des Drehbuchs: Ein Fader steht ab Tick `k` auf seinem Wert, und was `show` an einen Eingang schickt oder ein Trigger auslöst, sendet `show` in ihrem Tick `k` (`show_sends`). Was `faders=` an `island_values` sagt, gilt wie eine Zeile für einen Fader ([[61-ports]]); was dort steht, liest das Modell wie ein Literal ([[NUM-10]]). Eine Zahl ohne Punkt am Fader eines Controls vom Typ `Float` ist ein `Float` ([[SRC-28]]). Ein Wert hat den Typ des Ports, an den er geht, wie ein gesendeter Wert ([[PORT-17]]); was das Drehbuch schreibt, sieht der Prüfer der Typen nicht, und wo es nicht passt, hält das Modell an, wenn der Lauf beginnt. Was der Wert selbst offen lässt, wie `(None)` und `[]`, sagt der Port, das `Stored`, das Control oder die Quelle, an die er geht (`place_of`); sonst hat er den Befund, den er in jedem Programm hätte, und das Werkzeug lehnt die Zeile ab:

```pycon
>>> island_values('(defisland a :tick 60 :in [(s (Option Int) :init (None))] s)\n;; @ 1 a s (let [x (None)] (Some 1))', 'a', 1)
Traceback (most recent call last):
    ...
ValueError: Zeile 2: (let [x (None)] (Some 1)) hat den Befund E-TYP-01 und ist kein Wert des Drehbuchs
```

Was ein Gerät in Tick `k` von `show` liefert, geht mit dieser Zeit ab und wird zugestellt wie eine Nachricht ([[SRC-06]]). Einen Strich liefert ein `Pen` auch, während es weg ist, denn dann zeichnet die Maus ([[SRC-35]]). Am Port eines Geräts zählen die Typen der Bibliothek, nicht die des Programms, auch wo das Programm einen Typ gleichen Namens definiert ([[MOD-04]]).

```python
def begin_script(islands, text):
    """The script of the block, its values computed, when the islands of a run begin; the faders it moves added to
    those faders= names."""
    faders = {}
    for c, moves in islands.faders.items():
        for j, v in moves.items():
            written = read(repr(v))[0]
            faders.setdefault(c, {})[j] = as_float(written) if float_at(islands, c, written) else number_of(written)
    islands.present = {g: set_up(tree) and DEVICES[tree.items[0].text].content is None for g, tree in islands.heads.devices.items()}
    script = written_script(text, islands.trees) if text is not None else []
    own = set(checked(tuple(islands.trees) + (behind(islands.trees, read('0')[0]),))[0].undetermined) if script else set()
    for line in script:
        if line.kind == 'control' and float_at(islands, line.word, line.written):
            line.value = finite_in_script(line, as_float(line.written))
        elif line.written is not None:
            line.value = script_value(islands, line, own, place_of(islands, line))
        if line.kind in HOST_LINES:
            HOST_LINES[line.kind][1](islands, line)
        elif line.kind in SCRIPT_WORDS:
            SCRIPT_WORDS[line.kind][1](islands, line)
        elif line.kind == BEFORE:
            lay_there(islands, line)
        elif line.kind == 'control':
            faders.setdefault(line.word, {})[line.k] = line.value
        elif line.kind == 'device':
            deliver(islands, line)
        elif line.kind == 'island':
            entry = next(e for e in entries(islands.heads[line.word], ':in') if e.name.text == line.port[1])
            if entry.get(':from') is not None:
                not_modelled('show-engine', f'Zeile {line.line}: Send an den Eingang {line.port[1]} mit :from')
            line.value = of_port(entry, line.value, f'show schickt an {line.port[1]}', islands.trees)
    islands.faders, islands.script = faders, [line for line in script if line.kind not in {*HOST_LINES, BEFORE}]


def stored_there(trees, word):
    """The Stored that finds what lay under this name: the one that has it, or else names it behind :was (STORE-34)."""
    names = declarations(trees)
    return word if word in names else next(name for name in names if word in sources(trees, name))


def lay_there(islands, line):
    """A line that says what lay under a name for a Stored when the run began: a value of the type of the Stored that
    has the name, or names it behind :was (STORE-34)."""
    names, name = declarations(islands.trees), stored_there(islands.trees, line.word)
    typ, value = option(read_parts(names[name], 1)[1], ':type'), line.value
    if text_of(typ) == 'Float' and is_number(line.written) and '.' not in line.written.text:
        value = finite_in_script(line, as_float(line.written))
    if holds(value, typ, program_types(islands.trees)) is not True:
        raise Unspecified('shapes', f'Zeile {line.line}: im Stored {name} lag {show_value(value)}, kein Wert vom Typ {text_of(typ)}')
    islands.kept[line.word] = saved_type(islands.trees, name), value


def says(tree, word, value):
    """Does a declaration write this value after an option?"""
    written = option(read_parts(tree, 1)[1], word)
    return written is not None and text_of(written) == value


def set_up(tree):
    """Has the declaration every option without which the host cannot open the device (DEVICE-58)?"""
    return set(DEVICES[tree.items[0].text].needed) <= {key.text for key, value in read_parts(tree, 1)[1]}


THERE, HEARD = ':there', ':heard'     # two outputs no program reads by name: is the device there; that it delivered, and whether an event (86-devices)
LETTING_GO = []           # functions(islands, device) -> [(output, value)]: what a device delivers last when it disappears (86-devices)
WITHHELD = []             # functions(islands, device, output, value) -> does it keep this to itself (86-devices)


def deliver(islands, line):
    """A line for a device: in tick k of show it delivers a value, disappears or comes back. Before its first tick it
    only says whether the device is there when the run begins (DEVICE-52)."""
    g, port, value = line.word, line.port, line.value
    if DEVICES[islands.heads.devices[g].items[0].text].content is not None:
        new_content(islands, line)
        return
    if port == ':back' and not set_up(islands.heads.devices[g]):
        raise ValueError(f'Zeile {line.line}: {g} ist nicht eingerichtet und kommt nicht wieder')
    there = ([islands.present[g]] + [l.value for l in islands.letters.get((g, THERE), [])])[-1]
    if port in (':gone', ':back'):
        goes = port == ':gone' and there and (g, HEARD) in islands.letters      # before its first message it holds nothing
        last = [sent for letting_go in LETTING_GO for sent in letting_go(islands, g)] if goes else []
        if line.k == 0:
            islands.present[g] = port == ':back'
        else:
            last.append((THERE, port == ':back'))
        for out, v in last:
            post_from(islands, g, line.k, out, v)
        return
    if not there and islands.heads.devices[g].items[0].text != 'Pen':     # the mouse draws without a tablet, too (SRC-35)
        raise ValueError(f'Zeile {line.line}: {g} ist nicht da und liefert nichts')
    entry = islands.heads.outside[(g, port)]
    known = () if entry.node is islands.heads.devices[g] else islands.trees        # its kind names types of the library
    of_port(entry, value, f'Zeile {line.line}: {g} liefert', known)
    if not any(withheld(islands, g, port, value) for withheld in WITHHELD):
        post_from(islands, g, line.k, port, value)
    post_from(islands, g, line.k, HEARD, is_events(entry))


def new_content(islands, line):
    """A line for a source from a file: a new content arrives like a message (FILE-65), one of a line before the first
    tick is there when the run begins; whatever the line says, whether the source is there arrives too."""
    g, there = line.word, line.port == CONTENT
    tree = islands.heads.devices[g]
    if not set_up(tree):
        raise ValueError(f'Zeile {line.line}: {g} nennt keine Datei')
    if line.port == LATE:
        if islands.late.setdefault((line.k, g, line.value[0]), line.value[1]) != line.value[1]:
            raise ValueError(f'Zeile {line.line}: für dieses Bild steht in Tick {line.k} schon ein anderes')
        return
    if there:
        of_port(islands.heads.outside[(g, CONTENT)], line.value, f'Zeile {line.line}: {g} enthält', islands.trees)
        if (g in islands.loaded or (g, CONTENT) in islands.letters) and says(tree, ':watch', 'false'):
            raise ValueError(f'Zeile {line.line}: {g} hat :watch false und wird nicht neu gelesen')
    if line.k == 0:
        islands.present[g] = there
        if there:
            islands.loaded[g] = line.value
        elif line.port != UNREADABLE:
            islands.loaded.pop(g, None)
        return
    if line.port != UNREADABLE:
        post_from(islands, g, line.k, CONTENT, line.value if there else None)
    post_from(islands, g, line.k, THERE, there)
    if there:
        post_from(islands, g, line.k, HEARD, False)


def post_from(islands, sender, k, port, value):
    """A letter of a device, sent in tick k of show after those it sent there already."""
    n = sum(map(len, islands.letters.values()))
    islands.post(Letter(Message(sender, k, n, SHOW.time(k)), port, value, SHOW.moment(k)))


ONLY_IN_SCRIPT = []       # the heads of values that a line of the script writes and no program (86-devices)


def place_of(islands, line):
    """function(typing) -> the type of what the value of this line goes to: an input of an island, an output of a device,
    a file, a Stored or the fader of a Control (SRC-25); None for a line of another kind."""
    if line.kind == 'control':
        return lambda t: CONTROL_TYPES[0](line.word, t)
    if line.kind == BEFORE:
        tree = declarations(islands.trees)[stored_there(islands.trees, line.word)]
        return lambda t: type_from(option(read_parts(tree, 1)[1], ':type'), t)
    entry = {'device': lambda: islands.heads.outside.get((line.word, line.port)),
             'island': lambda: next(e for e in entries(islands.heads[line.word], ':in') if e.name.text == line.port[1])}.get(line.kind, lambda: None)()
    return None if entry is None else lambda t: value_type(entry, t)


def said_by_its_place(t):
    """What the value of a line of the script leaves open of its type, such as (None) and [], its place says, as for a
    value that is sent (PORT-17). The run reads a number as the line writes it: no sentence says more (ADR-0146)."""
    for path, place in t.facts.notes.get('place-of-a-line', []):
        t.at_end.append(lambda: unify(t.types[path], place(t), t.trail))


DECLARE.append(said_by_its_place)


def script_value(islands, line, own, goes_to):
    """The value of a line, read as the module of its line reads it, checked as an expression of the program and computed
    like an :init (PORT-22): what reads, has state or acts, also in the body of an operator it calls, and what has a
    finding is no value of a script; what the checker leaves open in it, beyond what it leaves open in the program with a
    number in its place (own), stops there."""
    place, said = (len(islands.trees),), f'Zeile {line.line}: {text_of(line.written)}'
    named = script_words(islands.trees).get(line.word)
    tree, forced = read_beside(islands.trees.modules, behind(islands.trees, line.written), place, named[1].line if named else line.line)
    trees = Program(islands.trees + (placed(tree, place),))
    trees.modules = replace(islands.trees.modules, block=[], program=[], forced=forced, outside=[])
    trees = written_out(said, conds_read(said, trees))   # a cond (36-cond) and a chain (DEFOP-31) in a call of an own operator is one only beside the program
    for more in WHOLE:
        trees = more(trees)
    forced = trees.modules.forced
    (facts, findings), value = checked(tuple(trees), [(trees[-1].items[1].path, goes_to)] if goes_to else []), trees[-1].items[1]
    places = environment_places(facts)
    for p in [n.path for n in facts.notes.get('zone-reads', [])]:        # the script says the time zone itself (74-time)
        places.remove(p)
    if found_in(value, places, facts):
        raise ValueError(f'{said} liest, hat Zustand oder wirkt und ist kein Wert des Drehbuchs')
    unseen = [code for code, p, word, m in forced if code != LIBRARY and meant_here(p, node_at(facts, p).text, facts)]
    for code in unseen + [f.code for f in findings if f.line == line.line]:     # the line of a script is a comment of the program
        raise ValueError(f'{said} hat den Befund {code} und ist kein Wert des Drehbuchs')
    for open_ in [f'{LIBRARY}: {word} in Zeile {line.line}' for code, p, word, m in forced if code == LIBRARY] + facts.undetermined:
        if open_ not in own and open_ not in [f'{LIBRARY}: Operator {head} in Zeile {line.line}' for head in ONLY_IN_SCRIPT]:
            box, _, what = open_.partition(': ')
            not_modelled(box, what)
    for a in atoms(value):
        if is_name(a) and is_prefixed(a.text):            # so the reader leaves a word of a module that does not belong to the program
            raise ValueError(f'{said} nennt mit {a.text} ein Modul, das nicht zum Programm gehört, und ist kein Wert des Drehbuchs')
    said_now = tried(evaluate, trees[-1].items[1], defined_env(islands.trees), Run({}, {}, types=types_of(trees), island=turn_of(islands, 'show', line.k, ())))
    if isinstance(said_now, NoValue):
        raise ValueError(f'{said} hat keinen Wert und ist kein Wert des Drehbuchs')
    return finite_in_script(line, said_now)


def finite_in_script(line, value):
    """A value of the script, which the tool refuses where a number in it is not finite (SRC-33)."""
    if not GUARD['finite'](value):
        raise ValueError(f'Zeile {line.line}: {text_of(line.written)} ist nicht endlich und kein Wert des Drehbuchs')
    return value


def behind(trees, value):
    """The value as one more expression after the program."""
    return placed(Seq('(', (Atom('do', value.line), value), value.line), (len(trees),))


def checked(trees, places=()):
    """The facts of the trees and the findings of every rule, as check in 90-program has them. places: (the path of the
    value of a line, the type of its place) for said_by_its_place."""
    facts = gather(trees, {'place-of-a-line': places})
    return facts, [f for rule in RULES.values() for f in rule(facts)]


BEGUN.append(begin_script)
```

Der Prüfer liest einen Wert wie einen Ausdruck des Programms in der Zeile des Drehbuchs. Was liest, Zustand hat oder wirkt, auch im Körper eines Operators, den der Wert aufruft, und was einen Befund hat, ist kein Wert des Drehbuchs, und das Werkzeug lehnt die Zeile ab; was der Prüfer an ihm offen lässt, hält den Lauf an. Rechnet der Wert nur, gilt er, auch mit Formen und Operatoren des Programms:

```pycon
>>> island_values('(defop doppelt [(x Float)] -> Float (* 2.0 x))\n(Control c :default 0.0)\n(control c)\n;; @ 1 c (let [h 0.125] (doppelt h))', 'main', 2)
[0.0, 0.25]
```

Auch ein eigenes Rechenzeichen rechnet im Wert ([[84-own-signs]]):

```fuga clean value=1.0,5.0
(defrecord Punkt (x Float))
(defop + [(p Punkt) (q Punkt)] -> Punkt (Punkt :x (+ p.x q.x)))
(defop breite [(p Punkt)] -> Float p.x)
(Control c :default 1.0)
(control c)
;; @ 1 c (breite (+ (Punkt :x 2.0) (Punkt :x 3.0)))
```

Eine Kette `|>` steht im Wert für ihren Aufruf ([[DEFOP-31]]), auch als Argument eines Operators, den das Programm definiert:

```fuga clean value=0.0,6.0
(defop doppelt [(x Float)] -> Float (* 2.0 x))
(Control c :default 0.0)
(control c)
;; @ 1 c (doppelt (|> 2.0 (+ 1.0)))
```

Auch eine Kette in einer Kette steht dort für ihren Aufruf:

```fuga clean value=0.0,12.0
(defop doppelt [(x Float)] -> Float (* 2.0 x))
(Control c :default 0.0)
(control c)
;; @ 1 c (doppelt (|> (|> 2.0 (+ 1.0)) (* 2.0)))
```

Ebenso steht ein `cond` im Wert für seine Treppe aus `if` ([[COND-01]]), auch in einer Kette:

```fuga clean value=0.0,8.0
(defop doppelt [(x Float)] -> Float (* 2.0 x))
(Control c :default 0.0)
(control c)
;; @ 1 c (doppelt (|> 1.0 (+ (cond (false 1.0) (true 3.0) :else 2.0))))
```

Auch die Zone des Rechners liest ein Wert, wo das Drehbuch sie davor nennt ([[74-time]]), denn dann steht sie darin:

```fuga clean value=0.0,3600.0
(Control dauer :default 0.0)
(control dauer)
;; @ 0 wall-clock 2026-12-22T19:47:21+01:00
;; @ 0 dauer (seconds (- (wall-time 2026-12-24 18:00) (wall-time 2026-12-24 17:00)))
```

Welches Modul die Namen im Wert liest, sagt [[ADR-0186]], auch für einen Namen mit Vorsatz ([[MOD-21]]):

> Die Namen im Wert einer Zeile des Drehbuchs liest das Modul, in dessen Text die Zeile steht. Einen Namen, den es nicht sieht, liest das Modul, in dem steht, was die Zeile nennt: das Gerät, die Quelle, die Island oder das Control.

Das Gerät, die Quelle, die Island, das Control oder den Trigger selbst nennt die Zeile mit seinem Namen im Programm ([[MOD-15]]):

```fuga clean value=0.0,2.0,3.0
(module haupt)
(use formel)
(use rot :as r)
(Control hell :default 0.0)
(control hell)
;; @ 1 hell (doppelt 1.0)
;; @ 3 hell (r/doppelt 1.0)
;; ---
(module formel)
(defop doppelt [(x Float)] -> Float (* 2.0 x))
;; ---
(module rot)
(defop doppelt [(x Float)] -> Float (* 3.0 x))
```

```fuga clean value=0.0,0.5
(module haupt)
(use formel)
(Control hell :default 0.0)
(control hell)
;; ---
(module formel)
(use halbe)
;; @ 1 hell (halb 1.0)
;; ---
(module halbe)
(defop halb [(x Float)] -> Float (* 0.5 x))
```

```pycon
>>> island_values(Block('(use rot :as r)\n(Control hell :default 0.0)\n(control hell)\n;; @ 1 hell (doppelt 1.0)\n;; ---\n(module rot)\n(defop doppelt [(x Float)] -> Float (* 3.0 x))'), 'main', 2)
Traceback (most recent call last):
    ...
ValueError: Zeile 4: (doppelt 1.0) hat den Befund E-NAME-07 und ist kein Wert des Drehbuchs
>>> island_values(Block('(use rot :as r)\n(Control hell :default 0.0)\n(control hell)\n;; @ 1 hell (let [doppelt 0.5] doppelt)\n;; ---\n(module rot)\n(defop doppelt [(x Float)] -> Float (* 3.0 x))'), 'main', 2)
[0.0, 0.5]
>>> island_values(Block('(use rot)\n(Control hell :default 0.0)\n(control hell)\n;; @ 1 hell (doppelt 1.0)\n;; ---\n(module rot)\n(defop doppelt [(x Float)] -> Float (* 3.0 x))'), 'main', 2)
[0.0, 3.0]
```

Einen Record eines Wurzelmoduls ohne Namen ([[MOD-32]]) sieht kein anderes Modul; hinter dem letzten Modul nennt ihn die Zeile, weil das Gerät in der Wurzel steht:

```fuga clean value=[],[],[2.0],[],[3.0]
(use formel)
(defrecord Person (name String) (x Float))
(OscIn s :port 9000 :out [(ort (Events Person))])
(for-each [p (port s ort)] (doppelt p.x))
;; ---
(module formel)
(defop doppelt [(x Float)] -> Float (* 2.0 x))
;; @ 2 s ort (Person :name "a" :x 1.0)
;; @ 6 s ort (Person :name "b" :x 1.5)
```

Ebenso einen, den sein Modul für sich behält ([[MOD-26]]):

```fuga clean value=0,0,1,0
(module haupt)
(use technik)
(gesehen)
;; ---
(module technik :private [Person])
(defrecord Person (name String) (x Float))
(OscIn s :port 9000 :out [(ort (Events Person))])
(defop gesehen [] -> Int (count (port s ort)))
;; ---
(module zuletzt)
;; @ 2 s ort (Person :name "a" :x 1.0)
```

In einem Wert kann beides stehen, ein Name, den das Modul der Zeile sieht, und einer, den nur das Modul des Geräts sieht:

```fuga clean value=0,0,1,0
(use personen)
(defrecord Gruppe (wer Person))
(OscIn s :port 9000 :out [(g (Events Gruppe))])
(count (port s g))
;; ---
(module personen)
(defrecord Person (x Float))
;; ---
(module zuletzt)
(use personen :as p)
;; @ 2 s g (Gruppe :wer (p/Person :x 1.0))
```

Für den Inhalt einer Datei und für eine Island gilt das wie für ein Gerät, und ein Kürzel liest das Modul, das es kennt:

```fuga clean value=0.0,0.0,1.0
(use formel)
(defrecord Person (x Float))
(File daten :file "a.json" :type Person :else (Person :x 0.0) :watch true)
(let [p (file daten)] p.x)
;; ---
(module formel)
;; @ 2 daten (Person :x 1.0)
```

```fuga clean value=0,0,1,1
(use formel)
(defrecord Person (x Float))
(defisland welt :tick 120
  :in [(leute (Events Person))] :out [(anzahl Int :init 0)]
  (let [z (+ (prev z 0) (count leute))] (send z -> anzahl)))
(port welt anzahl)
;; ---
(module formel)
;; @ 2 welt leute (Person :x 1.0)
```

```fuga clean value=0.0,3.0
(use eins :as r)
(Control hell :default 0.0)
(control hell)
;; ---
(module eins)
(defop drei [(x Float)] -> Float (* 3.0 x))
;; ---
(module zuletzt)
;; @ 1 hell (r/drei 1.0)
```

Sieht das Modul der Zeile den Namen, meint er, was er dort meint, auch wenn das Modul des Controls unter ihm etwas anderes hat; und ein Name, den der Wert selbst bindet, bleibt, was er dort ist:

```fuga clean value=0.0,0.5
(module haupt)
(use formel)
(Control hell :default 0.0)
(defop halb [(x Float)] -> Float (* 0.25 x))
(control hell)
;; ---
(module formel)
(use halbe)
;; @ 1 hell (halb 1.0)
;; ---
(module halbe)
(defop halb [(x Float)] -> Float (* 0.5 x))
```

```fuga clean value=0.0,1.5
(module haupt)
(use formel)
(Control hell :default 0.0)
(defop halb [(x Float)] -> Float (* 0.25 x))
(control hell)
;; ---
(module formel)
;; @ 1 hell (let [halb 0.5] (+ halb 1.0))
```

Was das Modul des Controls unter dem Namen meint, gilt ganz, auch wo das Modell es nicht kennt oder der Checker es nicht zulässt; und was keines der beiden sieht, bleibt ein Fehler:

```pycon
>>> island_values(Block('(use core :as c)\n(Control hell :default 0.0)\n(control hell)\n;; ---\n(module zuletzt)\n;; @ 1 hell (c/glow 1.0)'), 'main', 2)
Traceback (most recent call last):
    ...
NotModelled: library: c/glow in Zeile 6
>>> island_values(Block('(use core :as x)\n(Control zahl :default 0)\n(control zahl)\n;; ---\n(module zuletzt)\n;; @ 1 zahl (count x/pi)'), 'main', 2)
Traceback (most recent call last):
    ...
ValueError: Zeile 6: (count x/pi) hat den Befund E-TYP-07 und ist kein Wert des Drehbuchs
```

Was ein Modul sieht, hängt nicht daran, ob das Programm es und seine Module erreicht ([[MOD-33]]). `zuletzt` benutzt `fern`, und `fern` hat kein `halb`; also liest das Modul des Controls den Namen, und nicht die Wurzel, in der auch eines steht:

```fuga clean value=0.0,0.25
(use technik)
(defop halb [(x Float)] -> Float (* 0.75 x))
(control hell)
;; ---
(module technik :private [halb])
(Control hell :default 0.0)
(defop halb [(x Float)] -> Float (* 0.25 x))
;; ---
(module fern)
;; ---
(module zuletzt)
(use fern :as f)
;; @ 1 hell (halb 1.0)
```

Hat `fern` eines, meint die Zeile dieses. Es gehört nicht zum Programm, und das Modell hält an:

```fuga clean open=library
(use technik)
(control hell)
;; ---
(module technik)
(Control hell :default 0.0)
(defop halb [(x Float)] -> Float (* 0.25 x))
;; ---
(module fern)
(defop halb [(x Float)] -> Float (* 0.75 x))
;; ---
(module zuletzt)
(use fern)
;; @ 1 hell (halb 1.0)
```

Ebenso, wenn es in dem Modul der Zeile selbst steht und das Programm dieses nicht erreicht. Benutzt die Wurzel es, rechnet die Zeile damit:

```fuga clean open=library
(defop halb [(x Float)] -> Float (* 0.25 x))
(Control hell :default 0.0)
(control hell)
;; ---
(module zuletzt)
(defop halb [(x Float)] -> Float (* 0.75 x))
;; @ 1 hell (halb 1.0)
```

```fuga clean value=0.0,0.75
(use zuletzt)
(defop halb [(x Float)] -> Float (* 0.25 x))
(Control hell :default 0.0)
(control hell)
;; ---
(module zuletzt)
(defop halb [(x Float)] -> Float (* 0.75 x))
;; @ 1 hell (halb 1.0)
```

Die Namen der Bibliothek sieht jedes Modul ([[MOD-05]]), auch eines, das niemand erreicht. `max` ist dort nicht das der Wurzel:

```fuga clean value=0.0,2.0
(defop max [(a Float) (b Float)] -> Float (+ a b))
(Control hell :default 0.0)
(control hell)
;; ---
(module zuletzt)
;; @ 1 hell (max 1.0 2.0)
```

Ein Control ist kein Operator. Heißt im Modul der Zeile nur ein Control `halb`, sieht es den Operator dieses Namens nicht, und das Modul des Controls `hell` liest ihn:

```fuga clean value=0.0,0.25
(defop halb [(x Float)] -> Float (* 0.25 x))
(Control hell :default 0.0)
(control hell)
;; ---
(module zuletzt)
(Control halb :default 1.0)
;; @ 1 hell (halb 1.0)
```

```pycon
>>> island_values(Block('(use formel)\n(Control hell :default 0.0)\n(control hell)\n;; ---\n(module formel)\n(use halbe)\n;; ---\n(module halbe)\n(defop halb [(x Float)] -> Float (* 0.5 x))\n;; ---\n(module zuletzt)\n;; @ 1 hell (halb 1.0)'), 'main', 2)
Traceback (most recent call last):
    ...
ValueError: Zeile 12: (halb 1.0) hat den Befund E-NAME-07 und ist kein Wert des Drehbuchs
```

Steht die Zeile in einem Modul, das niemand erreicht, gehört ein Modul, das nur dieses benutzt, nicht zum Programm ([[MOD-33]]), und das Werkzeug lehnt ein Wort daraus ab:

```pycon
>>> island_values(Block('(Control hell :default 0.0)\n(control hell)\n;; ---\n(module nie)\n(use rot :as r)\n;; @ 1 hell (r/doppelt 1.0)\n;; ---\n(module rot)\n(defop doppelt [(x Float)] -> Float (* 3.0 x))'), 'main', 2)
Traceback (most recent call last):
    ...
ValueError: Zeile 6: (r/doppelt 1.0) nennt mit r/doppelt ein Modul, das nicht zum Programm gehört, und ist kein Wert des Drehbuchs
>>> island_values(Block('(Control hell :default 0.0)\n(control hell)\n;; ---\n(module nie)\n;; @ 1 hell 0.5'), 'main', 2)
[0.0, 0.5]
```

```pycon
>>> island_values('(use core :as c)\n(Control hell :default 0.0)\n(control hell)\n;; @ 1 hell (c/glow 1.0)', 'main', 2)
Traceback (most recent call last):
    ...
NotModelled: library: c/glow in Zeile 4
```

Ebenso ein Fall aus einem anderen Modul an einem Eingang:

```fuga clean value=0,0,0,1,0
(module haupt)
(use input :as in)
(defisland ohr :tick 60 :in [(notes (Events in/Note))] :out [(n Int :init 0)] (send (count notes) -> n))
(port ohr n)
;; @ 2 ohr notes (in/NoteOn 1 0.5)
;; ---
(module input)
(defenum Note (NoteOn (a Int) (b Float)))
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
>>> island_values('(Control c :default 0.0)\n(control c)\n;; @ 1 c (at! [1.0] 5)', 'main', 2)
Traceback (most recent call last):
    ...
ValueError: Zeile 3: (at! [1.0] 5) hat keinen Wert und ist kein Wert des Drehbuchs
>>> island_values('(Control c :default 0.0)\n(control c)\n;; @ 1 c (no-such-op 1.0)', 'main', 2)
Traceback (most recent call last):
    ...
NotModelled: library: Operator no-such-op in Zeile 3
```

Was der Prüfer im Programm selbst offen lässt, hält an keinem Wert des Drehbuchs an; den Lauf hält es erst an, wo er es erreicht:

```pycon
>>> island_values('(defop f [] -> Float (smooth 1.0))\n(Control c :default 0.0)\n(control c)\n;; @ 1 c 0.5', 'main', 2)
[0.0, 0.5]
```

Einen Wert, der nicht endlich ist, gibt das Drehbuch nicht (Z7 in [[ADR-0090]], [[SRC-33]]), gleich ob ein Literal zu Unendlich gerundet wird ([[NUM-10]]) oder eine Rechnung keinen endlichen Wert gibt:

```pycon
>>> island_values('(Control c :default 0.0)\n(control c)\n;; @ 1 c 340282356779733661637539395458142568448.0', 'main', 2)
Traceback (most recent call last):
    ...
ValueError: Zeile 3: 340282356779733661637539395458142568448.0 ist nicht endlich und kein Wert des Drehbuchs
>>> island_values('(Control c :default 0.0)\n(control c)\n;; @ 1 c (/ 1.0 0.0)', 'main', 2)
Traceback (most recent call last):
    ...
ValueError: Zeile 3: (/ 1.0 0.0) ist nicht endlich und kein Wert des Drehbuchs
```

![[SRC-33]]

Ein Fader, der einen Wert eines anderen Typs hat als der `:default`, hält an, auch wo sich der Typ erst in einem `Option` unterscheidet:

```fuga open=signatures
(Control c :default 0.5)
(control c)
;; @ 1 c true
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

Ein Eingang mit `:from` bekommt nichts aus dem Drehbuch; was dort eine Zeile hieße, sagt kein Satz:

```fuga open=show-engine
(defisland a :tick 60 :out [(x Int :init 0)] (send 1 -> x))
(defisland b :tick 60 :in [(x Int :from a)] x)
;; @ 1 b x 5
```
