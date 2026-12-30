---
type: chapter
title: "Records und Enums"
status: draft
date: 2026-12-10
needs:
  - "[[54-types]]"
---
# Records und Enums

kern 2 Nr. 3 und 4 geben die Schreibweise: `(defrecord Dot (id Int) (pos Vec2))`, Felder ohne Vektor, und `(defenum CanvasCmd (Clear) (Erase (id StrokeId)))`, Fälle großgeschrieben. Ein Record wird nach Feldnamen gebaut, vollständig; der Payload eines Falls steht nach Position, im Muster ebenso (K1 Regel 7). Die Sätze dieses Kapitels stehen in [[ADR-0036]] und [[ADR-0063]].

## Die Schreibweise

Ein `defrecord` hat seinen Namen, dann die Angabe `:version n` oder keine, dann seine Felder, jedes ein Name mit seinem Typ und den Angaben `:else wert` und `:was [alt …]`, jede höchstens einmal. Ein `defenum` hat seinen Namen und dann seine Fälle, jeder in Klammern, mit seinem Payload: Teile mit Feldnamen wie `(id StrokeId)` oder ohne, nur mit ihrem Typ wie `PenEvent` ([[ENUM-01]]). Ein Vektor an der Stelle der Felder oder ein Typparameter ist anders geschrieben, und der Prüfer meldet `E-FORM-03` ([[FORM-01]], [[TYPE-10]]). Was die Angaben beim Swap tun, gehört zu ND; das Modell kennt keinen Swap und liest sie nur.

```python
RECORD_OPTIONS = (':version',)            # kern 2 Nr. 3: the options of a record (Z1.2)
FIELD_OPTIONS = (':else', ':was')         # the options of a field (Z1.2)


def pairs_of(items, words):
    """Keyword pairs of these words, each at most once; None if the items are not such pairs."""
    keys = items[::2]
    if len(items) % 2 or any(not is_keyword(k) or k.text not in words for k in keys) or len({k.text for k in keys}) < len(keys):
        return None
    return {k.text: v for k, v in zip(keys, items[1::2])}


def record_parts(node):
    """(name, options, fields) of a defrecord, each field (name, type, options); None if it is not written as
    (defrecord Name :version n (feld Typ :else wert :was [alt …]) …): no vector, no type parameters (Z1.1, Z1.2, TYPE-10)."""
    items = node.items[1:]
    if not items or not is_name(items[0]):
        return None
    k = 1
    while k < len(items) and is_keyword(items[k]):
        k += 2
    options, fields = pairs_of(items[1:k], RECORD_OPTIONS), [field_parts(f) for f in items[k:]]
    if options is None or None in fields:
        return None
    return items[0], options, fields


def field_parts(node):
    if not is_call(node) or len(node.items) < 2 or not is_name(node.items[0]) or is_keyword(node.items[1]):
        return None
    options = pairs_of(node.items[2:], FIELD_OPTIONS)
    return None if options is None else (node.items[0], node.items[1], options)


def enum_parts(node):
    """(name, cases) of a defenum, each case (name, payload), each part of a payload its type;
    None if it is not written as (defenum Name (Fall) (Fall (feld Typ)) (Fall Typ) …) (Z1.3, ENUM-01, TYPE-10)."""
    items = node.items[1:]
    if not items or not is_name(items[0]) or not all(is_call(c) and is_name(c.items[0]) for c in items[1:]):
        return None
    cases = [(c.items[0], [payload_part(p) for p in c.items[1:]]) for c in items[1:]]
    return None if any(None in payload for case, payload in cases) else (items[0], cases)


def payload_part(node):
    """The type of a part: (id StrokeId) names its field, which only the text reads; a type alone, such as PenEvent or
    (List Int), does not (ENUM-01). None where the field has no name, as in (x.y Int)."""
    if is_call(node) and len(node.items) == 2 and small(node.items[0].text):
        return node.items[1] if is_name(node.items[0]) else None
    return node


@dataclass
class Defined:
    """The records and enums of the program, from its top level: the first definition of each name."""
    records: dict = field(default_factory=dict)      # name -> (defrecord, fields)
    enums: dict = field(default_factory=dict)        # name -> (defenum, {case: payload})
    cases: dict = field(default_factory=dict)        # case -> name of its enum


LIBRARY_DEFINITIONS = []  # the records and enums of the library that a chapter writes as the program would (86-devices)


def defined(trees):
    """The records and enums of the program, then those of the library; what the program defines hides one of the
    library by another name in the program (in_program in 70-modules)."""
    out = Defined()
    for tree in [*trees, *LIBRARY_DEFINITIONS]:
        head = tree.items[0].text if is_call(tree) else None
        parts = record_parts(tree) if head == 'defrecord' else enum_parts(tree) if head == 'defenum' else None
        if parts and head == 'defrecord':
            name, options, fields = parts
            out.records.setdefault(name.text, (tree, fields))
        if parts and head == 'defenum':
            name, cases = parts
            if name.text not in out.enums:
                out.enums[name.text] = (tree, {c.text: payload for c, payload in cases})
                for c, payload in cases:
                    out.cases.setdefault(c.text, name.text)
    return out


def defined_in(facts):
    if 'defined' not in facts.notes:
        facts.notes['defined'] = defined(facts.top)
    return facts.notes['defined']
```

![[REC-05]]

![[REC-06]]

![[ENUM-03]]

![[ENUM-04]]

## Namen

Der Name eines Records, eines Enums und eines Falls gilt im ganzen Programm, auch vor seiner Definition ([[REC-14]]). Der Prüfer legt diese Namen wie die eines `defop` um jede Form der obersten Ebene ([[52-defop]]); bindet ein `let` oder ein Parameter denselben Namen, verdeckt die Bindung ihn ([[LET-08]]). Eine Definition steht nur auf oberster Ebene ([[REC-12]]); was anderswo steht, liest der Prüfer nicht.

```python
@dataclass
class TypeNames(Frame):
    """The records and the cases of the program: their names hold in the whole program (N17); no let binds them,
    so lookup_let passes them by, as it passes the defops by (52-defop)."""
    defined: list = field(default_factory=list)


def type_names(trees):
    """One binding per record that names itself and per case on the top level; a record's lies at its defrecord, a case's
    at its defenum with its number among the cases."""
    found = [Binding(node.items[1].text, node.items[1].line, node.path, None) for node in definitions(trees, 'defrecord')]
    for tree in trees:
        if is_call(tree) and tree.items[0].text == 'defenum' and enum_parts(tree) is not None:
            found += [Binding(c.text, c.line, tree.path, k) for k, (c, payload) in enumerate(enum_parts(tree)[1])]
    return (TypeNames([], defined=found),) if found else ()


def lookup_type_name(name, scope, in_prev):
    """(binding, how) for the name of a record or a case, or None."""
    for frame in scope:
        if isinstance(frame, TypeNames):
            for b in frame.defined:
                if b.name == name:
                    return b, 'ready'
    return None


AROUND.append(type_names)
LOOKUPS.append(lookup_type_name)       # after let and defop: a let of the same name hides the record (LET-08)


def scan_type_definition(node, scope, owner, facts):
    if len(node.items) > 1 and is_name(node.items[1]):
        facts.note('type-definitions', node)
    facts.bindings.extend(b for frame in scope if isinstance(frame, TypeNames) for b in frame.defined if b.place == node.path)
    if len(node.path) > 1:
        facts.note('nested-definitions', node)           # E-FORM-04 (REC-12)
        return nameless(node, scope, facts)
    head = node.items[0].text
    if (record_parts(node) if head == 'defrecord' else enum_parts(node)) is None:
        facts.malformed.append((node.line, f'{head} ist nicht so geschrieben, wie kern 2 Nr. 3 und 4 es zeigen'))
        nameless(node, scope, facts)


SCANNERS['defrecord'] = scan_type_definition
SCANNERS['defenum'] = scan_type_definition


TYPE_NAMES = []           # functions(facts) -> (name, kind, None, line) for each interface the program defines (chapter 59)


def type_names_of(facts):
    """(name, kind, enum, line) for each record, enum and case that a definition names, in the order of the text, and what
    chapter 59 adds; enum is the name of the enum of a case, else None; the line is that of the definition (FIND-07)."""
    out = []
    for node in facts.notes.get('type-definitions', []):
        out.append((node.items[1], 'type', None, node.line))
        if node.items[0].text == 'defenum' and node.path not in facts.notes.get('apart', {}):
            out += [(c.items[0], 'case', node.items[1].text, c.line) for c in node.items[2:]]
    return sorted(out + [entry for more in TYPE_NAMES for entry in more(facts)], key=lambda entry: entry[0].path)
```

![[REC-12]]

![[REC-13]]

![[REC-14]]

![[NR-94]]

![[REC-17]]

## Records

Der Prüfer nimmt die Typen der Felder und der Payloads aus ihren Definitionen ([[TYPE-09]]). Ein Aufruf mit dem Namen eines Records baut ihn, einer mit dem Namen eines Falls baut den Fall; am Feld und am Payload wird ihr Typ erwartet ([[TYPE-05]]). Ein Funktionstyp im Payload ist `E-FUNKTION-02` ([[FN-27]]). Ein Fall ohne Klammern, wo ein Wert steht, ist `E-AUFRUF-02` ([[ENUM-02]]); ebenso der Name eines Records ([[REC-16]], [[NR-90]]). Ein Feldpfad findet das Feld im Typ des Records ([[REC-04]]); ein Enum ist ein Schlüssel, wenn jeder Teil jedes Payloads einer ist ([[EACH-21]], [[EACH-24]]), und hat `=`, wenn jeder Teil es hat ([[IFACE-08]]).

```python
def written_twice(fields):
    """The fields a record names twice (REC-17): each use is like a hole (TYPE-33)."""
    names = [f.text for f, typ, options in fields]
    return {name: ANY for name in names if names.count(name) > 1}


def declare_types(t):
    """The types of the fields and of the payloads, as their definitions write them (TYPE-09)."""
    found = defined_in(t.facts)
    t.facts.notes['fields'] = {name: {f.text: type_from(typ, t) for f, typ, options in fields} | written_twice(fields)
                               for name, (node, fields) in found.records.items()}
    t.facts.notes['payloads'] = {name: {case: [type_from(typ, t) for typ in payload] for case, payload in cases.items()}
                                 for name, (node, cases) in found.enums.items()}
    for node in [n for n in t.facts.notes.get('type-definitions', []) if n.path not in t.facts.notes.get('apart', {})]:    # also two of one name
        for f, typ, options in record_parts(node)[2] if node.items[0].text == 'defrecord' and node is not found.records.get(node.items[1].text, (None,))[0] else ():
            type_from(typ, t)
        for case, payload in enum_parts(node)[1] if node.items[0].text == 'defenum' else ():
            for typ in payload:                           # a payload is no field (ENUM-01): E-FUNKTION-02 (FN-27)
                if has_function(type_from(typ, t)):
                    t.report('E-FUNKTION-02', typ.line, f'der Payload von {case.text} hat einen Funktionstyp')
    for b in t.facts.bindings:
        node = node_at(t.facts, b.place)
        if node is None or not is_call(node) or node.items[0].text not in ('defrecord', 'defenum'):
            continue
        if node.items[0].text == 'defrecord':
            t.callers[b] = lambda call, t, name=b.name: build_record(name, call, t)
            t.schemes[b] = lambda use, name=b.name: bare_name(name, use, t, f'der Record {name} steht ohne Klammern: ({name} …)')
        else:
            t.callers[b] = lambda call, t, name=b.name: build_case(name, call, t)
            t.schemes[b] = lambda use, name=b.name: bare_name(name, use, t, f'der Fall {name} steht ohne Klammern: ({name})')


def contained(node, own):
    """Which of these records and enums a written type holds other than in a List: itself, or in a type of the library such as
    Option, a Pair or a Map."""
    if is_call(node) and node.items[0].text in (*WITH_ONE_TYPE, *WITH_TWO_TYPES) and node.items[0].text != 'List':
        return {c for x in node.items[1:] for c in contained(x, own)}
    return {node.text} & own if is_name(node) else set()


def contains_itself(t):
    """A type holds itself only in a list (TYPE-11): otherwise E-TYP-15 at its definition."""
    found = defined_in(t.facts)
    own = {*found.records, *found.enums} - set(t.facts.notes.get('like-holes', ()))       # each use of such a name is a hole (FIND-12)
    holds = {name: {c for f, typ, options in fields for c in contained(typ, own)} for name, (node, fields) in found.records.items()}
    holds.update({name: {c for payload in cases.values() for typ in payload for c in contained(typ, own)}
                  for name, (node, cases) in found.enums.items()})
    for name, (node, parts) in list(found.records.items()) + list(found.enums.items()):
        seen_, todo = set(), list(holds[name])
        while todo:
            other = todo.pop()
            if other not in seen_:
                seen_.add(other)
                todo += holds[other]
        if name in seen_:
            t.report('E-TYP-15', node.line, f'{name} enthält sich selbst, nicht nur in einer Liste')


def asked_again(typ, t, what, answer):
    """Whether an enum is a key or has = is asked of its parts; an enum that holds itself (TYPE-11) is asked again
    while the first question runs, and there it does not count against itself (its other parts answer)."""
    asking = t.facts.notes.setdefault('asking', set())
    if (typ.name, what) in asking:
        return True
    asking.add((typ.name, what))
    try:
        return answer()
    finally:
        asking.discard((typ.name, what))


def bare_name(name, use, t, text):
    """A case or a record without its brackets where a value stands is E-AUFRUF-02 (ENUM-02, REC-16)."""
    t.report('E-AUFRUF-02', use.line, text)
    return ANY


def build_record(name, call, t):
    """A record is built by field names, every field once, also one with :else (REC-01, REC-02, Z1.23): otherwise
    E-TYP-04. Each value has the type of its field (TYPE-05); a field of function type is no data here (REC-03)."""
    fields, args = t.facts.notes['fields'][name], call.items[1:]
    given = pairs_of(args, [':' + f for f in fields])
    for k, a in enumerate(args):
        if given is not None and k % 2:                   # a keyword here is a value too (DEFOP-25)
            word = args[k - 1].text[1:]
            t.expect(fields[word], type_of(a, t), a, f'das Feld {word} von {name}')
        elif not is_keyword(a):
            t.give_up(type_of(a, t))
    if given is None or len(given) != len(fields):
        t.report('E-TYP-04', call.line, f'{name} wird nach Feldnamen gebaut, jedes Feld genau einmal: {", ".join(fields)}')
    if any(has_function(typ) for typ in fields.values()):
        t.report('E-FUNKTION-02', call.line, f'{name} hat ein Feld mit Funktionstyp und lässt sich nur in einer Deklaration bauen')
    return Con(name)


def build_case(case, call, t):
    """The payload of a case is positional (Z1.24), each part with its type (TYPE-05); otherwise E-AUFRUF-02."""
    enum, parts = defined_in(t.facts).cases[case], call.items[1:]
    payload = t.facts.notes['payloads'][enum][case]
    args = [type_of(a, t) for a in parts]
    if len(args) != len(payload):
        t.report('E-AUFRUF-02', call.line, f'{case} hat {len(payload)} Teile im Payload, nach Position')
        t.give_up(*args)
    else:
        for want, got, a in zip(payload, args, parts):
            t.expect(want, got, a, f'der Payload von {case}')
    return Con(enum)


def is_record(typ, t):
    return isinstance(typ, Con) and typ.name in defined_in(t.facts).records


def is_enum(typ, t):
    return isinstance(typ, Con) and typ.name in defined_in(t.facts).enums


LIBRARY_RECORDS = {}      # name -> {field: its type}, in their order: a record the library brings (79-poses), or a function that gives them for its type arguments (95-timeline)
LIBRARY_VALUES.append(LIBRARY_RECORDS)


def fields_in(typ, t):
    """The fields of a record with their types: of one the program defines, which hides one of the library (MOD-30), else
    of one the library brings; None where the type is no record."""
    if is_record(typ, t):
        return t.facts.notes['fields'][typ.name]
    found = LIBRARY_RECORDS.get(typ.name) if isinstance(typ, Con) else None
    return found(*typ.args) if callable(found) else found


def field_type(whole, name, node, t):
    """The field of a record (REC-04): None where the type is no record or has no such field."""
    return (fields_in(whole, t) or {}).get(name)


def enum_payloads(typ, t):
    """The types of the payloads of all cases of an enum."""
    return [p for payload in t.facts.notes['payloads'][typ.name].values() for p in payload]


def enum_key(whole, t):
    """An enum is a key when every part of every payload is one (EACH-21, EACH-24)."""
    if not is_enum(whole, t):
        return None
    return asked_again(whole, t, 'key', lambda: all(is_key(resolved(p), t) for p in enum_payloads(whole, t)))


def enum_equality(whole, node, t):
    """An enum has = when every part of every payload has it (IFACE-01, N2); None where only the library knows."""
    if not is_enum(whole, t):
        return None
    def answer():
        answers = [has_equality(resolved(p), node, t) for p in enum_payloads(whole, t)]
        return False if False in answers else ONLY_LIBRARY if None in answers else True
    return asked_again(whole, t, '=', answer)


NAMED.append(lambda name, t: name in defined_in(t.facts).records or name in defined_in(t.facts).enums)
OWN_TYPES.append(lambda t: [*defined_in(t.facts).records, *defined_in(t.facts).enums])
DECLARE.append(declare_types)
DECLARE.append(contains_itself)
FIELD_TYPES.append(field_type)
KEYS.append(enum_key)
EQUALITY.append(enum_equality)
RECORDS.append(lambda typ, t: fields_in(typ, t) is not None)
RECORDS.append(lambda typ, t: is_enum(typ, t) and not any(enum_payloads(typ, t)))
PARTS.append(lambda typ, t: (list(fields_in(typ, t).values()) if fields_in(typ, t) is not None
                             else enum_payloads(typ, t) if is_enum(typ, t) else None))
```

Ein Typ, der sich selbst enthält, bekommt seinen Befund an der Definition ([[TYPE-11]]). Ob er ein Schlüssel ist, ein `=` hat, in einem Pool feste Größe hat und ob die Zweige eines `match` ihn abdecken, fragt der Prüfer an seinen übrigen Teilen; wo er dabei wieder auf sich selbst trifft, zählt er nicht gegen sich, sonst fragte der Prüfer ohne Ende ([[ADR-0063]]). Hier hat `T` außer sich selbst keinen Teil, und es bleibt der eine Befund:

```fuga finding=E-TYP-15@1
(defenum T (A T) (B))
(let [b (B)] (= b b))
```

```fuga finding=E-TYP-15@1
(defenum T (A T) (B))
(for-each [x [(B)] :key x] (prev x x))
```

```fuga finding=E-TYP-15@1
(defrecord R (r R))
(count (pool R :capacity 2 :domain :cpu))
```

```fuga finding=E-TYP-15@1
(defenum T (A T) (B))
(match (B)
  ((A (A x)) 1)
  ((A (B)) 2)
  ((B) 0))
```

Ein anderer Teil zählt wie bei jedem Typ: `D` hat kein `=` ([[IFACE-08]]), ein `Float` ist kein Schlüssel ([[EACH-24]]), und eine Liste hat keine feste Größe ([[COLL-15]]):

```fuga finding=E-TYP-15@2,E-TYP-12@3
(defrecord D (id Int))
(defenum T (A T D) (B))
(let [b (B)] (= b b))
```

```fuga finding=E-TYP-15@1,E-TYP-02@2
(defenum T (A T Float) (B))
(for-each [x [(B)] :key x] (prev x x))
```

```fuga finding=E-TYP-15@1,E-TYP-09@2
(defrecord R (xs (List Int)) (r R))
(count (pool R :capacity 2 :domain :cpu))
```

Zwei Enums, die sich gegenseitig enthalten, bekommen jedes seinen Befund:

```fuga finding=E-TYP-15@1,E-TYP-15@2
(defenum T (A U) (B))
(defenum U (C T) (D))
(match (B) ((A x) 1) ((B) 0))
```

![[REC-01]]

![[REC-02]]

![[REC-07]]

![[REC-03]]

![[REC-04]]

![[REC-08]]

![[NR-90]]

![[REC-16]]

## `with`

`with` ist ein eingebauter Operator (`kern.md` 1.3, K13); er gibt den Record mit neuen Werten für die Felder, die er nennt.

```python
@scanner('with')
def scan_with(node, scope, owner, facts):
    for item in node.items[1:]:
        scan(item, scope, owner, facts)


@typer('with')
def type_with(node, t):
    """(with r :feld wert …) has the type of r, a record (N8, N21); an unknown field or one twice is E-TYP-04 (N9)."""
    args = node.items[1:]
    if not args:
        t.miscalled(node, 'with ohne Record')
        return ANY
    got, values = type_of(args[0], t), []
    for k, a in enumerate(args[1:]):
        if k % 2 or not is_keyword(a):                    # behind a field a keyword is a value (DEFOP-25)
            values.append((a, args[k], type_of(a, t)))

    def check():
        whole = t.one_texel(got, args[0], 'with')
        if whole in (ANY, NEW):
            for a, word, typ in values:
                unify(ANY, typ, t.trail)                  # what meets a type only the library knows is fixed by nothing else
            return got
        fields = fields_in(whole, t)
        if fields is None:
            t.report('E-TYP-09', t.origin(args[0]).line, f'with braucht einen Record, nicht {show_type(whole)}')
            t.give_up(whole)                              # TYPE-20
            return ANY                                    # no record, and so no type (TYPE-30)
        if pairs_of(args[1:], [':' + f for f in fields]) is None:
            t.report('E-TYP-04', node.line, f'with nennt jedes Feld von {whole.name} höchstens einmal, und nur seine Felder')
            t.give_up(*[typ for a, word, typ in values])
            return got
        for a, word, typ in values:
            name = word.text[1:]
            t.expect(fields[name], typ, a, f'das Feld {name} von {whole.name}')
        return got
    if isinstance(off_gpu(got, t), Var) and not off_gpu(got, t).number:      # nor is the type of a texel known everywhere yet
        t.soon(check, lambda: not isinstance(off_gpu(got, t), Var))
        return got
    return check()
```

Nennt `with` ein Feld, das der Record nicht hat, ist es `E-TYP-04`, und der Wert dahinter legt keinen Typ mehr fest:

```fuga finding=E-TYP-04@2
(defrecord P (x Float))
(with (P :x 0.5) :y [])
```

Ist der Record ein Wert, dessen Typ nur die Bibliothek kennt, legt nichts sonst die Typen der Werte fest; ein `(None)` dort ist kein `E-TYP-01` ([[TYPE-13]]). Hier hält das Modell am Typ `Karte` an, den niemand definiert (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(OscIn tisch :port 9000 :out [(karte Karte :init 1)])
(let [k (port tisch karte)]
  (with k :halter (None)))
```

![[REC-09]]

![[REC-10]]

![[REC-11]]

## Enums

![[ENUM-01]]

Ein Fall und ein Feld haben einen Namen. Eine Zahl, ein Feldpfad oder `true` an ihrer Stelle ist eine andere Schreibweise ([[FORM-01]]):

```fuga finding=E-FORM-03@1
(defenum Form (1 Int))
```

```fuga finding=E-FORM-03@1
(defenum Form (Kreis.r Int))
```

```fuga finding=E-FORM-03@1
(defenum Form (Kreis (r.x Float)))
```

```fuga finding=E-FORM-03@1
(defenum Form (Kreis (true Float)))
```

![[ENUM-02]]

![[ENUM-05]]

![[ENUM-06]]

## Werte

Ein Record zeigt sich als `(Dot :id 1 :x 0.5)`, mit seinen Feldern in der Reihenfolge seiner Definition, ein Fall als `(Kreis 2.0)` oder `(Punkt)` ([[ADR-0063]], T2). Zwei Records oder zwei Fälle sind gleich, wenn Name und Werte gleich sind; ob ein Typ `=` hat, prüft der Prüfer vorher ([[59-interfaces]]).

```python
@dataclass(frozen=True)
class Record:
    """The value of a record: its name and its fields in the order of its definition (T2)."""
    name: str
    fields: tuple         # (name, value) for each field

    def __str__(self):
        return '(' + ' '.join([written_name(self.name)] + [f':{f} {show_value(v)}' for f, v in self.fields]) + ')'


@dataclass(frozen=True)
class Case:
    """The value of a case of an enum: its name and its payload (T2)."""
    name: str
    payload: tuple

    def __str__(self):
        return '(' + ' '.join([written_name(self.name)] + [show_value(v) for v in self.payload]) + ')'


def written_name(name):
    """The name as the program writes it: in a program of several modules without the mark of its module, which
    only the model gives it (70-modules); in the name of an own sign, at each of its types (84-own-signs)."""
    first, *rest = name.split('{')
    return first + ''.join(part.partition('}')[2] for part in rest)


@dataclass
class Builder:
    """What the name of a record or a case means in a call: it builds the value."""
    name: str
    fields: tuple         # the names of the fields of a record; None for a case

    def __call__(self, args, run, call):
        if self.fields is None:
            return Case(self.name, tuple(args))
        given = {k.text[1:]: v for k, v in zip(args[::2], args[1::2])}
        return Record(self.name, tuple((f, given[f]) for f in self.fields))


def define_types(trees, env):
    found, types = defined(trees), Env({}, {})
    for name, (node, fields) in found.records.items():
        types.values[name], types.places[name] = Builder(name, tuple(f.text for f, typ, options in fields)), node.path
    for case, enum in found.cases.items():
        types.values[case], types.places[case] = Builder(case, None), found.enums[enum][0].path
    env.values.update({**types.values, TYPES: types})
    env.places.update(types.places)


DEFINED.append(define_types)
FIELDS.append(lambda value, name, run: dict(value.fields)[name] if isinstance(value, Record) else None)


@dataclass(frozen=True)
class PairValue:
    """The value of a pair: its two parts (DATA-02)."""
    first: object
    second: object

    def __str__(self):
        return f'(pair {show_value(self.first)} {show_value(self.second)})'


@dataclass(frozen=True)
class MapValue:
    """The value of a map: its entries, each (key, value), in the order in which the keys came first (DATA-14)."""
    entries: tuple

    def __str__(self):
        return '{' + ' '.join(f'{show_value(k)} {show_value(v)}' for k, v in self.entries) + '}'
```

`PairValue` und `MapValue` sind die Werte eines Paars und einer Map; ihre Regeln stehen in [[85-data]], ihre Klassen hier, weil auch die Kapitel dazwischen Paare rechnen. So zeigen sich die Werte:

```pycon
>>> str(Record('Dot', (('id', 1), ('x', 0.5))))
'(Dot :id 1 :x 0.5)'
>>> str(Case('Kreis', (2.0,)))
'(Kreis 2.0)'
>>> str(Case('Punkt', ()))
'(Punkt)'
>>> str(PairValue('a', 1)), str(MapValue((('a', 1), ('b', 2))))
('(pair "a" 1)', '{"a" 1 "b" 2}')
```

## Deklarationen

![[REC-15]]
