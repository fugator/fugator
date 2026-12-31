---
type: rule
id: PORT-17
title: "Der Typ des Ports"
status: decided
decisions:
  - "[[ADR-0056]]"
---
# PORT-17 Der Typ des Ports

> Ein gesendeter Wert hat den Typ des Ports; gelesen wird der Typ des Ports, mit `:all` Events dieses Typs.

Aus Z10 ([[ADR-0056]]), mit kern 2 Nr. 8 und 9 und E15. Den Typ eines Ports nennt sein Eintrag im Kopf ([[PORT-01]]). Was ein Leser liest, bevor eine Nachricht da ist, ist ein `:init` ([[PORT-04]], [[PORT-09]]); weil gelesen wird, was der Typ des Ports sagt, hat auch jedes `:init` diesen Typ. Was nicht passt, ist `E-TYP-09`, wie an jeder Stelle außer einer Zelle ([[TYPE-04]], [[ADR-0063]]).

Der Ausgang `n` hat den Typ `Float`, und `1.0` passt dazu; auch eine `1` wäre dort 1.0, wie an einem Parameter ([[PORT-43]]):

```fuga clean value=0.0,1.0,1.0
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (send 1.0 -> n))
(port a n)
```

Ein `Bool` an diesem Ausgang ist ein Typfehler, in der Zeile des `send`, und wo ein Name steht, in dessen Zeile:

```fuga finding=E-TYP-09@2
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (send true -> n))
```

```fuga finding=E-TYP-09@4
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (let [x true]
    (send
      x
      -> n)))
```

```fuga finding=E-TYP-09@3
(defisland a :tick 60 :out [(b Bool :init false)]
  (send
    tick-rate
    -> b))
```

Auch ein Startwert hat den Typ des Ports. Einer von einem anderen passt nicht, am Ausgang wie am Leser:

```fuga finding=E-TYP-09@1
(defisland a :tick 60 :out [(n Float :init true)]
  (send 1.0 -> n))
```

```fuga finding=E-TYP-09@3
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (send 1.0 -> n))
(port a n :init false)
```

Was ein Leser vom Ausgang einer Island liest, hat den Typ des Ports. Im `if` ist deshalb auch die `1` ein `Float` ([[TYPE-04]], [[NUM-08]]), und `not` passt nicht:

```fuga clean value=1.0,1.0,1.0
(defisland a :tick 60 :out [(n Float :init 0.5)]
  (send 1.5 -> n))
(if false (port a n) 1)
```

```fuga finding=E-TYP-09@3
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (send 1.0 -> n))
(not (port a n))
```

Ein Port trägt jeden Typ, den das Modell kennt: ein Enum ([[56-records]]), ein `Option` mit einem Record ([[LIB-44]]), eine Liste von Records, eine Dauer ([[TIME-01]]):

```fuga clean value=0,1,1
(defenum Betrieb (Standby) (Show))
(defisland logik :tick 60 :out [(b Betrieb :init (Standby))]
  (send (Show) -> b))
(match (port logik b) ((Standby) 0) ((Show) 1))
```

```fuga clean value=0.0,2.5,2.5
(defrecord Sprung (hoehe Float))
(defisland a :tick 60 :out [(s (Option Sprung) :init (None))]
  (send (Some (Sprung :hoehe 2.5)) -> s))
(match (port a s) ((None) 0.0) ((Some x) x.hoehe))
```

```fuga clean value=0,2,2
(defrecord Stroke (breite Float))
(defisland welt :tick 60 :out [(strokes (List Stroke) :init [])]
  (send [(Stroke :breite 1.0) (Stroke :breite 2.0)] -> strokes))
(count (port welt strokes))
```

```fuga clean value=0.5,1.5,1.5
(defisland a :tick 60 :out [(d Duration :init (seconds 0.5))]
  (send (seconds 1.5) -> d))
(seconds (port a d))
```

Was ein Wert von seinem Typ offen lässt, sagt der Port, auch wo `show` ihn schickt, also in einer Zeile des Drehbuchs ([[72-sources]]). `(None)` ist hier ein `(Option Float)`, `(Err 4)` ein `(Result Float Int)`, und in Tick 2 ist keine Taste mehr unten:

```fuga clean value=1,1,0
(defisland a :tick 60 :in [(s (Option Float) :init (Some 0.0))] :out [(n Int :init 1)]
  (send (match s ((Some x) 1) ((None) 0)) -> n))
(port a n)
;; @ 1 a s (None)
```

```fuga clean value=0,0,4
(defisland a :tick 60 :in [(s (Result Float Int) :init (Ok 1.0))] :out [(n Int :init 0)]
  (send (match s ((Ok x) 0) ((Err e) e)) -> n))
(port a n)
;; @ 1 a s (Err 4)
```

```fuga clean value=0,1,0
(use input)
(Keyboard tasten)
(count (port tasten held))
;; @ 1 tasten held ["a"]
;; @ 2 tasten held []
```

`:all` gibt Events vom Typ des Ports; `count` zählt sie (Z4):

```fuga clean value=0,2,2
(defisland a :tick 120 :out [(n Int :init -1)]
  (let [k (+ (prev k -1) 1)] (send k -> n)))
(count (port a n :read :all))
```

An einen Event-Port sendet eine Island Events vom Typ, den er nennt, hier `Note`; eine Zahl ist dort ein Typfehler:

```fuga clean value=0,2,2
(defrecord Note (hoehe Int))
(defisland klang :tick 120 :out [(noten (Events Note))]
  (send (Note :hoehe 60) -> noten))
(count (port klang noten))
```

```fuga finding=E-TYP-09@3
(defrecord Note (hoehe Int))
(defisland klang :tick 120 :out [(noten (Events Note))]
  (send 60 -> noten))
```

Ein Leser liest dort Events dieses Typs: Ein `for-each` kennt die Felder von `n`, und ohne eine Nachricht gibt `sum` 0.0 ([[COLL-50]]):

```fuga clean value=0.0,1.0,1.0
(defrecord Note (lautheit Float))
(defisland klang :tick 120 :out [(noten (Events Note))]
  (send (Note :lautheit 0.5) -> noten))
(sum (for-each [n (port klang noten)] n.lautheit))
```

```fuga finding=E-TYP-11@4
(defrecord Note (lautheit Float))
(defisland klang :tick 120 :out [(noten (Events Note))]
  (send (Note :lautheit 0.5) -> noten))
(sum (for-each [n (port klang noten)] n.hoehe))
```

Der Name eines Eingangs hat den Typ dessen, was er liest ([[PORT-20]]); hier ist `b` im Körper von `licht` ein `Betrieb`:

```fuga clean value=0.0,0.0,1.0
(defenum Betrieb (Standby) (Show))
(defisland logik :tick 60 :out [(b Betrieb :init (Standby))]
  (send (Show) -> b))
(defisland licht :tick 60 :in [(b Betrieb :from logik)] :out [(hell Float :init 0.0)]
  (send (match b ((Standby) 0.0) ((Show) 1.0)) -> hell))
(port licht hell)
```

```fuga finding=E-TYP-09@4
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (send 1.0 -> n))
(defisland b :tick 60 :in [(n Float :from a)] :out [(m Bool :init false)]
  (send (not n) -> m))
```

Auch das `:init` eines Eingangs hat den Typ des Ports:

```fuga finding=E-TYP-09@3
(defisland a :tick 60 :out [(n Float)]
  (send 1.0 -> n))
(defisland b :tick 60 :in [(n Float :from a :init true)]
  (nothing))
```

```fuga finding=E-TYP-09@2
(Control c :default 0.5)
(defisland a :tick 60 :in [(c Float :from show :init (+ 1 true))]
  (nothing))
```

Nennt ein Eingang einen anderen Typ als der Port, den er liest, ist das ein Typfehler ([[PORT-42]]).

Der Typ im Eintrag ist ein Typ wie jeder, auch wenn niemand den Port liest; einer `List` fehlt hier ihr Argument ([[TYPE-09]]):

```fuga finding=E-TYP-03@1
(defisland a :tick 60 :out [(xs (List))]
  (nothing))
```

Einen Port, dessen Typ eine Funktion ist, kennt das Modell nicht; dort hält es an (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
(defisland a :tick 60 :out [(f (Fn [Int] Int) :init (fn [x] x))]
  (nothing))
0
```

Sendet `main` ein Loch, trägt der Port einen Typ, den noch nichts festlegt; dann passt jeder Startwert ([[TYPE-35]]):

```fuga clean value=0 unfinished=1
(send _ -> p)
(port main p :init 0)
```

## Modell

Den Typ eines Ports liest der Prüfer der Typen aus seinem Eintrag, wie den eines Parameters ([[54-types]]), einmal je Eintrag; ein Event-Port hat den Typ `(Events T)`, und ein Wert, den eine Island an ihn sendet, ist ein Event vom Typ `T`. Diesen Typ gibt er einem Leser, der einen Ausgang einer Island des Programms liest, mit `:read :all` als `(Events T)`; der Name eines Eingangs hat ebenso den Typ, den sein eigener Eintrag nennt, denn das ist der des Ports ([[PORT-20]], [[PORT-42]], [[SRC-08]]); wohin Events kommen dürfen, sagt [[61-ports]]. Am Wert eines `send` an einen eigenen Ausgang und am `:init` eines Wert-Ports erwartet er den Typ des Ports ([[PORT-43]]); was nicht passt, ist `E-TYP-09` ([[TYPE-04]]). In einem Programm, das Events liest, wartet die Prüfung der Zelle eines `prev`, bis alles, was das Programm sonst mit dem Wert tut, dessen Typ bestimmt hat, denn über Events meldet [[PREV-13]] das `prev`. Nennt ein Kopf zwei Ausgänge gleich, ist das `E-NAME-02` ([[PORT-02]]), und ihr Typ sagt nichts. Ein Funktionstyp an einem Port hält das Modell an. Ein Control hat den Typ seines `:default` ([[SRC-25]]). Was `port` von einem Gerät liest, hat den Typ, den dessen Art oder dessen Eintrag nennt ([[86-devices]]). Was `port` von `main` oder einem Trigger liest, hat für ihn jeden Typ, und das `:init` an einem solchen Leser prüft er wie jeden Ausdruck. Sind es Events, weiß er das, nur nicht, wovon; ein `for-each` darüber gibt also wieder Events ([[EACH-03]]), hier neben den Events eines Ports:

```fuga clean value=0,0,1,1
(Trigger los)
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(defisland a :tick 60 :in [(los (Events Unit) :from los) (e (Events Int) :from takt)] :out [(n Int :init 0)]
  (send (count (merge (for-each [x los] 1) e)) -> n))
(port a n)
```

```fuga clean value=0,0,2,2
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(defisland a :tick 60 :out [(n Int :init 0)]
  (send (count (merge (for-each [x (port main p :read :all)] x) (port takt e))) -> n))
(send 1 -> p)
(port a n)
```

Hier legt erst das erste `send` fest, dass `xs` eine Liste von `Punkt` ist; damit ist `p.x` ein `Float` und die `1` daneben auch ([[NUM-07]]):

```fuga clean value=0.5,0.0,0.0
(defrecord Punkt (x Float))
(defisland a :tick 60 :out [(ps (List Punkt) :init []) (n Float :init 0.5)]
  (let [xs []
        s  (sum (for-each [p xs] (+ p.x 1)))]
    (send xs -> ps)
    (send s -> n)))
(port a n)
```

```python
def port_type(entry, t):
    """The type of the port an entry writes, read once per entry (PORT-17); a function type stops the model."""
    types, port = t.facts.notes.setdefault('port-types', {}), (entry.node.path, entry.name.text)    # a device has several
    if port not in types:
        typ = type_from(entry.type, t)
        if has_function(typ):
            leave_open(t.facts, 'signatures', f'der Port {entry.name.text} in Zeile {entry.node.line} hat einen Funktionstyp')
            typ = ANY
        types[port] = typ
    return types[port]


def value_type(entry, t):
    """The type of one value a send gives the port: of an event port, of one event."""
    typ = resolved(port_type(entry, t))
    if not is_events(entry):
        return typ
    return typ.args[0] if typ.args else ANY               # none where the checker does not know the type


def read_type(port, pairs):
    """What a read of a port of this type gives: a value of it, with :read :all events of it; behind a word no reader
    knows (DATA-47) any type."""
    how = option(pairs, ':read')
    if how is not None and text_of(how) not in (':latest', ':interpolated', ':all', '_'):
        return ANY
    return Con('Events', (port,)) if all_read(pairs) and not of_events(port) else port


def of_events(typ):
    return isinstance(typ, Con) and typ.name == 'Events'


def heads_of(t):
    return heads_in(t.facts)


def island_output(names, t):
    """The entry of the output a (port q n) reads, where q is an island of the program or a device; None otherwise."""
    q, n = names
    head = heads_of(t).get(q.text)
    return device_output(q.text, n.text, t) if head is None else own_output(head, n.text)


def device_output(device, name, t):
    """The entry of the output of a device; None where it has none of this name."""
    return output_of(heads_of(t), device, name) if device in heads_of(t).devices else None


def own_output(head, name):
    """The entry of the output of this name; None where the head names none, or two (E-NAME-02): then its type says nothing."""
    found = [e for e in entries(head, ':out') if e.name.text == name]
    return found[0] if len(found) == 1 else None


def own_port_type(node, got, t):
    """A send to an own output of an island: at its value the type of one value of the port is expected (PORT-43)."""
    entry = next((own_output(head, node.items[3].text) for n, head in t.facts.notes.get('own-sends', []) if n is node), None)
    if entry is not None:
        t.expect(value_type(entry, t), got, node.items[1], f'was die Island an {entry.name.text} sendet')


def init_type(port, init, what, t):
    """At an :init the type of its port is expected (PORT-43); at events none stands (PORT-21), and its type says
    nothing more."""
    got = type_of(init, t)
    if not of_events(port):
        t.expect(port, got, init, what)


def type_entries(t):
    """The type of each output is read, and its :init has it; the name of an input has the type its entry names, which
    is that of the port it reads (PORT-42), and its :init has it too (PORT-20)."""
    for node in t.facts.notes.get('islands', []):
        for e in entries(island_head(node), ':out'):
            entry_init(port_type(e, t), e, t)
    for b, e in t.facts.notes.get('inputs', []):
        source = input_source(heads_of(t), island_head(tree_at(t.facts, b.place)).name.text, e)
        port = port_type(e, t) if type_of_source(source, e, t) else ANY    # after a finding neither the name nor the :init says more
        t.own[b] = read_type(port, e.options)
        entry_init(port, e, t)


def entry_init(port, e, t):
    if e.get(':init') is not None:
        init_type(port, e.get(':init'), f'das :init von {e.name.text}', t)


DEFINE.append(type_entries)
CONTROL_TYPES = []                                        # the function(name, typing) -> the type of the Control of this name (72-sources)
SOME_EVENTS = Con('Events', (ANY,))                       # what a reader reads as events where the checker does not know their type


def reads_events(t):
    """Does the program read events, with port or at an input?"""
    if 'reads-events' not in t.facts.notes:
        t.facts.notes['reads-events'] = (any(events_read(n, heads_of(t)) for n in t.facts.notes.get('port-reads', []))
                                         or any(is_events(e) or all_read(e.options) for b, e in t.facts.notes.get('inputs', [])))
    return t.facts.notes['reads-events']


READS_EVENTS.append(reads_events)
```

Im Lauf hält ein Port Werte jedes Typs, den das Modell kennt: `Int`, `Float`, `Bool`, `String` und `Unit`, Records und Enums des Programms ([[56-records]]), Listen und Events davon; was ein späteres Kapitel von einem Typ der Bibliothek kennt, trägt es in `HOLDS` ein. Ein Wert, den der Prüfer der Typen nicht sah, weil das Drehbuch ihn schickt ([[SRC-08]]), kann einen anderen Typ haben als der Port, und einen Port, dessen Typ es nicht kennt, kann das Modell nicht prüfen; dort hält es an. Hier schickt das Drehbuch an den ersten Port eine Zahl statt eines `Punkt`, an den zweiten eine Liste mit einer Zahl:

```fuga clean open=signatures ticks=2
(defrecord Punkt (x Int))
(defisland a :tick 60 :in [(p Punkt :init (Punkt :x 0))] :out [(n Int :init 0)]
  (send p.x -> n))
(port a n)
;; @ 1 a p 7
```

```fuga clean open=signatures ticks=2
(defrecord Punkt (x Int))
(defisland a :tick 60 :in [(ps (List Punkt) :init [])] :out [(n Int :init 0)]
  (send (count ps) -> n))
(port a n)
;; @ 1 a ps [7]
```

Was ein Leser liest, der für den Prüfer jeden Typ hat, prüft er mit dem Typ, den es hätte ([[61-ports]]). Hier ist der Wert, den `a` von `main` liest, ein `Float` in einem Feld vom Typ `Int`:

```fuga clean open=signatures ticks=2
(defrecord Punkt (x Int))
(defisland a :tick 60 :out [(ps (List Punkt) :init [])]
  (send [(Punkt :x (port main p :init 0.5))] -> ps))
(send 0.5 -> p)
(count (port a ps))
```

Ein Ausgang von `main` hat keinen Eintrag, der einen Typ nennt; bis der Prüfer den Typ dessen kennt, was ein Leser von `main` liest ([[PORT-34]]), trägt er nur die Typen aus `KINDS`, und an einem Record hält das Modell an:

```fuga clean open=signatures ticks=2
(defrecord Punkt (x Int))
(defisland b :tick 60 :in [(p Punkt :from main :init (Punkt :x 0))] :out [(n Int :init 0)]
  (send p.x -> n))
(send (Punkt :x 1) -> p)
(port b n)
```

```python
KINDS = {'Int': int, 'Float': float, 'Bool': bool, 'String': str, 'Unit': Unit}    # the values of these types, as the model holds them
HOLDS = {'List': lambda value, args, holds: isinstance(value, Items) and every_of(holds(v, args[0]) for v in value)}
                          # name of a type of the library -> function(value, arguments, holds): has the value this type (chapters 73, 74)


def carried(entry):
    """The type of one value of a port, as it is written; the whole where Events does not name one type."""
    return entry.type.items[1] if is_events(entry) and len(entry.type.items) == 2 else entry.type


def port_kind(entry):
    """The kind of the values of a port; None where it is none of KINDS."""
    return KINDS.get(text_of(carried(entry)))


def of_port(entry, value, what, trees):
    """The value, where it has the type of the port; else the model stops. trees: those whose records and enums the
    port carries; None for a port of main, which carries only KINDS (carried_from)."""
    if text_of(carried(entry)) == ANY.name:               # it carries what a hole gives: which type, nothing says yet (TYPE-06)
        return value
    if (type(value) is not port_kind(entry)) if trees is None else holds(value, carried(entry), program_types(trees)) is not True:
        not_modelled('signatures', f'{what}: {show_value(value)} an den Port {entry.name.text} vom Typ {text_of(entry.type)}')
    return value


def carried_from(sender, islands):
    """For of_port: the trees of the program; None for main, whose readers have any type for the checker (PORT-34)."""
    return None if sender == 'main' else islands.trees


@functools.lru_cache(maxsize=32)
def program_types(trees):
    return defined(trees)


def holds(value, typ, found):
    """Has the value the type written there? None where the model does not know the type. found: the records and
    enums of the program, which come before a type of the library of the same name."""
    head, args = (typ.text, ()) if is_name(typ) else (typ.items[0].text, typ.items[1:])
    if head in found.records and not args:
        fields = found.records[head][1]
        return isinstance(value, Record) and value.name == head and every_of(holds(v, f[1], found) for f, (_, v) in zip(fields, value.fields))
    if head in found.enums and not args:
        payload = found.enums[head][1].get(value.name) if isinstance(value, Case) else None
        return payload is not None and len(payload) == len(value.payload) and every_of(holds(v, p, found) for p, v in zip(payload, value.payload))
    if head in KINDS and not args:
        return type(value) is KINDS[head]
    if head in HOLDS:
        return HOLDS[head](value, args, lambda v, a: holds(v, a, found))
    return None


def has_type(value, text, trees):
    """Has the value the type that is shown so? None where the model does not know the type."""
    return holds(value, type_shown(text), program_types(trees))


def type_shown(text):
    """The form of a type that is shown so (show_type). A name in it may carry the braces with its module (70-modules), at
    which the reader would end the name."""
    forms = [('', [])]
    for bracket in '()[]':
        text = text.replace(bracket, f' {bracket} ')
    for word in text.split():
        if word in CLOSING:
            forms.append((word, []))
        elif word in CLOSING.values():
            opened, items = forms.pop()
            forms[-1][1].append(Seq(opened, tuple(items), None))
        else:
            forms[-1][1].append(Atom(word, None))
    return forms[0][1][0]


def type_of_value(value, trees):
    """The type a value has, open where it leaves it open, such as that of the elements of an empty list; None where the
    model does not know it."""
    def has(part, typ):
        of_part = type_of_value(part, trees)
        return of_part is not None and unify(typ, of_part, [])
    found = program_types(trees)
    for name in (*KINDS, *LIBRARY_TYPES, *found.records, *found.enums):
        if holds(value, Atom(name, None), found):
            return LIBRARY_TYPES.get(name, Con(name))
    for heads, n in ((WITH_TWO_TYPES, 2), (WITH_ONE_TYPE, 1)):        # Result stands in both (LEFT_OUT)
        for head in heads:
            args = tuple(Var(None, False) for _ in range(n))
            if head in HOLDS and HOLDS[head](value, args, has):
                return Con(head, args)
    return None


def every_of(answers):
    """False if one is False, else None if one is None, else True."""
    answers = list(answers)
    return False if False in answers else None if None in answers else True
```
