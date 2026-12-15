---
type: chapter
title: "Module"
status: draft
date: 2026-12-15
needs:
  - "[[52-defop]]"
  - "[[56-records]]"
  - "[[59-interfaces]]"
  - "[[61-ports]]"
  - "[[67-rasters]]"
---
# Module

Das Kapitel bringt die Regeln des Pakets Module ([[ADR-0073]]): was ein Modul ist, welche Module zum Programm gehören, was die Formen `module` und `use` tun, welche Namen ein Modul sieht und wie es einen für sich behält. Wie ein Beispiel ein Programm aus mehreren Modulen schreibt und wie der Treiber den Korpus liest, sagt [[ADR-0075]]. Wohin `main` sendet, steht in [[61-ports]] ([[PORT-32]] bis [[PORT-36]]).

Eingebaut heißen hier die Namen aus kern 1.3, die Fälle `Ok`, `Err`, `Some` und `None` (kern 2 Nr. 4) und die eingebauten Typen. Ein Modul des Projekts ist jedes Modul, das kein Modul der Bibliothek ist; welche Module die Bibliothek hat, sagt NM, und das Modell kennt keines (Kasten `library-modules`).

## Ein Programm aus mehreren Modulen

Ein Beispiel aus mehreren Modulen steht in einem Block: Eine Zeile `;; ---` trennt die Module, das erste ist das Wurzelmodul, und die Zeilen zählen durch den ganzen Block ([[ADR-0075]] Satz 1). Für Fuga ist die Zeile ein Kommentar. Ein Modul hinter der ersten Trennzeile, das kein `(module …)` hat, könnte kein `use` erreichen; ein solcher Block ist falsch geschrieben, und das Modell lehnt ihn ab.

Der Leser macht aus den Modulen eines Programms die Bäume eines Programms ([[10-reading]], `PROGRAMS`). Er nimmt das Wurzelmodul und jedes Modul, das `use` von dort erreicht ([[MOD-33]]), in der Folge des Blocks. Hat das Programm mehr als ein Modul, gibt er jedem Namen, den ein Modul definiert, seinen Namen im Programm: den Namen mit der Nummer des Moduls in geschweiften Klammern, `glow{1}`. Kein Wort eines Texts trägt eine geschweifte Klammer ([[READ-01]]), also trifft kein solcher Name einen geschriebenen. Den Namen einer Island lässt er, wie er ist; er ist im Programm eindeutig ([[MOD-15]]). Dann schreibt er in jedem Modul jedes Wort um, das einen solchen Namen meint, so wie das Modul ihn sieht: einen eigenen, einen, den `use` bringt, oder einen mit Vorsatz. Was nach den Regeln keinen Namen des Programms meint, bleibt, wie es ist. Ein Ausdruck auf oberster Ebene eines Moduls, das nicht das Wurzelmodul ist, kommt nicht ins Programm; [[MOD-25]] meldet ihn. Alle anderen Kapitel sehen danach ein Programm, wie es in einer Datei stünde, mit den Zeilen des Blocks.

Wo ein Wort einen Namen meint, den das Modul nicht sieht, schreibt der Leser es trotzdem auf den Namen um, den es meinen könnte, und merkt es sich; der Befund steht dann bei der Regel, die ihn meldet ([[MOD-12]], [[MOD-13]], [[MOD-23]]), und was an diesem Wort hängt, bekommt keinen eigenen Befund („Was wegen der Ursache ohne Wert bleibt, steht in ihr und ist keine eigene Meldung.“, `ne-abschluss.md` 9 Punkt 2).

Nicht umgeschrieben werden die Wörter, die keinen Namen eines Moduls nennen: das Feld eines Records oder eines Payloads, der Name einer Island, eines Ports, eines Controls und einer Deklaration, ein Ziel hinter `->` und alles in `module` und `use`. Ein Wort, das ein `let`, ein Parameter oder ein Muster bindet, schreibt der Leser im ganzen Modul gleich um; so bleibt die Bindung, was sie war ([[LET-08]]).

```python
SEPARATOR = ';; ---'


@dataclass(eq=False)
class Module:
    name: object          # the name its (module …) gives it; None for a root module without one (MOD-32)
    forms: list           # its forms on the top level, as the reader gave them
    index: int            # its place in the block; 0 is the root module
    places: list = field(default_factory=list)     # the places of its forms in the program, (k,) each
    dropped: list = field(default_factory=list)    # its expressions on the top level, where it is not the root (MOD-25)
    outside: bool = False     # a use of it names a module that is not in the program (MOD-46, MOD-52)


@dataclass
class Modules:
    block: list           # every module of the block, the root first
    program: list         # the root and every module use reaches from it (MOD-33)
    forced: list          # (code, place, word, module) where a word means a name the module does not see


class Program(tuple):
    """The trees of a program; modules says what the reader found about its modules."""
    modules = None


def is_form(tree, head):
    return is_call(tree) and tree.items[0].text == head


def pieces(text, trees):
    """The modules of a block (ADR-0075 sentence 1): a line ;; --- divides them, the first is the root."""
    cuts = [n for n, line in enumerate(text.split('\n'), 1) if line.strip() == SEPARATOR]
    out = [Module(None, [], k) for k in range(len(cuts) + 1)]
    for tree in trees:
        out[sum(c < tree.line for c in cuts)].forms.append(tree)
    for m in out:
        form = next((t for t in m.forms if is_form(t, 'module')), None)
        m.name = text_of(form.items[1]) if form is not None and len(form.items) > 1 else None
        if m.index and form is None:
            raise ValueError(f'das {m.index + 1}. Modul des Blocks hat kein (module …), und kein use kann es erreichen')
    return out


def named(use):
    """The modules a use names: what stands before its first keyword."""
    out = []
    for item in use.items[1:]:
        if is_keyword(item):
            break
        out.append(text_of(item))
    return out


def uses_of(module):
    return [t for t in module.forms if is_form(t, 'use')]


def options_of(form, start):
    """The pairs of a keyword and its value from position start on; None where they are not written as pairs."""
    items = form.items[start:]
    if len(items) % 2 or not all(is_keyword(k) for k in items[::2]):
        return None
    return [(k.text, v) for k, v in zip(items[::2], items[1::2])]


def reached(block):
    """The root and every module of the block that use reaches from it, each once, in the order of the block (MOD-33)."""
    found, todo = [], [block[0]]
    while todo:
        m = todo.pop()
        if m not in found:
            found.append(m)
            todo += [b for b in block if b.name in {n for u in uses_of(m) for n in named(u)}]
    return sorted(found, key=lambda m: m.index)


def carried(module):
    """(name, kind, owner) for each name a module defines on the top level: the kinds defop, type, case, interface,
    method and island; a case and a method name their enum or interface as owner (MOD-01, MOD-14)."""
    out = []
    for t in module.forms:
        head = t.items[0].text if is_call(t) else None
        if head in ('defop', 'defisland') and len(t.items) > 1 and is_name(t.items[1]):
            out.append((t.items[1].text, 'defop' if head == 'defop' else 'island', None))
        elif head == 'defrecord' and record_parts(t) is not None:
            out.append((t.items[1].text, 'type', None))
        elif head == 'defenum' and enum_parts(t) is not None:
            name, cases = enum_parts(t)
            out += [(name.text, 'type', None)] + [(c.text, 'case', name.text) for c, payload in cases]
        elif head == 'definterface' and interface_parts(t) is not None:
            name, params, methods = interface_parts(t)
            out += [(name.text, 'interface', None)] + [(m.items[0].text, 'method', name.text) for m, ps, r in methods]
    return out


def private(module):
    """The names (module m :private [a …]) names (MOD-26)."""
    form = next((t for t in module.forms if is_form(t, 'module')), None)
    pairs = options_of(form, 2) if form is not None else None
    return {text_of(n) for k, v in pairs or () if k == ':private' and isinstance(v, Seq) for n in v.items}


def public(module):
    """name -> kind for what other modules can see of a module: not what :private names, and not a case or a method
    whose enum or interface it names (MOD-26, MOD-28, MOD-29)."""
    hidden = private(module)
    return {n: kind for n, kind, owner in carried(module) if n not in hidden and owner not in hidden}


def in_program(module, name, kind, many):
    """The name of a definition in a program of more than one module: with the number of its module in braces. An
    island keeps its name (MOD-15)."""
    return name if kind == 'island' or not many else f'{name}{{{module.index}}}'


@dataclass
class Sight:
    """What one module sees: its own names and those use brings, each with its name in the program."""
    own: dict             # name -> name in the program
    brought: dict         # name -> [name in the program, …], one for each module whose use brings it without a prefix
    prefixed: dict        # x -> module, for each (use m :as x); None where m is not in the program
    islands: set          # the islands it sees (MOD-14)
    outside: bool = False     # a use names a module that is not in the program (MOD-52)


def sight(m, program, many):
    own = carried(m)
    s = Sight({n: in_program(m, n, kind, many) for n, kind, owner in own if kind != 'island'}, {}, {},
              {n for n, kind, owner in own if kind == 'island'})
    for use in uses_of(m):
        pairs = dict(options_of(use, 1 + len(named(use))) or ())
        only = pairs.get(':only')
        for name in named(use):
            found = [u for u in program if u.name == name]
            s.outside = s.outside or not found
            if ':as' in pairs:
                s.prefixed[text_of(pairs[':as'])] = found[0] if found else None
                continue
            for u in found:
                for n, kind in public(u).items():
                    if only is not None and n not in {text_of(x) for x in getattr(only, 'items', ())}:
                        continue
                    if kind == 'island':
                        s.islands.add(n)
                    elif n not in s.own and in_program(u, n, kind, many) not in s.brought.get(n, []):
                        s.brought.setdefault(n, []).append(in_program(u, n, kind, many))
    return s


def is_prefixed(word):
    """A name in which a / stands between two characters (MOD-20)."""
    return '/' in word[1:-1]


def given(word):
    """A name the language gives without a definition, as far as the model knows it: a form, an operator, a name of a
    chapter, a type or a case of the language, and what decided text gives the library (MOD-05)."""
    return any(word in names for names in (CORE_FORMS, FORMS, SCANNERS, OPERATORS, NAMES, GIVEN, LIBRARY_NAMES))


def meaning(word, s, m, program, many):
    """(the word in the program, the code where it means a name the module does not see, else None)."""
    if word in s.own:
        return s.own[word], None                          # a definition of a name with a prefix: MOD-24 reports it
    if is_prefixed(word):
        alias, _, name = word.partition('/')
        u = s.prefixed.get(alias)
        if alias in s.prefixed and u is None:
            return word, None                             # a module that is not in the program (library-modules)
        if u is not None and name in public(u):
            return in_program(u, name, public(u)[name], many), None
        return elsewhere(name, ([u] if u is not None else []) + program, many, word), 'E-NAME-07'
    if word in s.brought:
        return s.brought[word][0], 'E-NAME-06' if len(s.brought[word]) > 1 else None
    if given(word):
        return word, None
    new = elsewhere(word, [u for u in program if u is not m], many, None)
    return (word, None) if new is None else (new, None if s.outside else 'E-NAME-07')


def elsewhere(name, modules, many, otherwise):
    """The name in the program of the first of these modules that carries the name; otherwise where none does."""
    return next((in_program(u, n, kind, many) for u in modules for n, kind, owner in carried(u) if n == name), otherwise)


def kept(node, top):
    """The places under a form, counted from the form, where a word names no definition of a module: the field of a
    record or of a payload, the name of an island, a port, a control or a declaration, and a target."""
    if not is_call(node):
        return set()
    head, items = node.items[0].text, node.items
    if head == 'defrecord':
        return {(i, 0) for i, f in enumerate(items) if i > 1 and is_call(f)}
    if head == 'defenum':
        return {(i, j, 0) for i, c in enumerate(items) if i > 1 and is_call(c)
                for j, p in enumerate(c.items) if j and is_call(p) and len(p.items) == 2 and p.items[0].text[:1].islower()}
    if head == 'defisland':
        return {(1,)} | {place for i, v in enumerate(items) if isinstance(v, Seq) and v.open == '['
                         for j, e in enumerate(v.items) if isinstance(e, Seq) for place in island_entry(e, (i, j))}
    if head in ('port', 'control'):
        return {(1,), (2,)}
    if head in ('send', 'emit'):
        return {(i + 1,) for i, x in enumerate(items) if text_of(x) == '->'}
    return {(1,)} if top and is_declaration(node) else set()


def island_entry(entry, place):
    """In an entry (name Typ :from i …) of an island: its name, and the island after :from."""
    return [place + (0,)] + [place + (k + 1,) for k, x in enumerate(entry.items) if text_of(x) == ':from']


def renamed(node, place, rename, skip=frozenset()):
    """The node with each word as rename gives it, but not at the places skip names, counted from the node."""
    if () in skip:
        return node
    if isinstance(node, Atom):
        return rename(node, place)
    if is_form(node, 'module') or is_form(node, 'use'):
        return node
    skip = set(skip) | kept(node, len(place) == 1)
    return Seq(node.open, tuple(renamed(item, place + (i,), rename, {p[1:] for p in skip if p[:1] == (i,)})
                                for i, item in enumerate(node.items)), node.line)


def island_words(node, place):
    """(place, word) for each name of an island a form reads: (port i …) and :from i (MOD-13, MOD-14)."""
    out = []
    if is_form(node, 'port') and len(node.items) > 1:
        out.append((place + (1,), node.items[1].text))
    for p in (kept(node, False) if is_form(node, 'defisland') else ()):
        if p[-1] and len(p) == 3:
            out.append((place + p, node.items[p[0]].items[p[1]].items[p[2]].text))
    for i, item in enumerate(node.items if isinstance(node, Seq) else ()):
        out += island_words(item, place + (i,))
    return out


def definition(tree):
    """module, use, a definition or a declaration: what may stand on the top level of a module that is not the root."""
    return is_call(tree) and tree.items[0].text in DEFINITIONS or is_declaration(tree)


def modules_read(text, trees):
    """The trees of the program a text writes: the root module and what use reaches from it, with the names of the
    program; and what the reader found about the modules."""
    block = pieces(text, trees)
    program = reached(block)
    many, flat, forced = len(program) > 1, [], []
    islands = {n: u for u in program for n, kind, owner in carried(u) if kind == 'island'}
    for m in program:
        s = sight(m, program, many)
        m.outside = s.outside

        def rename(atom, place, m=m, s=s):
            first, dot, rest = atom.text.partition('.')
            if not is_name(Atom(first, atom.line)):
                return atom
            new, code = meaning(first, s, m, program, many)
            if code is not None:
                forced.append((code, place, first, m))
            return Atom(new + dot + rest, atom.line)
        for tree in m.forms:
            if m.index and not definition(tree):
                m.dropped.append(tree)
                continue
            k = len(flat)
            m.places.append((k,))
            flat.append(placed(renamed(tree, (k,), rename), (k,)))
            forced += [('E-NAME-07', place, w, m) for place, w in island_words(tree, (k,))
                       if w in islands and islands[w] is not m and w not in s.islands and not s.outside]
    out = Program(flat)
    out.modules = Modules(block, program, forced)
    return out


PROGRAMS.append(modules_read)
```

Hat der Text keine Trennzeile, ist er ein Modul, und der Leser gibt seine Bäume, wie sie sind:

```pycon
>>> [text_of(t) for t in read('(module haupt)\n(defop f [] -> Int 1)\n(f)')]
['(module haupt)', '(defop f [] -> Int 1)', '(f)']
>>> [m.name for m in read('(module haupt)\n(f)').modules.program], read('1').modules.program[0].name is None
(['haupt'], True)
```

Mit zwei Modulen tragen die Namen ihre Nummer; der Name im Wurzelmodul meint den aus `fx`, den `use` bringt:

```pycon
>>> [text_of(t) for t in read('(use fx)\n(glow 1.0)\n;; ---\n(module fx)\n(defop glow [(x Float)] -> Float x)')]
['(use fx)', '(glow{1} 1.0)', '(module fx)', '(defop glow{1} [(x Float)] -> Float x)']
```

Ein Feld, ein Port, eine Island und ein Ziel behalten ihr Wort, auch wo ein Modul einen gleichnamigen `defop` hat; der Record, das Enum und sein Fall tragen die Nummer ihres Moduls:

```pycon
>>> text = ('(use a)\n(defrecord P (x Float))\n(defisland x :tick 60 :out [(x Int :init 0)] (send 1 -> x))\n'
...         '(defenum E (C (x Float)))\n(+ (port x x) (x))\n;; ---\n(module a)\n(defop x [] -> Int 2)')
>>> [text_of(t) for t in read(text)][1:5]
['(defrecord P{0} (x Float))', '(defisland x :tick 60 :out [(x Int :init 0)] (send 1 -> x))', '(defenum E{0} (C{0} (x Float)))', '(+ (port x x) (x{1}))']
```

Ein Modul hinter der ersten Trennzeile ohne `(module …)` kann kein `use` erreichen:

```pycon
>>> read('(use fx)\n;; ---\n(defop f [] -> Int 1)')
Traceback (most recent call last):
ValueError: das 2. Modul des Blocks hat kein (module …), und kein use kann es erreichen
```

![[MOD-32]]

![[MOD-33]]

![[MOD-47]]

![[MOD-51]]

## Die Formen `module` und `use`

`(module name)` steht zuerst, `(use a b c)` danach an beliebiger Stelle auf oberster Ebene (kern 2 Nr. 7, W10). Beide sind Definitionen (kern 1.1) und gehören nicht zu `main` ([[TICK-03]]). Der Prüfer liest sie nicht als Ausdrücke: Was in ihnen steht, nennt Module und Namen, kein Wort darin ist ein Name, den das Programm bindet.

```python
@scanner('module')
def scan_module(node, scope, owner, facts):
    if len(node.path) > 1:
        facts.note('nested-modules', node)


SCANNERS['use'] = scan_module


def module_of(place, facts):
    """The module in which the form at this place of the program stands."""
    return next(m for m in facts.modules.program if place[:1] in m.places)


def own_words(m, form):
    """What may stand after :private: a name the module defines or declares and that is no case (MOD-27)."""
    names = {n for n, kind, owner in carried(m) if kind != 'case'}
    return names | {text_of(t.items[1]) for t in m.forms if is_declaration(t) and len(t.items) > 1}
```

![[MOD-34]]

![[MOD-35]]

![[MOD-36]]

![[MOD-37]]

![[MOD-38]]

![[MOD-39]]

![[MOD-40]]

![[MOD-41]]

![[MOD-42]]

![[MOD-43]]

![[MOD-44]]

![[MOD-45]]

![[MOD-46]]

![[MOD-52]]

## Welche Namen ein Modul sieht

Wo der Leser ein Wort auf einen Namen umgeschrieben hat, den das Modul nicht sieht, meldet die Regel des Befunds es nur, wo das Wort im Programm einen Namen eines Moduls meint: wo es kein `let`, kein Parameter und kein Muster bindet und keine solche Bindung meint ([[LET-08]]). Je Zeile steht ein Befund eines Codes.

```python
def defines(b, facts):
    """The binding is the name a module defines: a defop, a record, an enum, a case, an interface or a method."""
    head = text_of(facts.top[b.place[0]].items[0]) if len(b.place) == 1 and is_call(facts.top[b.place[0]]) else None
    return head in ('defrecord', 'defenum', 'definterface') or head == 'defop' and b.index is None


def meant_here(place, word, facts):
    """The word at this place means a name of a module: no binding of the let, of a parameter or of a pattern."""
    use = next((u for u in facts.uses if u.path == place), None)
    if use is not None:
        return use.binding is None or defines(use.binding, facts)
    return not any(b.name == word and b.place == place[:len(b.place)] and not defines(b, facts) for b in facts.bindings)


def forced_findings(facts, code, prefixed):
    """One finding of the code for each line where the reader wrote a word on a name the module does not see."""
    lines = sorted({node_at(facts, place).line for c, place, word, m in (facts.modules.forced if facts.modules else ())
                    if c == code and is_prefixed(word) == prefixed and meant_here(place, node_at(facts, place).text, facts)})
    return [Finding(code, line, 'ein Name, den das Modul so nicht sieht') for line in lines]
```

![[MOD-01]]

![[MOD-02]]

![[MOD-03]]

![[MOD-04]]

![[MOD-05]]

![[MOD-06]]

![[MOD-07]]

![[MOD-08]]

![[MOD-09]]

![[MOD-10]]

![[MOD-11]]

![[MOD-12]]

![[MOD-13]]

![[MOD-48]]

## Islands und Deklarationen

![[MOD-14]]

![[MOD-15]]

![[MOD-16]]

## Fälle und Namen von Typen

![[MOD-17]]

![[MOD-18]]

![[MOD-30]]

![[MOD-31]]

## Namen mit Vorsatz

![[MOD-19]]

![[MOD-20]]

![[MOD-21]]

![[MOD-22]]

![[MOD-23]]

![[MOD-24]]

## Ausdrücke anderer Module

![[MOD-25]]

## Namen für sich behalten

![[MOD-26]]

![[MOD-27]]

![[MOD-28]]

![[MOD-29]]

## Instanzen

![[MOD-49]]

![[MOD-50]]

## Was das Modell noch nicht enthält

> [!missing] library-modules
> Welche Module die Bibliothek hat, sagt NM. Ein `use`, das ein Modul nennt, das nicht im Programm steht, nennt eines der Bibliothek oder eines, das fehlt; im zweiten Fall wäre es `E-MODUL-01` ([[MOD-46]]). Bis NM die Module der Bibliothek nennt, hält das Modell dort an.
