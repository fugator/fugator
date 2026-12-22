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

Der Ausgang `n` hat den Typ `Float`. Ob die `1` dort ein `Float` ist, wie an einem Parameter ([[NUM-08]]), oder ein Typfehler, wie das Beispiel zu Z10 in [[ADR-0056]] sagt, fragt [[NR-136]]:

```fuga clean open=NR-136
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (send 1 -> n))
```

```fuga clean value=0.0,1.0,1.0
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (send 1.0 -> n))
(port a n)
```

Ein `Bool` an diesem Ausgang ist ein Typfehler:

```fuga finding=E-TYP-09@2
(defisland a :tick 60 :out [(n Float :init 0.0)]
  (send true -> n))
```

Auch ein Startwert am Leser hat den Typ des Ports; ob die `0` dort 0.0 ist, fragt wieder [[NR-136]]:

```fuga clean open=NR-136
(defisland a :tick 60 :out [(n Float)]
  (send 1.0 -> n))
(port a n :init 0)
```

Ein `:init` einer anderen Art passt nicht, am Ausgang wie am Leser:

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

Der Name eines Eingangs hat den Typ dessen, was er liest ([[PORT-20]]); hier ist `b` im Körper von `licht` ein `Betrieb`:

```fuga clean value=0.0,0.0,1.0
(defenum Betrieb (Standby) (Show))
(defisland logik :tick 60 :out [(b Betrieb :init (Standby))]
  (send (Show) -> b))
(defisland licht :tick 60 :in [(b Betrieb :from logik)] :out [(hell Float :init 0.0)]
  (send (match b ((Standby) 0.0) ((Show) 1.0)) -> hell))
(port licht hell)
```

Nennt ein Eingang einen anderen Typ als der Ausgang, den er liest, fragt [[NR-135]], was gilt. Einen Port, dessen Typ eine Funktion ist, kennt das Modell nicht; dort hält es an (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
(defisland a :tick 60 :out [(f (Fn [Int] Int) :init (fn [x] x))]
  (send (fn [x] (+ x 1)) -> f))
```

## Modell

Den Typ eines Ports liest der Prüfer der Typen aus seinem Eintrag, wie den eines Parameters ([[54-types]]), einmal je Eintrag; ein Event-Port hat den Typ `(Events T)`, und ein Wert, den eine Island an ihn sendet, ist ein Event vom Typ `T`. Den Typ eines Wert-Ports gibt er einem Leser, der einen Ausgang einer Island des Programms liest, und dem Namen eines Eingangs, der von einer Island liest oder an den die Show sendet ([[PORT-20]], [[SRC-08]]). Was ein Leser als Events liest, von einem Event-Port oder mit `:read :all`, hat für ihn jeden Typ; wohin Events kommen dürfen, prüft [[61-ports]]. Am Wert eines `send` an einen eigenen Ausgang und an jedem `:init` erwartet er den Typ des Ports; was nicht passt, ist `E-TYP-09` ([[TYPE-04]]), und wo dort eine Zahl ohne Punkt auf ein `Float` trifft, hält das Modell an ([[NR-136]]). Ein Funktionstyp an einem Port hält das Modell an, ebenso ein Eingang, der einen anderen Typ nennt als der Port, den er liest ([[NR-135]]). Was ein Leser von `main`, von `show`, von einem Control, einem Trigger oder einem Gerät liest, hat für den Prüfer jeden Typ; das sagt [[72-sources]] nicht.

```python
def port_type(entry, t):
    """The type of the port an entry writes, read once per entry (PORT-17); a function type stops the model."""
    types = t.facts.notes.setdefault('port-types', {})
    if entry.node.path not in types:
        typ = type_from(entry.type, t)
        if has_function(typ):
            leave_open(t.facts, 'signatures', f'der Port {entry.name.text} in Zeile {entry.node.line} hat einen Funktionstyp')
            typ = ANY
        types[entry.node.path] = typ
    return types[entry.node.path]


def value_type(entry, t):
    """The type of one value a send gives the port: of an event port, of one event."""
    typ = resolved(port_type(entry, t))
    if not is_events(entry):
        return typ
    return typ.args[0] if isinstance(typ, Con) and typ.name == 'Events' and len(typ.args) == 1 else ANY


def read_type(entry, pairs, t):
    """What a read of a value port gives: its type; events have any type."""
    return ANY if is_events(entry) or all_read(pairs) else port_type(entry, t)


def heads_of(t):
    if 'island-heads' not in t.facts.notes:
        t.facts.notes['island-heads'] = island_heads(t.facts.top)
    return t.facts.notes['island-heads']


def island_output(names, t):
    """The entry of the output a (port q n) reads, where q is an island of the program; None otherwise."""
    q, n = names
    head = heads_of(t).get(q.text)
    return None if head is None else next((e for e in entries(head, ':out') if e.name.text == n.text), None)


def own_port_type(node, got, t):
    """A send to an own output of an island: its value has the type of one value of the port."""
    entry = next((e for n, e in t.facts.notes.get('own-sends', []) if n is node), None)
    if entry is not None:
        port_expect(value_type(entry, t), got, node.line, f'was die Island an {entry.name.text} sendet', t)


def port_expect(want, got, line, what, t):
    """A value at a port has the type of the port; where a number without a point meets a Float of the port, NR-136
    asks whether it is a Float there (NUM-08) or a type error."""
    if number_meets_float(want, got, t):
        leave_open(t.facts, 'NR-136', f'{what} in Zeile {line} ist eine Zahl ohne Punkt an einem Port vom Typ Float')
    t.expect(want, got, line, what)


def number_meets_float(want, got, t):
    want, got = seen(want, t), seen(got, t)
    if isinstance(got, Var):
        return got.number and want == FLOAT
    return (isinstance(want, Con) and isinstance(got, Con) and want.name == got.name and len(want.args) == len(got.args)
            and any(number_meets_float(w, g, t) for w, g in zip(want.args, got.args)))


def type_entries(t):
    """The :init of each output has the type of its port; the name of an input the type of what it reads, and its
    :init the type of that port (PORT-20)."""
    for node in t.facts.notes.get('islands', []):
        for e in entries(island_head(node), ':out'):
            if e.get(':init') is not None:
                port_expect(port_type(e, t), type_of(e.get(':init'), t), e.get(':init').line, f'das :init von {e.name.text}', t)
    for b, e in t.facts.notes.get('inputs', []):
        entry = input_port(island_head(tree_at(t.facts, b.place)), e, t)
        if entry is None:
            if e.get(':init') is not None:
                type_of(e.get(':init'), t)
            continue
        if not fits(port_type(e, t), port_type(entry, t), t.trail):
            leave_open(t.facts, 'NR-135', f'der Eingang {e.name.text} in Zeile {e.node.line} nennt einen anderen Typ als der Port, den er liest')
            continue
        t.own[b] = read_type(entry, e.options, t)
        if e.get(':init') is not None:
            port_expect(port_type(entry, t), type_of(e.get(':init'), t), e.get(':init').line, f'das :init von {e.name.text}', t)


def input_port(head, e, t):
    """The entry of the port an input reads, where the checker knows its type: an output of an island of the program,
    or the input itself where the show sends to it (SRC-08); None for show with :from, a trigger and a device."""
    if e.get(':from') is None:
        return e
    sender, port, entry = input_source(heads_of(t), head.name.text, e)
    return entry if heads_of(t).get(sender) is not None else None


DEFINE.append(type_entries)
```

Im Lauf hält ein Port Werte jedes Typs, den das Modell kennt: `Int`, `Float`, `Bool`, `String` und `Unit`, Records und Enums des Programms ([[56-records]]), Listen und Events davon; was ein späteres Kapitel von einem Typ der Bibliothek kennt, trägt es in `HOLDS` ein. Ein Wert, den der Prüfer der Typen nicht sah, weil er aus einem Leser kommt, der jeden Typ hat, oder weil das Drehbuch ihn schickt ([[SRC-08]]), kann einen anderen Typ haben als der Port, und einen Port, dessen Typ es nicht kennt, kann das Modell nicht prüfen; dort hält es an.

```python
KINDS = {'Int': int, 'Float': float, 'Bool': bool, 'String': str, 'Unit': Unit}    # the values of these types, as the model holds them
HOLDS = {}                # name of a type of the library -> function(value, arguments, holds): has the value this type (chapters 73, 74)


def port_kind(entry):
    """The kind of the values of a port; None where it is none of KINDS."""
    typ = entry.type.items[1] if is_events(entry) and len(entry.type.items) == 2 else entry.type
    return KINDS.get(typ.text) if is_name(typ) else None


def of_port(entry, value, what, trees):
    """The value, where it has the type of the port; else the model stops."""
    typ = entry.type.items[1] if is_events(entry) and len(entry.type.items) == 2 else entry.type
    if holds(value, typ, program_types(trees)) is not True:
        not_modelled('signatures', f'{what}: {show_value(value)} an den Port {entry.name.text} vom Typ {text_of(entry.type)}')
    return value


@functools.lru_cache(maxsize=32)
def program_types(trees):
    return defined(trees)


def holds(value, typ, found):
    """Has the value the type written there? None where the model does not know the type. found: the records and
    enums of the program, which come before a type of the library of the same name."""
    head, args = (typ.text, ()) if is_name(typ) else (typ.items[0].text, typ.items[1:]) if is_call(typ) and is_name(typ.items[0]) else (None, ())
    if head in found.records and not args:
        fields = found.records[head][1]
        return isinstance(value, Record) and value.name == head and every_of(holds(v, f[1], found) for f, (_, v) in zip(fields, value.fields))
    if head in found.enums and not args:
        payload = found.enums[head][1].get(value.name) if isinstance(value, Case) else None
        return payload is not None and len(payload) == len(value.payload) and every_of(holds(v, p, found) for p, v in zip(payload, value.payload))
    if head in KINDS and not args:
        return type(value) is KINDS[head]
    if head == 'List' and len(args) == 1:
        return isinstance(value, Items) and every_of(holds(v, args[0], found) for v in value)
    if head in HOLDS:
        return HOLDS[head](value, args, lambda v, a: holds(v, a, found))
    return None


def every_of(answers):
    """False if one is False, else None if one is None, else True."""
    answers = list(answers)
    return False if False in answers else None if None in answers else True
```
