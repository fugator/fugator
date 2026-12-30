---
type: chapter
title: "Interfaces"
status: draft
date: 2026-12-10
needs:
  - "[[54-types]]"
  - "[[56-records]]"
---
# Interfaces

kern 2 Nr. 6 gibt die Schreibweise: `(definterface Lerp [t] (lerp [(a t) (b t) (w Float)] -> t))`, `(instance Lerp Float (lerp [a b w] …))`, `(derive Lerp Look)`. `derive` schreibt Instanzen "feldweise, für eine feste Menge von Interfaces der Bibliothek (`Lerp`, `Eq`, `Hash`, `Ord`, …)" (K5). Ein generischer `defop` nennt mit `:where`, was ein Typparameter können muss (kern 2 Nr. 2). Die Sätze dieses Kapitels stehen in [[ADR-0036]] und [[ADR-0063]].

## Die Schreibweise

Ein `definterface` hat seinen Namen, einen Vektor mit seinem Typparameter und dann seine Methoden, jede mit ihren Parametern wie ein `defop` und ihrem Ergebnistyp. Eine `instance` nennt das Interface und den Typ und dann ihre Methoden, jede mit den Namen ihrer Parameter und ihrem Körper. `derive` nennt ein Interface oder mehrere und dahinter einen Typ ([[IFACE-20]]). Anders geschrieben meldet der Prüfer `E-FORM-03` ([[FORM-01]], [[IFACE-06]]). Alle drei stehen nur auf oberster Ebene ([[REC-12]]) und gehören nicht zu `main` ([[TICK-03]]). Eine Methode nennt den Typparameter im Typ eines Parameters oder im Ergebnis; sonst ist sie ebenso `E-FORM-03` ([[IFACE-19]]).

```python
def interface_parts(node):
    """(name, type parameters, methods) of (definterface Name [t] (methode [(p Typ) …] -> Typ) …), each method as
    (its form, its parameters, its result type); None where it is not written so (IFACE-06)."""
    items = node.items
    if len(items) < 3 or not is_name(items[1]) or not (isinstance(items[2], Seq) and items[2].open == '['):
        return None
    methods = []
    for m in items[3:]:
        if not (is_call(m) and len(m.items) == 4 and is_name(m.items[0]) and isinstance(m.items[1], Seq)
                and m.items[1].open == '[' and text_of(m.items[2]) == '->'):
            return None
        if not all(isinstance(p, Seq) and p.open == '(' and len(p.items) == 2 and is_name(p.items[0]) for p in m.items[1].items):
            return None
        methods.append((m, m.items[1].items, m.items[3]))
    return items[1], items[2].items, methods


def one_parameter(node):
    """Is the definterface written so, with one type parameter (IFACE-34)?"""
    parts = interface_parts(node)
    return parts is not None and len(parts[1]) == 1 and is_name(parts[1][0])


def named_low(node):
    """Does a method stand here, a call of a name with a small letter (IFACE-10), and so no type?"""
    return is_call(node) and is_name(node.items[0]) and small(node.items[0].text)


def instance_parts(node):
    """(interface, type, methods) of (instance I Typ (methode [p …] körper) …), each method as (its form, its
    parameters, its body); None where it is not written so (IFACE-06)."""
    items = node.items
    if len(items) < 3 or not is_name(items[1]) or named_low(items[2]):
        return None
    methods = []
    for m in items[3:]:
        if not (is_call(m) and len(m.items) >= 3 and is_name(m.items[0]) and isinstance(m.items[1], Seq) and m.items[1].open == '['):
            return None
        methods.append((m, m.items[1].items, m.items[2:]))
    return items[1], items[2], methods


def derive_parts(node):
    """[(interface, type)] of (derive I Typ), one for each interface of (derive I J Typ) (IFACE-20); None where it is
    not written so (IFACE-06)."""
    if len(node.items) < 3 or not all(is_name(i) for i in node.items[1:]):
        return None
    return [(i, node.items[-1]) for i in node.items[1:-1]]


def scan_interface(node, scope, owner, facts):
    if len(node.items) > 1 and is_name(node.items[1]):
        facts.note('interface-names', node)
    if len(node.path) > 1:
        facts.note('nested-definitions', node)           # E-FORM-04 (REC-12)
        return nameless(node, scope, facts)
    if interface_parts(node) is None:
        facts.malformed.append((node.line, 'definterface ist nicht als (definterface Name [t] (methode [(p Typ) …] -> Typ) …) geschrieben'))
        return nameless(node, scope, facts)
    if not one_parameter(node):
        facts.malformed.append((node.line, f'das Interface {node.items[1].text} hat nicht genau einen Typparameter; für jeden anderen Typ schreibe einen Operator mit Namen'))
        return
    facts.note('interfaces', node)
    facts.bindings.extend(b for frame in scope if isinstance(frame, Methods) for b in frame.defined if b.place == node.path)


def not_given(node, scope, owner, facts):
    """An instance or a derive the checker does not look at: which one it names, may_give asks (FIND-15)."""
    facts.note('not-given', node)
    apart(node, (), scope, owner, facts)


def may_give(interface, typ, facts):
    """Does an instance or a derive that is not written as it must be, or does not stand on the top level, name this
    interface or this type, and no other (FIND-15)? Or does one name both, and one of the two is like a hole (FIND-12)?
    A type the program does not name yet may bring every one (TYPE-35)."""
    def holed(node):
        return any(a.text in facts.notes.get('like-holes', ()) for a in atoms(node))

    def means(node, name):
        """Does it say this name? One like a hole may also say the one of the language (MOD-31)."""
        return text_of(node) == name or holed(node) and written_name(text_of(node)) == name
    for iface, typ_node in [instance_parts(n)[:2] for n in facts.notes.get('instance-forms', [])] + [d for n in facts.notes.get('derives', []) for d in derive_parts(n)]:
        if iface.text == interface and means(typ_node, show_type(typ)) and (holed(iface) or holed(typ_node)):
            return True
    for node in facts.notes.get('not-given', []):
        named = [i for i in node.items[1:3] if not named_low(i)]
        if named and all(means(i, interface) or means(i, show_type(typ)) for i in named):
            return True
    return typ == NEW


def parameter_named(p):
    """The name of a parameter of a method in an instance, also of one with a type, which is E-TYP-16 (IFACE-09)."""
    return p if is_name(p) else p.items[0] if is_call(p) and is_name(p.items[0]) else None


def scan_instance(node, scope, owner, facts):
    if len(node.path) > 1:
        facts.note('nested-definitions', node)
        return not_given(node, scope, owner, facts)
    parts = instance_parts(node)
    if parts is None:
        facts.malformed.append((node.line, 'instance ist nicht als (instance Name Typ (methode [p …] körper) …) geschrieben'))
        return not_given(node, scope, owner, facts)
    facts.note('instance-forms', node)
    for m, params, body in parts[2]:
        frame = Frame([bound_as(n, m.path, i) for i, n in enumerate(map(parameter_named, params)) if n is not None], len(params))
        facts.bindings.extend(frame.bindings)
        for e in body:
            scan(e, scope + (frame,), None, facts)


def scan_derive(node, scope, owner, facts):
    if len(node.path) > 1:
        facts.note('nested-definitions', node)
        return not_given(node, scope, owner, facts)
    if derive_parts(node) is None:
        facts.malformed.append((node.line, 'derive ist nicht als (derive Interface Typ) geschrieben'))
        return not_given(node, scope, owner, facts)
    facts.note('derives', node)


SCANNERS['definterface'] = scan_interface
SCANNERS['instance'] = scan_instance
SCANNERS['derive'] = scan_derive
```

![[IFACE-06]]

Ein Interface ohne Methode ist so geschrieben, und eine Instanz davon hat keine:

```fuga clean value=1
(definterface Leer [t])
(instance Leer Int)
1
```

Nennt `derive` mehrere Interfaces, schreibt es für jedes eine Instanz ([[IFACE-20]]). Steht dort etwas anderes als Namen, ist es nicht so geschrieben:

```fuga clean value=1
(defrecord Dot (id Int))
(derive Eq Ord Dot)
1
```

```fuga finding=E-FORM-03@2
(defrecord Dot (id Int))
(derive (Eq) Ord Dot)
1
```

```fuga finding=E-FORM-03@2
(defrecord Dot (id Int))
(derive (Eq) Dot)
1
```

Ebenso ein `:where`, dessen Eintrag nicht ein Interface und ein Typparameter ist:

```fuga finding=E-FORM-03@2
(definterface Mischen [a] (mischen [(x a) (y a)] -> a))
(defop f [(x Int)] -> Int :where [(1 a)] x)
1
```

```fuga finding=E-FORM-03@2
(definterface Mischen [a] (mischen [(x a) (y a)] -> a))
(defop f [(x Int)] -> Int :where Mischen x)
1
```

```fuga finding=E-FORM-03@2
(definterface Mischen [a] (mischen [(x a) (y a)] -> a))
(defop f [(x a)] -> a :where ((Mischen a)) x)
1
```

![[IFACE-07]]

## Namen

Der Name eines Interface beginnt mit einem Großbuchstaben, wie der eines Records ([[REC-13]], [[REC-14]]). Der Name einer Methode gilt im ganzen Programm wie der eines `defop`, auch vor seiner Definition ([[IFACE-10]], [[IFACE-13]]); bindet ein `let` oder ein Parameter denselben Namen, verdeckt die Bindung ihn ([[LET-08]]).

```python
@dataclass
class Methods(Frame):
    """The methods of the interfaces of the program: their names hold in the whole program, like the name of a defop
    (IFACE-10); a let of the same name hides them."""
    defined: list = field(default_factory=list)


def method_names(trees):
    """One binding per method of each definterface on the top level; it lies at its definterface with its number."""
    found = []
    for tree in trees:
        if is_call(tree) and tree.items[0].text == 'definterface' and one_parameter(tree):
            found += [Binding(m.items[0].text, m.line, tree.path, k) for k, (m, params, result) in enumerate(interface_parts(tree)[2])]
    return (Methods([], defined=found),) if found else ()


def lookup_method(name, scope, in_prev):
    """(binding, how) for the name of a method, or None."""
    for frame in scope:
        if isinstance(frame, Methods):
            for b in frame.defined:
                if b.name == name:
                    return b, 'ready'
    return None


def interface_names(facts):
    return [(node.items[1], 'interface', None, node.line) for node in facts.notes.get('interface-names', [])]


AROUND.append(method_names)
LOOKUPS.append(lookup_method)        # after let, defop and the names of types
TYPE_NAMES.append(interface_names)


LIKE_HOLES = []           # functions(facts) -> names of definitions that no definition may have: a use is like a hole (chapter 70)


def named_twice(facts):
    """A name that two definitions define: which one a use means shows only the repair, so it is like a hole (TYPE-33); so is
    a case of an enum that shares its name. No definition says then what the name is: defined_in leaves them out."""
    places = {}
    named = [(b.name, node) for node, b in facts.notes.get('defop-names', [])] + [(n.text, n) for n, *_ in type_names_of(facts)]
    methods = [m.items[0].text for m in methods_of(facts)]
    for name, node in named + [(m.items[0].text, m) for m in methods_of(facts)]:
        places.setdefault(name, set()).add(node.path[0])
    twice = facts.notes['two-definitions'] = {name for name, found in places.items() if len(found) > 1 or methods.count(name) > 1}
    theirs = {n.text for n, kind, enum, _ in type_names_of(facts) if kind == 'case' and enum in twice}
    facts.notes.setdefault('like-holes', set()).update(theirs, twice, *(names(facts) for names in LIKE_HOLES))
    found = defined_in(facts)
    facts.notes['defined'] = Defined(*({name: said for name, said in names.items() if name not in twice} for names in (found.records, found.enums)),
                                     {case: enum for case, enum in found.cases.items() if case not in twice | theirs})


AFTER.append(named_twice)
```

![[IFACE-10]]

![[IFACE-33]]

![[IFACE-13]]

![[IFACE-39]]

## Eigene Interfaces und Instanzen

Der Prüfer nimmt die Signatur jeder Methode aus ihrem Interface: Ihr Typparameter ist eine Typvariable, und jede Methode verlangt für ihn eine Instanz ihres Interface, wie ein `:where` es verlangt ([[IFACE-11]]). Die Parameter einer Methode in einer Instanz haben die Typen, die das Interface für den Typ der Instanz sagt ([[IFACE-09]]). Welche Interfaces der Bibliothek ein Typ hat, sagt der Abschnitt „Die Interfaces der Bibliothek“ unten; `derive` schreibt sie ([[IFACE-07]], [[IFACE-35]]). Ein Argument, das nicht zum Parameter einer Methode passt, hat seinen Befund an seiner Stelle, wie bei einem `defop`:

```fuga finding=E-TYP-09@4
(definterface Z [t] (z [(x t) (y Float)] -> Float))
(instance Z Float (z [x y] y))
(z 1.0
   true)
```

```python
LIBRARY_METHODS = {}      # name of an interface of the library a program writes instances of -> (type parameter, {method: Signature}) (63-transitions: Lerp)


def interfaces_of(t):
    """The interfaces a program writes instances of, its own and those of the library (LIBRARY_METHODS): name -> (type
    parameter, {method: Signature})."""
    return t.facts.notes.get('interface-sigs', {})


def declare_interfaces(t):
    """The Signature of each method, its type parameter a type variable with :where of its own interface (N14)."""
    found = t.facts.notes['interface-sigs'] = dict(LIBRARY_METHODS)
    for node in t.facts.notes.get('interfaces', []):
        name, (param,), methods = interface_parts(node)
        sigs = {}
        for k, (m, params, result) in enumerate(methods):
            rigid = {param.text: Con(param.text)}
            sig = Signature(m.items[0].text, [type_from(p.items[1], t, rigid) for p in params], {}, type_from(result, t, rigid),
                            rigid, [(name.text, param.text)])
            b = t.binding(node.path, k)
            sigs[sig.name] = None if sig.name in sigs else sig     # which of two holds shows only the repair (TYPE-33)
            t.schemes[b] = lambda use, sig=sig: as_value(sig, use, t)
            t.callers[b] = lambda call, t, sig=sig: call_method(sig, call, t)
        found[name.text] = (param.text, sigs)


def may_name(name, typ):
    """Does this name of an instance name this type, or may it, because a hole in the type leaves that open (TYPE-07)?"""
    typ = resolved(typ)
    return name == show_type(typ) or ANY in parts_of(typ) and name.startswith(f'({typ.name} ')


def call_method(sig, node, t):
    """A call of a method. Over a raster for which there is no instance it is lifted, where it is a texel operator with
    the type of the texels (IFACE-36); where there is one, that instance comes first (RASTER-32)."""
    (interface, variable), = sig.where
    own = [name for i, name in t.facts.notes['instance-of'] if i == interface and name.startswith(tuple(f'({raster} ' for raster in RASTERS))]
    texels = all(no_texel(substituted(typ, {variable: FLOAT}), t) is None for typ in [*sig.positional, sig.result])

    def choose(given, fit):
        at_variable = [got for p, got in given if p == Con(variable)]
        if not texels:
            return fit(False)
        only_beside_texels(zip([got for p, got in given], node.items[1:]), at_variable, node, t)    # a method has no named parameter
        if not own and interface not in t.facts.notes.get('like-holes', ()):
            return fit(True)
        out = t.var(node.line, left=WAITS)
        t.soon(lambda: t.becomes(fit(not any(any(may_name(name, got) for name in own) or may_give(interface, got, t.facts) for got in at_variable)), out, node),
               lambda: all(shape(got) is not None and not open_vars(got) for got in at_variable))
        return out
    return call_with(sig, node, t, choose)


def only_beside_texels(args, values, node, t):
    """A call is lifted only where it takes and gives texel types alone (RASTER-31): a raster beside a value of another
    type is E-TYP-09. args: (its type, the argument) for each."""
    args = list(args)

    def check():
        other = [part for part in (no_texel_at(texel_view(got, t), node, t) for got in values) if part is not None]
        for got, a in args:
            if other and shape(got):
                t.report('E-TYP-09', a.line, f'{node.items[0].text} wird mit {show_type(other[0])} nicht geliftet und nimmt dort kein Raster, ist {show_type(got)}')
    t.soon(check, lambda: all(shape(got) is not None for got, a in args))


def declare_where(t):
    """:where [(I t) …] at a defop: an interface of the program for a type variable of its signature (IFACE-03), or one
    of the library that derive writes (IFACE-35); any other interface only the library knows."""
    for node, b in t.facts.notes.get('defops', []):
        value = option_value(node, ':where') if node.path in t.signatures else None
        for iface, var in where_parts(value) or ():
            if iface.text in t.facts.notes.get('like-holes', ()):
                continue                                 # it asks for nothing (FIND-12)
            if iface.text not in interfaces_of(t) and iface.text not in HAS:
                leave_open(t.facts, 'library', f'das Interface {iface.text} in Zeile {iface.line}')
            else:
                t.signatures[node.path].where.append((iface.text, var.text))


def where_parts(value):
    """[(interface, type variable)] of [(I t) …]; None where it is not written so."""
    if value is None or not (isinstance(value, Seq) and value.open == '['):
        return None
    if not all(is_call(w) and len(w.items) == 2 and is_name(w.items[0]) and is_name(w.items[1]) and small(w.items[1].text)
               for w in value.items):
        return None
    return [(w.items[0], w.items[1]) for w in value.items]


def where_fault(node, facts):
    """:where carries a vector of (Interface t) (kern 2 Nr. 2), else E-FORM-03 (IFACE-06), and each t stands in the type
    of a parameter or in the result (IFACE-17)."""
    value = option_value(node, ':where')
    if value is None:
        return False
    if where_parts(value) is None:
        facts.malformed.append((node.line, f':where von {node.items[1].text} ist nicht als [(Interface t) …] geschrieben'))
        return True
    name, params, result, body = defop_parts(node)
    shown = {n.text for typ in [p.items[1] for part in param_parts(params) for p in part_nodes(part)] + [result] for n in lower_names(typ)}
    unbound = [var for iface, var in where_parts(value) if var.text not in shown]
    for var in unbound:
        facts.note('where-unbound', (node, var))
    return bool(unbound)


def part_nodes(part):
    """The parameters as they are written, of the positional or of the named ones (param_parts)."""
    return [p[1] if isinstance(p, tuple) else p for p in part]


def declare_instances(t):
    """The instances by interface and type; a second for the same is E-TYP-14 (IFACE-05), also beside the one the
    library has. Of Eq, Ord and Hash only derive writes them (IFACE-32)."""
    table = t.facts.notes['instance-of'] = {}
    for node in t.facts.notes.get('instance-forms', []):
        iface, typ_node, methods = instance_parts(node)
        if iface.text in t.facts.notes.get('like-holes', ()):
            t.facts.note('instances-of-a-hole', node)
            continue
        if iface.text in HAS and iface.text not in LIBRARY_METHODS:
            t.report('E-TYP-16', node.line, f'eine Instanz von {iface.text} schreibt nur derive')
            continue
        if iface.text not in interfaces_of(t):
            leave_open(t.facts, 'library', f'das Interface {iface.text} in Zeile {iface.line}')
            continue
        typ = type_from(typ_node, t)
        if typ.name == 'Fn':
            t.report('E-FUNKTION-03', node.line, f'eine Funktion erfüllt kein Interface, auch {iface.text} nicht')    # FN-27
        if shape(typ) == 'GpuValue':
            t.report('E-TYP-16', node.line, f'eine Instanz für {show_type(typ)}: es gilt die für {show_type(typ.args[0])}')    # IFACE-38
        library = typ == ANY and is_name(typ_node) and typ_node.text[:1].isupper() and typ_node.text not in t.facts.notes.get('like-holes', ())
        key = (iface.text, show_type(typ) if typ != ANY else text_of(typ_node))
        t.facts.note('instances-typed', (node, typ))
        if (says_all(typ) or library) and key in table or says_all(typ) and iface.text in HAS and has(iface.text, typ, node, t):
            t.report('E-TYP-14', node.line, f'({" ".join(key)}) hat schon eine Instanz')
        else:
            table[key] = node


def says_all(typ):
    """Is every part of this type a type? Of one that is not so, nothing says that it is the same as another
    (IFACE-40)."""
    typ = resolved(typ)
    return typ != ANY and all(says_all(a) for a in typ.args)


def declare_derives(t):
    """(derive I T) gives a record or an enum of the program the interface I, field by field or payload by payload
    (IFACE-35). A second instance is E-TYP-14 (IFACE-05); a part without the interface (IFACE-29), Lerp of an enum
    (IFACE-30) and a type of the library without the interface (IFACE-31) are E-TYP-12, an interface of the program
    E-TYP-16 (IFACE-32); any other interface only the library knows."""
    derived = t.facts.notes['derived'] = {interface: {} for interface in HAS}
    entries = [(node, iface.text, type_from(typ_node, t)) for node in t.facts.notes.get('derives', []) for iface, typ_node in derive_parts(node)]
    again = []                                            # what may have its instance without this derive: asked once all are known
    for node, interface, typ in entries:
        table = t.facts.notes['instance-of']
        if interface in t.facts.notes.get('like-holes', ()):
            continue                                     # FIND-12
        if interface not in HAS:
            if interface in interfaces_of(t):
                t.report('E-TYP-16', node.line, 'derive mit einem Interface des Programms; was es dafür schriebe, sagt nichts')
            else:
                leave_open(t.facts, 'library', f'derive {interface} in Zeile {node.line}')
        elif says_all(typ) and (interface, show_type(typ)) in table:
            second = max(node, table[(interface, show_type(typ))], key=lambda n: n.path)
            t.report('E-TYP-14', second.line, f'({interface} {show_type(typ)}) hat schon eine Instanz')
        elif typ != ANY and (typ.name in derived[interface] or not is_record(typ, t) and (not is_enum(typ, t) or interface == 'Eq')
                             or has(interface, typ, node, t)):
            again.append((node, interface, typ))
        elif interface == 'Lerp' and is_enum(typ, t):
            t.report('E-TYP-12', node.line, f'{show_type(typ)} ist ein Enum, und derive schreibt dafür kein Lerp')
        elif typ != ANY:
            derived[interface][typ.name] = node
    for node, interface, typ in again:
        answer = has(interface, typ, node, t)
        if answer is None:
            leave_open(t.facts, 'library', f'derive {interface} für {show_type(typ)} in Zeile {node.line}')
        elif answer:
            t.report('E-TYP-14', node.line, f'({interface} {show_type(typ)}) hat schon eine Instanz')
        else:
            t.report('E-TYP-12', node.line, f'{show_type(typ)} hat kein {interface}, und derive schreibt es dafür nicht')
    for interface, nodes in derived.items():
        for name, node in nodes.items():
            for part in parts_of_type(Con(name), t):
                answer = has(interface, resolved(part), node, t)
                if interface == 'Lerp' and not answer and shape(part):
                    answer = has('Lerp', resolved(part).args[0], node, t)      # that of the texels is enough (IFACE-37)
                if answer is None:
                    leave_open(t.facts, 'library', f'{interface} an {show_type(part)} in {name} in Zeile {node.line}')
                elif not answer:
                    t.report('E-TYP-12', node.line, f'{show_type(part)} in {name} hat kein {interface}')


def parts_of_type(typ, t):
    """The types of the fields of a record, or of all payloads of an enum."""
    return next(parts for parts in (f(typ, t) for f in PARTS) if parts is not None)


HAS = {'Eq': EQUALITY, 'Ord': [], 'Hash': [], 'Lerp': []}    # the interfaces of the library that derive writes (IFACE-35) -> functions(type, node, typing): True where the type has it, False where not, ONLY_LIBRARY where only the library knows, None for a type not theirs


def has(interface, whole, node, t):
    """Does the type have this interface of the library? True or False, or None where only the library knows."""
    if interface == 'Eq':
        return note_yes('Eq', has_equality(whole, node, t), whole, node, t)
    if whole == ANY:
        return True
    for answer in HAS[interface]:
        got = answer(whole, node, t)
        if got is not None:
            return None if got == ONLY_LIBRARY else note_yes(interface, got, whole, node, t)
    return False


def again_once_known(check, whole, t):
    """A pair may have an interface as long as nothing says what a part of it is (DATA-07): the check runs again once
    something says it."""
    waits = open_vars(whole)
    if waits:
        t.soon(check, lambda: any(not isinstance(seen(v, t), Var) for v in waits))


def named_in_where(interface, whole, node, t):
    """Whether the defop the node stands in names the interface for this type variable in its :where, as written."""
    return any(lies_in(node.path, d.path) and any(i.text == interface and v.text == whole.name
                                                  for i, v in where_parts(option_value(d, ':where')) or ())
               for d, b in t.facts.notes.get('defops', []))


def stands_for_any(typ, t):
    """A type variable (TYPE-08), and not a type of the program with such a name (REC-13)."""
    return is_variable(typ) and not any(named(typ.name, t) for named in NAMED)


def variable_has(interface):
    """A type variable has the interface where the :where of its defop names it (IFACE-15, IFACE-16); without it,
    E-TYP-13 at the defop (IFACE-03)."""
    def answer(whole, node, t):
        if not stands_for_any(whole, t):
            return None
        if not named_in_where(interface, whole, node, t):
            wants_where(interface, whole, node, t)
        return True
    return answer


def wants_where(interface, whole, node, t):
    """E-TYP-13 at the defop the node stands in, with the suggestion of every interface it lacks there (IFACE-03): one
    finding per line, that of the first defop there, whose text grows with each interface; a :where not written so has
    its finding already (IFACE-06). An instance has no :where: there it is at the method (IFACE-43)."""
    for form in t.facts.notes.get('instance-forms', []):
        for m in instance_parts(form)[2] if lies_in(node.path, form.path) else ():
            if lies_in(node.path, m[0].path):
                t.report('E-TYP-13', m[0].line, f'{m[0].items[0].text} braucht ({interface} {whole.name}) für eine weitere Typvariable; '
                                                'gib der Stelle im definterface einen festen Typ, oder schreibe einen defop')
    for d, b in t.facts.notes.get('defops', []):
        written = option_value(d, ':where')
        if lies_in(node.path, d.path) and (written is None or where_parts(written) is not None):
            lines = t.facts.notes.setdefault('lacking', {})
            first, lacking = lines.get(d.line, (d, ()))
            if first is not d:
                continue                                 # one finding per code and line (54-types)
            if (interface, whole.name) not in lacking:
                lacking = (*lacking, (interface, whole.name))
            lines[d.line] = d, lacking
            named = ' '.join(f'({i} {v})' for i, v in lacking)
            hidden = any(n.items[1].text != interface == written_name(n.items[1].text) for n in t.facts.notes.get('interfaces', []))
            t.found[('E-TYP-13', d.line)] = Finding('E-TYP-13', d.line, f'{b.name} braucht {named}; ' + (
                f'{interface} ist hier das der Bibliothek, das Interface des Programms verdeckt seinen Namen' if hidden else f'schreibe :where [{named}]'))


def derived_has(interface):
    """A record or an enum of the program has the interface after (derive I …) (IFACE-01, IFACE-35); a record has it from
    nothing else but an instance."""
    def answer(whole, node, t):
        if whole.name in t.facts.notes.get('derived', {}).get(interface, {}):
            return True
        if may_give(interface, whole, t.facts):
            return True                                  # FIND-15
        return False if interface == 'Eq' and is_record(whole, t) else None
    return answer


LIBRARY_INSTANCES = []    # (interface, type) for each instance the library has that no other chapter answers for (63-transitions: Lerp for Float)


def instance_has(interface):
    """The type has an instance the library or the program writes (IFACE-05)."""
    def answer(whole, node, t):
        key = (interface, show_type(whole))
        return True if key in LIBRARY_INSTANCES or key in t.facts.notes.get('instance-of', {}) else None
    return answer


def where_holds(interface, typ, node, t):
    """What :where asks at a use (IFACE-03, N14): a type of its own needs an instance of the interface, else E-TYP-12;
    a type variable of the defop the use stands in needs that interface in its :where, else E-TYP-13 at the defop; a
    :where not written so has its finding already (IFACE-06)."""
    def ready():
        whole = seen(typ, t)                              # (List ?) waits: which instance, once the literal is a type (NUM-08)
        return not isinstance(whole, Var) and (stands_for_any(whole, t) or not open_vars(whole))

    def check():
        whole = seen(typ, t)
        if stands_for_any(whole, t):
            note_yes(interface, interface in HAS, whole, node, t)
            if not named_in_where(interface, whole, node, t):
                wants_where(interface, whole, node, t)
        elif not has_instance(whole):
            lacking, inside = f'es gibt keine Instanz ({interface} {show_type(whole)})', has_instance(in_a_body(whole))
            if interface == 'Lerp' and shape(whole):
                where_holds(interface, whole.args[0], node, t)          # that of the texels is enough (FADE-52)
            elif not inside and has_instance(whole) is None:
                leave_open(t.facts, 'library', f'{interface} an {show_type(whole)} in Zeile {node.line}')
            else:
                t.lacking(lacking, node, inside)

    def has_instance(whole):
        """None where only the library knows."""
        both = (whole, Con('GpuValue', (whole,)))         # IFACE-38: such an instance is reported at itself
        written = any((interface, show_type(typ)) in t.facts.notes['instance-of'] for typ in both)
        for form, typ in t.facts.notes.get('instances-typed', []) if not says_all(whole) else ():
            written = written or instance_parts(form)[0].text == interface and fits(typ, whole, t.trail)     # with a hole in it, it may be this one
        if whole == ANY or written:
            return True
        answer = interface in HAS and has(interface, whole, node, t)     # it notes what is compared, also where the derive is wrong
        return any(may_give(interface, typ, t.facts) for typ in both) or answer
    t.soon(check, ready)
    t.facts.note('asks', (node, interface, typ))          # whose instance the run takes there (instances_taken)


def define_instances(t):
    """The body of each method of an instance, its parameters typed as the interface says for the type of the
    instance; a method missing, twice, unknown, with another number of parameters or with types is E-TYP-16 (IFACE-09).
    What the interface says nothing of is a hole, and the body is checked all the same (IFACE-41)."""
    for node, typ in t.facts.notes.get('instances-typed', []):
        iface, typ_node, methods = instance_parts(node)
        param, sigs = interfaces_of(t)[iface.text]
        names = [m.items[0].text for m, params, body in methods]
        if sorted(names) != sorted(sigs):
            t.report('E-TYP-16', node.line, f'die Instanz ({iface.text} {show_type(typ)}) hat nicht jede Methode genau einmal')
        for m, params, body in methods:
            sig = sigs.get(m.items[0].text)
            if sig is None and m.items[0].text in sigs and all(is_name(p) for p in params):
                body_type(body, t)                       # what its parameters are says neither of the two
                continue
            if sig is None or len(params) != len(sig.positional) or not all(is_name(p) for p in params):
                t.report('E-TYP-16', m.line, f'{m.items[0].text} passt nicht zum Interface {iface.text}')
            given = sig.positional if sig else []
            for i, p in enumerate(params):
                if parameter_named(p) is not None:
                    t.own[t.binding(m.path, i)] = substituted(given[i], {param: typ}) if i < len(given) else t.hole(p)
            got = body_type(body, t)
            if sig:
                t.expect(substituted(sig.result, {param: typ}), got, body[-1], f'das Ergebnis von {sig.name}')
    for node in t.facts.notes.get('instances-of-a-hole', []):
        for m, params, body in instance_parts(node)[2]:
            if all(is_name(p) for p in params):
                body_type(body, t)                       # no interface says what the parameters are (FIND-12)
            else:
                t.report('E-TYP-16', m.line, 'in einer Instanz stehen die Parameter einer Methode ohne Typen')


DEFOP_FAULTS.append(where_fault)
for interface in HAS:
    HAS[interface] += [variable_has(interface), derived_has(interface), instance_has(interface)]
ORDER.append(lambda whole, node, t: has('Ord', whole, node, t))
VALUED.append(':where')
DECLARE.append(declare_interfaces)
DECLARE.append(declare_where)
DECLARE.append(declare_instances)
DECLARE.append(declare_derives)
DEFINE.append(define_instances)
WHERE.append(where_holds)
```

![[IFACE-34]]

![[NR-41]]

![[NR-132]]

![[IFACE-19]]

![[IFACE-05]]

![[IFACE-40]]

![[IFACE-09]]

![[IFACE-41]]

![[IFACE-42]]

![[IFACE-18]]

## Gleichheit

![[IFACE-01]]

![[IFACE-02]]

![[IFACE-08]]

![[NR-44]]

![[IFACE-12]]

![[IFACE-14]]

## Welche Instanz ein Aufruf nimmt

Ein Aufruf einer Methode nimmt die Instanz für den Typ, der an der Stelle des Typparameters steht ([[IFACE-11]]). Im Lauf heißt das: Jeder Gebrauch eines `defop` oder einer Methode legt deren Typvariablen fest ([[ADR-0063]], Z4); steht er im Körper eines generischen `defop`, steht für dessen Typvariablen, was sein Aufruf festlegte. Der Name einer Methode bedeutet an jeder Stelle die Methode der Instanz, die dort gilt; die Methode rechnet wie ein `defop` an jedem Aufruf unter dem Ort des Aufrufs ([[DEFOP-03]]).

Welchen Typ eine Stelle im Lauf hat, sagt erst das ganze Programm; jeder Tick legt es unter `PROGRAM` ab ([[53-purity]]).

Zum Code, den eine Stelle im Lauf aufruft, gehört also von einer Methode nur die Instanz, die der Aufruf dort nimmt. `Code` ist er mit allem, was er aufruft, auch über andere, und vergleicht ihn Aufruf für Aufruf: Tauschen zwei Instanzen ihre Körper, ist es an jedem Aufruf ein anderer. Der Swap fragt danach, wenn er einen `every-when`-Körper vergleicht ([[EVERY-20]]). `lerp` und was in der Bibliothek mischt, wie `mix` und `xfade`, rufen die Instanzen von `Lerp` auf, die für ihre Werte gelten ([[IFACE-28]], [[FADE-52]]).

```python
@functools.lru_cache(maxsize=32)
def instances_in(trees):
    """For the run: the types each use of a defop or a method fixed for its type variables, the instances, and what each
    use asks of its types, but for that of a defop, whose body asks itself."""
    facts = typing(gather(trees)).facts
    defops = {use.path for use, defop in operator_names(facts)}
    asks = [ask for ask in facts.notes.get('asks', []) if named_there(ask[0]).path not in defops]
    uses = facts.notes.get('instantiated', {})
    second = {call.path: uses.get(uses_behind(head, facts)[-1].path) for call, head in facts.notes.get('calls', [])}     # a call under a second name
    return uses | {call: types for call, types in second.items() if types is not None}, facts.notes.get('instance-of', {}), facts.notes.get('interface-sigs', {}), asks


def instance_for(interface, typ, table):
    """The instance the program writes for this type, or None. In a GPU body a value on the GPU counts as its texel, as a part of
    another type too (GPU-79); on the top level the checker reports a type that has only that one (where_holds), save a raster, which mixes texel by texel
    (interpolated)."""
    return table.get((interface, show_type(typ)), table.get((interface, show_type(in_a_body(typ)))))


def named_there(node):
    """The name at a use: the head of a call, or the name as a value."""
    return node.items[0] if is_call(node) else node


@functools.lru_cache(maxsize=32)
def lifted_calls(trees):
    """For the run: the places of the calls of an own operator or method that a raster may lift. What the library mixes with an
    instance, it lifts itself where it has to (FADE-52)."""
    facts = typing(gather(trees)).facts
    own = {u.path for u in facts.uses if u.binding is not None}
    return {node.path for node, items in typing(facts).lifts if node.items[0].path in own}


def types_at(path, trees):
    """What the type variables stand for around a place in the run: each call on the way from main to the place fixed
    those of what it calls (Z4), and the type variables of a defop stand for what its call gave."""
    uses, bindings = instances_in(trees)[0], {}
    for call in way_to(path)[:-1]:
        if call in uses:                                 # an element of a for-each is no use: there they stand for what they stood for
            bindings = {n: substituted(typ, bindings) for n, typ in uses[call].items()}
    return bindings


def type_at(path, name, trees):
    """The type a type variable has at the place of a use, in the run."""
    uses, place = instances_in(trees)[0], written(path)
    fresh = uses[place] if place in uses else uses[place[:-1]]       # a name as a value, or the head of a call
    return substituted(fresh[name], types_at(path, trees))


@dataclass
class Method:
    """What the name of a method means in the run: at each place it stands, the method of the instance its type
    there takes (N14); in a GPU body a value on the GPU takes that of its texel (GPU-79)."""
    interface: str
    name: str
    trees: tuple
    env: object

    def at(self, node):
        table, sigs = instances_in(self.trees)[1:3]
        typ = type_at(node.path, sigs[self.interface][0], self.trees)
        if ANY in parts_of(typ):                         # which method it is, the hole leaves open (HOLE-03)
            raise Missing(HOLE, node)
        inst = instance_for(self.interface, typ, table)
        assert inst is not None, f'{self.name} in Zeile {node.line}: keine Instanz für {show_type(typ)}; der Prüfer meldet E-TYP-12'
        return Bound(next(m for m, params, body in instance_parts(inst)[2] if m.items[0].text == self.name), self.env, self.trees)


@dataclass
class Bound:
    """The method of one instance: like a defop, it computes at each call under the place of the call."""
    method: object        # (methode [p …] körper) as the instance writes it
    env: object
    trees: tuple

    def __call__(self, args, run, call):
        if written(call.path) in lifted_calls(self.trees):
            return OVER_TEXELS[0](args, lambda values: self.computed(values, run, call), f'der Aufruf in Zeile {call.line}', call, run)
        return self.computed(args, run, call)

    def computed(self, args, run, call):
        inst = instance(self.method, call)
        for before in CALLING:                           # a method that calls itself has a depth like a defop (PURE-30)
            run = before(inst, self.env, run)
        names = [p.text for p in inst.items[1].items]
        return evaluate_body(inst.items[2:], parameters(inst, dict(zip(names, args)), self.env, run), run)


def define_methods(trees, env):
    for tree in trees:
        if is_call(tree) and tree.items[0].text == 'definterface' and one_parameter(tree):
            for m, params, result in interface_parts(tree)[2]:
                env.values[m.items[0].text] = Method(tree.items[1].text, m.items[0].text, trees, env)
                env.places[m.items[0].text] = tree.path


def method_calls(facts):
    """The calls of methods, each with the methods it may run: that of the instance for its type, or where the call stands
    in a defop and its type is a type variable there, that of each instance."""
    found, notes = [], typing(facts).facts.notes
    homes = {node.path: node for node in facts.notes.get('interfaces', [])}
    for call, head in facts.notes.get('calls', []):
        name = uses_behind(head, facts)[-1]
        node = homes.get(name.binding.place) if name.binding is not None else None
        place = call.path if name is head else name.path
        if node is None or place not in notes.get('instantiated', {}):
            continue
        typ = resolved(notes['instantiated'][place][node.items[2].items[0].text])
        taken = instance_for(node.items[1].text, typ, notes['instance-of'])
        found.append((call, [m for inst, own in notes.get('instances-typed', []) if inst.items[1].text == node.items[1].text
                             and (is_variable(typ) or inst is taken)
                             for m, *_ in instance_parts(inst)[2] if m.items[0].text == name.name]))
    return found


METHOD_CALLS.append(method_calls)


def choosing(use, types, facts):
    """Of the types that a use fixes for the type variables of what it names, those that choose where it leads: of a method
    only that of the parameter of its interface (IFACE-11), whatever further type variables it has."""
    homes = {node.path: node for node in facts.notes.get('interfaces', [])}
    home = homes.get(use.binding.place) if use.binding is not None else None
    return types if home is None else {name: typ for name, typ in types.items() if name == home.items[2].items[0].text}


def may_mean(use, method, facts):
    """May the name at this use mean this method? Its type there says of which instance it is; where a type variable or a
    hole stands for the type, it may be any. What the library mixes with has no binding, and computes with those of Lerp."""
    if use.binding is None:
        wanted = [typ for node, interface, typ in facts.notes.get('asks', []) if interface == 'Lerp' and node.path == use.path[:-1]]
        if not wanted or any(resolved(part) == ANY or is_variable(resolved(part)) for typ in wanted for part in parts_of(typ)):
            return True
        return any(lies_in(method.path, inst.path) for typ in wanted for inst in instances_at('Lerp', typ, facts.notes['instance-of'], facts.notes['fields']))
    name, uses, table = use.binding.name, facts.notes.get('instantiated', {}), facts.notes.get('instance-of', {})
    fresh = uses.get(use.path) or uses.get(use.path[:-1]) or {}          # a name as a value, or the head of a call
    shown = [show_type(as_there) for typ in choosing(use, fresh, facts).values() for as_there in (typ, in_a_body(typ))]
    met = [inst for (interface, typ), inst in table.items() if typ in shown and any(m.items[0].text == name for m, _, _ in instance_parts(inst)[2])]
    return not met or any(lies_in(method.path, inst.path) for inst in met)


TAKES.append(may_mean)


def instances_at(interface, typ, table, fields, met=()):
    """The instances the program writes that compute at a type: its own; without one, for a raster, a value on the GPU,
    a pair or a record those of its parts, as Lerp mixes them (IFACE-28, FADE-52). table: the instances by interface and
    type; fields: the types of the fields of each record."""
    typ = resolved(typ)
    own = instance_for(interface, typ, table)
    if own is not None:
        return [own]
    if isinstance(typ, Var) or typ in met:               # a record that holds itself has its finding (TYPE-11)
        return []
    parts = typ.args if shape(typ) or typ.name == 'Pair' else fields.get(typ.name, {}).values()
    return [inst for part in parts for inst in instances_at(interface, part, table, fields, (*met, typ))]


def instances_taken(path, trees):
    """For the run: each use in the part of the program at this place that takes instances, with the place where a method of
    them computes: the method it names, or that of Lerp where a form of the library such as mix asks for it."""
    uses, table, sigs, asks = instances_in(trees)
    return [(node, place_beside(path, node.path) + (AT,) + m.path) for node, interface, typ in asks if lies_in(node.path, written(path))
            for inst in instances_at(interface, substituted(typ, types_at(path, trees)), table, fields_in(trees))
            for m, params, body in instance_parts(inst)[2]
            if m.items[0].text == named_there(node).text or named_there(node).text not in sigs[interface][1]]


class Called(str):
    """The step AT from the place of a function into its body, for a call that has the function as a value. It is the same
    step to everyone who asks for a place; only it knows the place of the function and that of the call."""


def into_body(function, call):
    """The place in the run of the body of the function at this place, at this call."""
    step = Called(AT)
    step.function, step.caller = function, call
    return function + (step,)


def place_beside(path, place):
    """The place in the run of what stands at this written place in the body the path lies in: of the program, of a defop or
    of a method; from the body of a fn also what stands around the fn."""
    around = path[:len(path) - len(written(path))]
    if around and isinstance(around[-1], Called) and not lies_in(place, written(around[-1].function)):
        return place_beside(around[-1].function, place)
    return around + place


@dataclass(eq=False)
class Code:
    """The code that computes at some places of the run: the text(place) of what stands there, and what each call in it
    leads to, also through that. calls(place) names them: the place where each is written, and the place it leads to.
    apart(place) gives the written place, with what else tells the code there from that of another call."""
    places: list
    text: object
    calls: object
    trees: tuple
    apart: object = written

    def called(self, place):
        """What is called there, in the order in which it is written, beside where in the text the call stands."""
        begin = len(written(place))
        return [(use[begin:], led) for use, led in sorted(self.calls(place), key=lambda call: call[0])]

    def __eq__(self, other):
        """The same text everywhere, and call by call the same code: two operators that change their bodies are another
        code. Each place is compared once for the types its instance can tell apart."""
        todo, seen = [(list(enumerate(self.places)), list(enumerate(other.places)))], []
        while todo:
            mine, theirs = todo.pop()
            if [call for call, p in mine] != [call for call, p in theirs]:
                return False
            for p, q in zip([p for call, p in mine], [q for call, q in theirs]):
                here = [(side.apart(at), told_apart(types_at(at, side.trees), side.trees)) for at, side in ((p, self), (q, other))]
                if here not in seen:
                    seen.append(here)
                    if self.text(p) != other.text(q):
                        return False
                    todo.append((self.called(p), other.called(q)))
        return True


def told_apart(types, trees):
    """What of these types an instance of the program can tell apart: only what computes at each. So a defop that calls
    itself with ever larger types comes to an end."""
    table, fields = instances_in(trees)[1], fields_in(trees)
    return {n: {(i, inst.path) for i, of in table for inst in instances_at(i, typ, table, fields)} for n, typ in types.items()}


DEFINED.append(define_methods)
MEANINGS.append(lambda value, node, called, run: value.at(node) if isinstance(value, Method) else value)
```

Eine Methode, die sich selbst aufruft, liegt so tief wie ein `defop`, der es tut; das Modell zählt sie ebenso ([[PURE-30]], [[PURE-31]]):

```fuga clean value=_
(definterface Tief [t] (tief [(x t)] -> t))
(instance Tief Int (tief [n] (if (< n 1) 0 (+ 1 (tief (- n 1))))))
(tief 1000)
```

```fuga clean value=999
(definterface Tief [t] (tief [(x t)] -> t))
(instance Tief Int (tief [n] (if (< n 1) 0 (+ 1 (tief (- n 1))))))
(tief 999)
```

![[IFACE-11]]

![[IFACE-36]]

![[IFACE-38]]

![[NR-153]]

## Methoden sind umgebungsfrei

Eine Methode ist umgebungsfrei ([[PURE-44]], [[PURE-45]]): Liest sie etwas, auch über einen Aufruf, oder hat sie Zustand oder eine Wirkung, steht E-FREI-01 in der Instanz ([[PURE-21]], [[PURE-22]]), an dem, was liest oder Zustand hat, oder am Aufruf, der dorthin führt, und der Satz der Meldung nennt den Weg ([[PURE-24]], [[PURE-10]]). Weil Gelesenes und Zustand hier denselben Code haben, fragt der Prüfer bei einem `(entered?)` in der Methode nicht, ob es eine Zelle ist oder liest; jedes ist ein Befund, auch im Körper eines Elements ([[EACH-39]]). Ein Aufruf steht einmal da ([[PURE-57]]), mit dem Weg zur Zelle, auch zum Bit eines Elements, oder zum Gelesenen ([[DEFOP-19]], [[DEFOP-17]]). Was außer `(entered?)` liest, sagen spätere Kapitel (`READERS` in [[52-defop]], [[PORT-22]]). Der bloße Name eines Operators zählt wie sein Aufruf, denn er steht für den `fn`, der den Operator dort aufruft ([[FN-05]], [[FN-16]]), auch im Innern eines Operators, den die Methode aufruft. Ruft die Methode eine Funktion auf, die sie als Argument bekommt, liest die Funktion dort, wo sie steht, und die Methode bekommt keinen Befund ([[PURE-23]]). Ein `prev` auf einen Namen, den die Methode nicht bindet, hat seine Zelle dort, wo der Name definiert ist, wie im Körper eines Operators ([[DEFOP-20]]); die Methode liest ihn nur. An einer Wirkung in einer Methode hält das Modell an (Kasten `effect-purity` in [[62-effects]]).

```python
def way_to_read(defop, facts, seen=()):
    """The way from the defop to what it reads, as a text; None if there is none."""
    if id(defop) in seen:
        return None
    name = defop.items[1].text
    for line, path, what in readings(facts) + [(e.line, e.path, '(entered?)') for e in facts.notes.get('entered', [])]:
        if lies_in(path, defop.path):
            return f'{name}: {what} in Zeile {line}'
    for use, callee in operator_names(facts):
        if lies_in(use.path, defop.path):
            rest = way_to_read(callee, facts, seen + (id(defop),))
            if rest is not None:
                return f'{name}, {rest}'
    return None


@rule('PURE-22')
def not_free_of_environment(facts):
    """E-FREI-01 in the instance where a method reads, holds state or acts: at what reads or holds state, or once at each call that
    leads there (PURE-21, PURE-24); the bare name of an operator is the fn that calls it there (FN-05)."""
    lines = {id(head): call.line for call, head in facts.notes.get('calls', [])}
    for node in facts.notes.get('instance-forms', []):
        interface, typ, methods = instance_parts(node)
        for m, params, body in methods:
            sites = [(line, f'{what} in Zeile {line}') for line, what in cells_in_body(m, facts)]
            sites += [(e.line, f'(entered?) in Zeile {e.line}') for e in facts.notes.get('entered', [])
                      if lies_in(e.path, m.path) and not branch_between(m, e, facts) and not element_between(m, e)]    # else it is among the cells
            sites += [(line, f'{what} in Zeile {line}') for line, path, what in readings(facts) if lies_in(path, m.path)]
            for use, defop in operator_names(facts):
                what = way_to_cell(defop, facts) or way_to_read(defop, facts)
                if what and lies_in(use.path, m.path):
                    sites.append((lines.get(id(use), use.line), what))
            for line, what in sites:
                yield Finding('E-FREI-01', line, f'die Methode {m.items[0].text} der Instanz {interface.text} {text_of(typ)} ist nicht umgebungsfrei: {what}')
```

Ein `prev` auf `tick-dt`, das die Methode nicht bindet: Seine Zelle liegt nicht in der Methode. [[DEFOP-20]] spricht vom Körper eines Operators; dass eine Methode darin wie ein Operator gelesen wird, ist eine Lesart ([[ADR-0063]]). Wo `tick-dt` definiert ist, kennt das Modell nicht, und am `prev` darüber hält es an (Kasten `time-values` in [[60-islands]]). Dass die Methode `tick-dt` liest, meldet der Prüfer trotzdem:

```pycon
>>> facts = gather(read('''(definterface Z [t] (z [(x t)] -> Float))
... (instance Z Float (z [x] (seconds (prev tick-dt (seconds 0.0)))))
... (z 1.0)'''))
>>> [(f.code, f.line) for f in not_free_of_environment(facts)], [q.split(':')[0] for q in facts.undetermined]
([('E-FREI-01', 2)], ['time-values'])
```

F28 aus der Probe ohne seine Kopfzeilen, mit der Deklaration des Controls ([[PURE-22]]): Der Befund steht in Zeile 6, und an nichts hält das Modell an:

```pycon
>>> facts = gather(read('''(Control traegheit :default 0.5)
... (definterface Lerp [t]
...   (lerp [(a t) (b t) (w Float)] -> t))
...
... (instance Lerp Float
...   (lerp [a b w] (+ a (* (- b a) (* w (control traegheit))))))
...
... (let [x (lerp 0.0 1.0 0.5)]
...   (output main (fill (rel 1.0) x)))'''))
>>> [(f.code, f.line) for f in not_free_of_environment(facts)], sorted(q.split(':')[0] for q in facts.undetermined)
([('E-FREI-01', 6)], [])
```

Führt ein Aufruf über mehrere Operatoren zum Gelesenen, nennt der Satz der Meldung jeden davon, auch wo ein Operator sich selbst aufruft. Der Befund steht am Aufruf, also in der Zeile seiner Klammer, hier 6:

```pycon
>>> facts = gather(read('''(Control z :default 0.5)
... (defop liest [] -> Float (control z))
... (defop kreis [(n Int)] -> Float (if (< 0 n) (kreis (- n 1)) (liest)))
... (definterface Pruef [t] (pruef [(x t)] -> Float))
... (instance Pruef Int
...   (pruef [x] (
...     kreis x)))
... (pruef 1)'''))
>>> [(f.code, f.line, f.text) for f in not_free_of_environment(facts)]
[('E-FREI-01', 6, 'die Methode pruef der Instanz Pruef Int ist nicht umgebungsfrei: kreis, liest: (control z) in Zeile 2')]
```

Der Weg führt auch über den bloßen Namen eines Operators im Innern eines anderen, hier `frisch` in `innen`:

```pycon
>>> facts = gather(read('''(defop frisch [(y Float)] -> Float (if (entered?) y 0.0))
... (defop wende [(g (Fn [Float] Float)) (x Float)] -> Float (g x))
... (defop innen [(x Float)] -> Float (wende frisch x))
... (definterface Pruef [t] (pruef [(x t)] -> Float))
... (instance Pruef Float (pruef [x] (innen x)))
... (pruef 3.0)'''))
>>> [(f.code, f.line, f.text) for f in not_free_of_environment(facts)]
[('E-FREI-01', 5, 'die Methode pruef der Instanz Pruef Float ist nicht umgebungsfrei: innen, frisch: (entered?) in Zeile 1')]
```

## `:where`

![[IFACE-03]]

![[NR-95]]

![[IFACE-15]]

![[IFACE-16]]

![[NR-96]]

![[NR-249]]

![[IFACE-43]]

![[IFACE-17]]

## Die Interfaces der Bibliothek

Vier Interfaces gibt die Bibliothek, und `derive` schreibt sie: `Eq` für `=`, `Ord` für `<`, `Hash` für `hash` und das Salz von `random`, `Lerp` für `lerp`. Welche Typen `Eq` von selbst haben, sagt [[IFACE-01]], welche `Lerp`, sagen [[FADE-19]] und [[LIB-40]]; Paare, Listen und Maps stehen in [[85-data]] ([[DATA-07]], [[DATA-38]]). Die Sätze kommen aus dem Paket „Text und Daten“ ([[ADR-0112]]).

![[IFACE-35]]

![[IFACE-20]]

![[IFACE-29]]

![[IFACE-31]]

![[IFACE-32]]

## `Ord`

![[IFACE-21]]

![[IFACE-22]]

![[IFACE-23]]

![[IFACE-24]]

## `Hash`

![[IFACE-25]]

![[IFACE-26]]

![[IFACE-27]]

## `Lerp`

![[IFACE-28]]

![[IFACE-37]]

![[NR-122]]

![[IFACE-30]]

## Was das Modell noch nicht enthält

Ein `derive` oder `:where` mit einem Interface, das weder das Programm noch dieses Kapitel nennt, kennt nur die Bibliothek, und das Modell hält an (Kasten `library` in [[20-expressions]]).
