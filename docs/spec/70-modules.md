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

Eingebaut heißen hier die Namen aus kern 1.3, die Fälle `Ok`, `Err`, `Some` und `None` (kern 2 Nr. 4) und die eingebauten Typen. Ein Modul des Projekts ist jedes Modul, das kein Modul der Bibliothek ist; welche Module die Bibliothek hat, sagt [[LIB-01]].

## Ein Programm aus mehreren Modulen

Ein Beispiel aus mehreren Modulen steht in einem Block: Eine Zeile `;; ---` trennt die Module, das erste ist das Wurzelmodul, und die Zeilen zählen durch den ganzen Block ([[ADR-0075]] Satz 1). Für Fuga ist die Zeile ein Kommentar. Einen solchen Block geben die Werkzeuge dem Leser als `Block`: `spec.py` jedes Beispiel und jedes Programm von `run`, der Treiber des Korpus jede Datei mit den Modulen, die sie erreicht. Jeden anderen Text liest der Leser als ein Modul. Ein Modul hinter der ersten Trennzeile eines Blocks, das kein `(module …)` hat, könnte kein `use` erreichen; ein solcher Block ist falsch geschrieben, und das Modell lehnt ihn ab.

Der Leser macht aus den Modulen eines Programms die Bäume eines Programms ([[10-reading]], `PROGRAMS`). Er nimmt das Wurzelmodul und jedes Modul, das `use` von dort erreicht ([[MOD-33]]), in der Folge des Blocks. Hat das Programm mehr als ein Modul, gibt er jedem Namen, den ein Modul definiert, seinen Namen im Programm: den Namen mit dem seines Moduls in geschweiften Klammern, `glow{fx}`, im Wurzelmodul `glow{0}`; ist der Name des Moduls keiner ([[MOD-36]]) oder schon vergeben ([[MOD-41]]), steht dort seine Nummer. So heißt er in jeder Fassung gleich, auch wenn Fassung B ein Modul mehr hat als Fassung A, und ein Swap findet, was denselben Namen hat ([[69-swap]]); hat nur eine der Fassungen eines Blocks mehrere Module, gilt es deshalb für alle (`Block.many`). Kein Wort eines Texts trägt eine geschweifte Klammer ([[READ-01]]), also trifft kein solcher Name einen geschriebenen. Den Namen einer Island lässt er, wie er ist; er ist im Programm eindeutig ([[MOD-15]]). Dann schreibt er in jedem Modul jedes Wort um, das einen solchen Namen meint, so wie das Modul ihn sieht: einen eigenen, einen, den `use` bringt, oder einen mit Vorsatz. Was nach den Regeln keinen Namen des Programms meint, bleibt, wie es ist. Ein Ausdruck auf oberster Ebene eines Moduls, das nicht das Wurzelmodul ist, kommt nicht ins Programm; [[MOD-25]] meldet ihn. Alle anderen Kapitel sehen danach ein Programm, wie es in einer Datei stünde, mit den Zeilen des Blocks.

Wo ein Wort ohne Vorsatz einen Namen meint, den das Modul nicht sieht, schreibt der Leser es trotzdem auf den Namen um, den es meinen könnte; ein Wort mit Vorsatz bleibt, wie es ist. Beide merkt er sich; der Befund steht dann bei der Regel, die ihn meldet ([[MOD-12]], [[MOD-13]], [[MOD-23]]), und was an diesem Wort hängt, bekommt keinen eigenen Befund („Was wegen der Ursache ohne Wert bleibt, steht in ihr und ist keine eigene Meldung.“, `ne-abschluss.md` 9 Punkt 2).

Welchen Namen ein Wort meint, hängt an seiner Stelle im Aufruf, und in einer Kette `|>` steht das erste Wort nicht dort: In `(|> p/hell (control))` nennt `p/hell` eine Deklaration, denn die Kette schreibt `(control p/hell)` aus ([[DEFOP-31]]). Was eine Kette ist, hängt wieder an den Namen, denn eine Bindung kann `|>` verdecken ([[LET-11]]). Deshalb liest der Leser ein Programm mit Ketten mehrmals: Er setzt an die Stelle jeder Kette, die er findet, ihren Aufruf und liest die Module neu, bis er keine mehr findet; in einer Deklaration, die eine Kette ausschreibt, sieht er die nächste erst dann.

Nicht umgeschrieben werden die Wörter, die keinen Namen eines Moduls nennen: das Feld eines Records oder eines Payloads, der Name einer Island, eines Ports, eines Controls und einer Deklaration, ein Ziel hinter `->` und alles in `module` und `use`. Ein Wort, das ein `let`, ein Parameter, ein Muster oder ein Eingang im Kopf einer Island bindet, schreibt der Leser im ganzen Modul gleich um; so bleibt die Bindung, was sie war ([[LET-08]], [[PORT-20]]). Danach nimmt er ihm die Klammern wieder (`own_names`), denn außerhalb seiner Form sieht es niemand, und die Stelle einer Zelle nennt ihren Namen ([[SWAP-08]]); ebenso jedem anderen kleingeschriebenen Wort, das keine Definition meint, wie einer Typvariable ([[TYPE-08]]) und dem Namen hinter `:step` ([[STEP-34]]). Ein Wort mit Vorsatz meint immer eine ([[MOD-21]]) und behält sie. Der Port zu einem Eingang heißt weiter, wie er geschrieben steht (`entry_of` in [[60-islands]]).

Ein Wort mit Vorsatz, das einen Namen meint, schreibt der Leser auf ihn um und merkt es ihm an (`Prefixed` in [[10-reading]]): `x/pi` wird zu einem `pi`, das kein `let`, kein Parameter und kein Muster verdeckt ([[MOD-21]]). Nennt der Vorsatz ein Modul der Bibliothek (`OfLibrary`), verdeckt es auch kein eigener `defop` und keine eigene Methode ([[DEFOP-08]]); ein eigener Record oder Fall, der wie einer der Bibliothek heißt, trägt im Programm ohnehin geschweifte Klammern ([[MOD-30]]). Welcher Vorsatz es war, sieht danach niemand mehr. Wo die Fassungen eines Swaps, zwei Startwerte ([[PREV-04]]) oder eine Kante von Hand ([[STATE-17]]) nach ihrem Text verglichen werden, sind `pi` und `x/pi` zwei Texte (`as_code`), denn dort kann `pi` etwas anderes meinen.

```python
SEPARATOR = ';; ---'


class Block(str):
    """A text the tools give as a block of modules (ADR-0075 sentence 1); in any other text a line ;; --- is a comment
    like every other (READ-02). many: does a version of the program have more than one module? Then the names of all of them
    carry their marks, and a swap from one to the other finds what has the same name."""

    def version(self, text):
        out = Block(text)
        out.many = SEPARATOR in map(str.strip, self.split('\n'))
        return out


@dataclass(eq=False)
class Module:
    name: object          # the name its (module …) gives it; None for a root module without one (MOD-32)
    forms: list           # its forms on the top level, as the reader gave them
    index: int            # its place in the block; 0 is the root module
    line: object          # the line ;; --- before it; None at the root module
    mark: str = '0'       # what stands in braces behind the names it defines: 0 for the root module, else its own name
    places: list = field(default_factory=list)     # the places of its forms in the program, (k,) each
    dropped: list = field(default_factory=list)    # its expressions on the top level, where it is not the root (MOD-25)
    nameless: list = field(default_factory=list)   # its defops whose name is no name (NAMELESS)


@dataclass
class Modules:
    block: list           # every module of the block, the root first
    program: list         # the root and every module use reaches from it (MOD-33)
    forced: list          # (code, place, word, module) where a word means a name the module does not see
    outside: list         # the modules whose sight is not known: a use names a module that is not in the program (MOD-52)
    many: bool            # do names carry the mark of their module?


class Program(tuple):
    """The trees of a program; modules says what the reader found about its modules."""
    modules = None


def is_form(tree, head):
    return is_call(tree) and tree.items[0].text == head


def pieces(text, trees):
    """The modules of a block (ADR-0075 sentence 1): a line ;; --- divides them, the first is the root."""
    cuts = [n for n, line in enumerate(text.split('\n'), 1) if line.strip() == SEPARATOR] if isinstance(text, Block) else []
    out = [Module(None, [], k, n) for k, n in enumerate([None] + cuts)]
    for tree in trees:
        out[sum(c < tree.line for c in cuts)].forms.append(tree)
    for m in out:
        form = head_of(m)
        m.name = text_of(form.items[1]) if form is not None and len(form.items) > 1 else None
        if m.index and form is None:
            raise ValueError(f'das {m.index + 1}. Modul des Blocks hat kein (module …), und kein use kann es erreichen')
        if m.index:                                      # without a point, which begins a field; its number, where the name is none (MOD-36) or taken (MOD-41)
            named = len(form.items) > 1 and module_path(form.items[1]) and m.name not in [u.name for u in out[:m.index]]
            m.mark = m.name.replace('.', ';') if named else str(m.index)
    return out


def head_of(module):
    """Its first (module …): it alone gives the module its name and its :private (MOD-35)."""
    return next((t for t in module.forms if is_form(t, 'module')), None)


def named(use):
    """The modules a use names, or the name a (module …) gives: what stands before its first keyword."""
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
    """(name, kind, owner) for each name a module defines or declares on the top level: the kinds defop, type, case,
    interface, method, island and declaration, which the Output of a Venue counts as; a case and a method name their
    enum or interface as owner (MOD-01, MOD-14)."""
    out = []
    for t in module.forms:
        head = t.items[0].text if is_call(t) else None
        if head not in CARRIED or len(t.items) < 2 or not is_name(t.items[1]) or t in module.nameless:
            continue
        name = t.items[1].text                            # also where the definition is not written as it must be (FIND-11)
        out.append((name, CARRIED[head], None))
        if head == 'defenum' and enum_parts(t) is not None:
            out += [(c.text, 'case', name) for c, payload in enum_parts(t)[1]]
        elif head == 'definterface' and interface_parts(t) is not None:
            out += [(m.items[0].text, 'method', name) for m, params, result in interface_parts(t)[2]]
    outputs = {target for target, sink in island_heads(module.forms).sinks.items() if sink.node is not None}
    return out + [(n, 'declaration', None) for n in declared_names(module.forms) | outputs]


UNIQUE = ('island', 'declaration')     # the kinds whose names are unique in the program and stay as they are (MOD-15)


CARRIED = {'defop': 'defop', 'defisland': 'island', 'defrecord': 'type', 'defenum': 'type', 'definterface': 'interface'}


def private(module):
    """The names (module m :private [a …]) names (MOD-26)."""
    form = head_of(module)
    pairs = options_of(form, 2) if form is not None else None
    return {text_of(n) for k, v in pairs or () if k == ':private' and isinstance(v, Seq) for n in v.items}


def public(module, unique=False):
    """name -> kind for what other modules can see of a module: not what :private names, and not a case or a method
    whose enum or interface it names (MOD-26, MOD-28, MOD-29). Its islands and declarations, where unique, else its
    definitions: one of each may have the same name (MOD-15)."""
    hidden = private(module)
    return {n: kind for n, kind, owner in carried(module) if (kind in UNIQUE) == unique and n not in hidden and owner not in hidden}


def in_program(module, name, kind, many):
    """The name of a definition in a program of more than one module: with the mark of its module in braces, as
    well as a type, a case or an interface that has the name of one of the library or of a function, which it hides
    (MOD-30), or of one of the language, from which the checker tells it by the mark (MOD-31). An island and a
    declaration keep their names (MOD-15), and so does what has the name of a core form (LET-10). Beside a type with a
    small letter (REC-13) the mark tells it from a type variable of its name (own_names)."""
    hides = kind in ('type', 'case', 'interface') and (name in LIBRARY_NAMES or given(name) and not name[:1].isupper())
    lower = kind == 'type' and small(name)
    return name if kind in UNIQUE or name in CORE_FORMS or not (many or hides or lower) else f'{name}{{{module.mark}}}'


@dataclass
class Sight:
    """What one module sees: its own names and those use brings, each with its name in the program."""
    own: dict             # name -> name in the program
    brought: dict         # name -> [name in the program, …], one for each module whose use brings it without a prefix
    prefixed: dict        # x -> module, for each (use m :as x); None where m is not in the program
    unique: set           # the islands and declarations it sees (MOD-14)
    outside: bool = False     # a use names a module that is not in the program nor in the library (MOD-52)
    library: dict = field(default_factory=dict)    # x -> m, for each (use m :as x) where m is a module of the library (chapter 73)
    chosen: dict = field(default_factory=dict)     # x -> the names behind :only, for each (use m :only [a …] :as x) (MOD-53)


def sight(m, program, many, block):
    """What this module sees. Where the program does not reach it, it may use a module of the block that is not in the
    program either; what that brings means a name of the program that nothing there defines."""
    taken = [(d.items[1].text, CARRIED[d.items[0].text], None) for d in definitions(m.forms, *CARRIED)
             if len(d.path) > 1 and d not in m.nameless]
    own = carried(m)
    s = Sight(dict(sorted((n, in_program(m, n, kind, many)) for n, kind, owner in taken + own if kind not in UNIQUE)), {}, {},      # the mark that one definition of a name gives it stays (MOD-30)
              {n for n, kind, owner in own if kind in UNIQUE})
    for use in uses_of(m):
        pairs = dict(options_of(use, 1 + len(named(use))) or ())
        only = pairs.get(':only')
        if only is not None and ':as' in pairs:
            s.chosen[text_of(pairs[':as'])] = {text_of(x) for x in getattr(only, 'items', ())}
        for name in named(use):
            found = [u for u in block if u.name == name]
            s.outside = s.outside or not found and name not in LIBRARY_MODULES
            if ':as' in pairs:
                if not found and name in LIBRARY_MODULES:
                    s.library[text_of(pairs[':as'])] = name
                else:
                    s.prefixed[text_of(pairs[':as'])] = next((u for u in found if u in program), None)
                continue
            names = None if only is None else {text_of(x) for x in getattr(only, 'items', ())}
            for u in found:
                s.unique.update(n for n in public(u, True) if names is None or n in names)
                for n, kind in public(u).items():
                    if (names is None or n in names) and n not in s.own and in_program(u, n, kind, many) not in s.brought.get(n, []):
                        s.brought.setdefault(n, []).append(in_program(u, n, kind, many))
    return s


LIBRARY_MODULES = {}      # name of a module of the library -> the names it holds, as far as the model knows them (chapter 73)
IN_NO_MODULE = []         # the built-in names, which lie in no module of the library (chapter 73)
LIBRARY = 'library'       # the code of a word whose module of the library may hold its name: only the library knows (chapter 73)


def library_word(name, module, word):
    """A name with the prefix of a module of the library (MOD-21): the name, where that module holds it; E-NAME-07
    where another module holds it or it lies in none (MOD-23); else only the library knows."""
    if name in LIBRARY_MODULES[module]:
        return name, None
    if name in IN_NO_MODULE or any(name in names for names in LIBRARY_MODULES.values()):
        return word, 'E-NAME-07'
    return word, LIBRARY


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
        if name not in s.chosen.get(alias, {name}):       # :only leaves it out (MOD-53)
            return word, None if s.outside else 'E-NAME-07'
        if alias in s.library:
            return library_word(name, s.library[alias], word)
        u = s.prefixed.get(alias)
        if alias in s.prefixed and u is None:
            return word, None                             # a module neither in the program nor in the library: MOD-46 reports the use
        if u is not None and name in public(u):
            return in_program(u, name, public(u)[name], many), None
        if u is not None and name in public(u, True):
            return in_program(u, name, 'defop', True), None        # an island or a declaration, which no value is, also not a local name
        return word, None if s.outside else 'E-NAME-07'
    if word in s.brought:
        return s.brought[word][0], 'E-NAME-06' if len(s.brought[word]) > 1 else None
    if given(word):
        return word, None
    new = elsewhere(word, [u for u in program if u is not m], many, s.unique)
    return (word, None) if new is None else (new, None if s.outside else 'E-NAME-07')


def elsewhere(name, modules, many, seen):
    """The name in the program of the first of these modules that carries the name, but not of an island or a
    declaration among seen; None where none does."""
    found = (in_program(u, n, kind, many) for u in modules for n, kind, owner in carried(u) if n == name)
    return next((n for n in found if n not in seen), None)


def no_calls(node, taken=()):
    """The places under a form, counted from the form, of what stands in brackets there and is no call, whatever its first
    word is: a branch, a field, a case, a payload, an entry. A method is none either; its name is a definition the module sees."""
    if not is_call(node) or node.items[0].text in taken:
        return set()
    head, items = node.items[0].text, node.items
    if head in ('match', 'xfade'):
        return {(i,) for i in range(2, len(items)) if head == 'match' or not is_keyword(items[i - 1])}
    if head == 'defrecord' and record_parts(node) or head == 'defenum' and enum_parts(node):
        return {p for i, c in enumerate(items) for p in [(i,), *((i, j) for j in range(len(getattr(c, 'items', ()))))]}
    return {(i, j) for i, j, e in island_entries(node)} if head == 'defisland' or is_declaration(node) else set()


def in_patterns(node):
    """The same for each part of the pattern that begins a branch."""
    branches = no_calls(node) if is_form(node, 'match') or is_form(node, 'xfade') else ()
    return {(i, 0, *p) for i, in branches if getattr(node.items[i], 'items', ()) for p in places_under(node.items[i].items[0])}


def places_under(node):
    """The place of a node, counted from it, and of everything in it."""
    return [(), *((k, *p) for k, item in enumerate(getattr(node, 'items', ())) for p in places_under(item))]


NO_CALLS.extend([no_calls, in_patterns])


def kept(node, taken):
    """The places under a form, counted from the form, where a word names no definition of a module: the field of a
    record or of a payload, the name of an island, of its outputs and of what stands after :from and :to, what a form
    reads, a port, a target, and the word that begins a line of a states. An input binds its name for the body (PORT-20)
    and is written like every name that is bound."""
    if not is_call(node) or node.items[0].text in taken:
        return set()
    head, items = node.items[0].text, node.items
    if head == 'defrecord':
        return {(i, 0) for i, f in enumerate(items) if is_call(f)}
    if head == 'defenum':
        return {(i, j, 0) for i, c in enumerate(items) if is_call(c) for j, p in enumerate(c.items) if payload_part(p) is not p}
    if head == 'defisland':
        return {(1,)} | {(i, j, 0) for i, j, e in island_entries(node) if text_of(node.items[i - 1]) == ':out'} | named_after(node, ':from', ':to')
    if head == 'states':                                 # to and back-to begin a line of a group (94-states)
        return {(i, j, 0) for i, g in enumerate(items) if i > 1 and isinstance(g, Seq) and not is_keyword(items[i - 1])
                for j, line in enumerate(g.items) if is_form(line, 'to') or is_form(line, 'back-to')}
    return unique_refs(node, taken) | targets(node) | ({(2,)} if head == 'port' else set())


OWN_WORDS = {}            # head of a declaration -> function(tree): the places in it of words of its own, and of those that name an island or a declaration (99-cues)


def names_itself(tree):
    """The places on the top level where a declaration names itself, its entries, and a Venue or a Timeline what stands in
    it; the words there, such as Output and Key, are its own, whatever the module calls so."""
    if not is_declaration(tree):
        return set()
    parts = [(i, x) for i, x in enumerate(tree.items) if tree.items[0].text in ('Venue', 'Timeline') and is_declaration(x)]
    own, named = OWN_WORDS.get(tree.items[0].text, lambda tree: (set(), set()))(tree)
    return {(1,)} | {(i, j, 0) for i, j, e in island_entries(tree)} | {(i, k) for i, x in parts for k in (0, 1)} \
        | {(i, k, 0) for i, x in parts for k, y in enumerate(x.items) if is_declaration(y)} | own | named


def island_entries(node):
    """(i, j, entry) for each entry (name Typ :from i …) in a vector of the head of an island or of a device; the bounds of
    a Control and the body of an island are expressions."""
    return [(i, j, e) for i, v in enumerate(node.items) if isinstance(v, Seq) and v.open == '[' and text_of(node.items[i - 1]) in (':in', ':out')
            for j, e in enumerate(v.items) if isinstance(e, Seq) and e.items]


def named_after(node, *words):
    """The places after one of these keywords in the entries of the head of an island, counted from the form."""
    return {(i, j, k + 1) for i, j, e in island_entries(node) for k, (x, y) in enumerate(zip(e.items, e.items[1:]))
            if text_of(x) in words}


ASKS = ('port', 'control', 'stored', 'fired?', 'Save', 'output', 'ok?', 'ready?', 'age', 'position', 'texture', 'audio', 'file', 'ended?', 'duration',
        'track', 'playhead', 'passed?', 'Clip')     # whose first word names an island or a declaration
ASKS_BEHIND = {'layout': ':font', 'text': ':font'}      # a form -> the keyword behind which it names a declaration


def unique_refs(node, taken=()):
    """The places under a form, counted from the form, where a word names an island or a declaration and nothing else:
    what one of ASKS reads, saves or gives out to, also as (port show c) and with the prefix of a module of the library,
    what stands behind the keyword of one of ASKS_BEHIND, and after :from and :to in the head of an island (MOD-14, MOD-21).
    taken: the names of definitions the module sees; one of them is no form (DEFOP-08)."""
    head = node.items[0].text.rpartition('/')[2] if is_call(node) and node.items[0].text not in taken else None
    if head in ASKS_BEHIND:
        return {(i + 1,) for i, (x, y) in enumerate(zip(node.items, node.items[1:])) if text_of(x) == ASKS_BEHIND[head] and is_name(y)}
    if head == 'Clip' and (len(node.items) < 3 or is_call(node.items[1])):      # a type, or a Clip whose source is a fn (chapter 95)
        return set()
    if head in ASKS:
        return {(2,) if is_form(node, 'port') and [text_of(x) for x in node.items[1:2]] == ['show'] else (1,)}
    if is_call(node) and node.items[0].text in OWN_WORDS:
        return OWN_WORDS[node.items[0].text](node)[1]
    return named_after(node, ':from', ':to') if is_form(node, 'defisland') else set()


def targets(node):
    """The places of the targets of a send, counted from the form: an island, a declaration or an output (PORT-13)."""
    return {(i + 1,) for i, x in enumerate(node.items[:-1]) if text_of(x) == '->'} if is_form(node, 'send') or is_form(node, 'emit') else set()


def hiding(node, i, taken):
    """taken and what hides a form of its name in part i of this node: the names that a let, a fn or a defop binds in its
    vector (LET-08), and a pattern for its branch."""
    head, vector = node.items[0].text if is_call(node) else None, ()
    if head in ('let', 'fn', 'defop'):
        vector = next((x.items for x in node.items if isinstance(x, Seq) and x.open == '['), ())[::2 if head == 'let' else 1]
    elif head in ('match', 'xfade') and (i,) in no_calls(node, taken) and isinstance(node.items[i], Seq):
        vector = [n for pattern in node.items[i].items[:1] for n in atoms(pattern)]
    return taken | {text_of(x.items[0] if is_call(x) else x) for x in vector}


def renamed(node, place, rename, keep, taken, skip=frozenset(), refs=frozenset(), plain=frozenset()):
    """The node with each word as rename gives it, but not at the places skip names, counted from the node; a word
    at a place refs names, and a target, as keep gives it. plain: the places of no calls (no_calls)."""
    if () in skip:
        return keep(node, place) if () in refs and isinstance(node, Atom) else node
    if isinstance(node, Atom):
        return rename(node, place)
    if () not in plain and (is_form(node, 'module') or is_form(node, 'use') or is_form(node, 'Moved')):    # a Stelle names what it names as that is written (SWAP-39)
        return node
    hidden = taken | {text_of(node.items[0])} if () in plain and node.items else taken       # the name of a field is no form
    own = kept(node, hidden)
    skip, refs, goals = set(skip) | own, set(refs) | unique_refs(node, hidden), own & targets(node)
    plain = plain | no_calls(node, hidden)
    counts = is_form(node, 'count') and 'count' not in hidden        # maybe the pictures of a folder (FILE-30)

    def read(i, item):
        here = place + (i,)
        if (i,) in goals and isinstance(item, Atom):
            return keep(item, here, True)
        if counts and i == 1 and isinstance(item, Atom) and (folder := keep(item, here, sure=False)) is not item:
            return folder
        return renamed(item, here, rename, keep, hiding(node, i, taken), *({p[1:] for p in places if p[:1] == (i,)} for places in (skip, refs, plain)))
    return Seq(node.open, tuple(read(i, item) for i, item in enumerate(node.items)), node.line)


def from_show(node):
    """The places of the inputs of an island that read from show, counted from the form: such an input has the name of
    the Control it reads."""
    sources = named_after(node, ':from') if is_form(node, 'defisland') else ()
    return {(i, j, 0) for i, j, k in sources if text_of(node.items[i].items[j].items[k]) == 'show'}


def unique_words(node, place, taken, refs=frozenset(), own=frozenset()):
    """(place, word) for each name of an island or a declaration that a form reads, saves or gives something to (MOD-13,
    MOD-14), a lamp as the name of its device; not where a send names an output of its own island, own (PORT-36)."""
    if isinstance(node, Atom):
        return [(place, node.text.partition('.')[0])] if () in refs else []
    own = {text_of(e.items[0]) for i, j, e in island_entries(node)} if is_form(node, 'defisland') else own
    refs = refs | unique_refs(node, taken) | from_show(node) | {p for p in targets(node) if text_of(node.items[p[0]]) not in own}
    return [w for i, item in enumerate(node.items) for w in unique_words(item, place + (i,), hiding(node, i, taken), {p[1:] for p in refs if p[:1] == (i,)}, own)]


def definition(tree, trees, brought=()):
    """module, use, a definition or a declaration: what may stand on the top level of a module that is not the root."""
    return is_definition(tree, trees, brought) or is_declaration(tree)


def in_names(s, m, program, forced, many):
    """rename and keep for the words of a module with this sight: they write a word on the name in the program it means
    and put into forced, as Modules has it, where it means a name the module does not see; and the names of definitions
    it sees."""
    def rename(atom, place):
        first, dot, rest = atom.text.partition('.')
        if not is_name(Atom(first, atom.line)):
            return atom
        new, code = meaning(first, s, m, program, many)
        if code is not None:
            forced.append((code, place, first, m))
        if code is not None or new == first or not is_prefixed(first):
            return Atom(new + dot + rest, atom.line)
        return (OfLibrary if first.partition('/')[0] in s.library else Prefixed)(new + dot + rest, atom.line)

    def keep(atom, place, target=False, sure=True):
        """An island or a declaration with a prefix: that of the module :as names (MOD-21), if :only does not leave it
        out (MOD-53); where it has none of the name, but a definition, it is no island and no declaration, else, and at
        a target, MOD-23 reports it. Not sure: any other word may stand there, and rename says what it is; a source of
        the name without a prefix comes before a definition (ADR-0133)."""
        if not sure and atom.text in s.unique and any(atom.text in island_heads(u.forms).devices for u in program):
            return Atom(atom.text, atom.line)
        alias, _, name = atom.text.partition('/')
        name, dot, entry = name.partition('.')
        u = s.prefixed.get(alias) if name in s.chosen.get(alias, {name}) else None
        if not is_prefixed(atom.text) or s.outside or not target and u is not None and name in public(u) and name not in public(u, True):
            return atom
        if u is not None and name in public(u, True):
            return Atom(name + dot + entry, atom.line)
        if sure:
            forced.append(('E-NAME-07', place, atom.text, m))
        return atom
    prefixed = {f'{x}/{n}' for x, u in s.prefixed.items() if u is not None for n in public(u)}
    return rename, keep, {*s.own, *s.brought, *prefixed}


NAMELESS = []             # functions(defop, owned) -> True for a defop whose name is no name, so that no rule of this chapter holds for it (84-own-signs); owned(word) says whether a word for a type means a record or an enum of the program


def modules_read(text, trees):
    """The trees of the program a text writes, with the calls in the place of the chains of |>: what a word names hangs on
    its place in its call (DEFOP-31), and what is a chain hangs on the names; so chains are looked for until there is none."""
    while '|>' in text and (chains := chains_in(in_one(text, trees, True))):
        trees = tuple(placed(without_chains(tree, tree.path, chains), tree.path) for tree in trees)
    return own_names(in_one(text, trees))


def chains_in(program):
    """The places, as the text has them, of the chains of |> in a program of all trees of its modules."""
    at = {place: tree.path for m in program.modules.program for place, tree in zip(m.places, m.forms)}
    return {at[node.path[:1]] + node.path[1:] for node, whole in scanned(program).notes.get('chains', [])}


def without_chains(node, path, chains):
    """The tree as the module writes it, with its call in the place of each chain at one of these places."""
    if isinstance(node, Atom):
        return node
    node = Seq(node.open, tuple(without_chains(item, path + (i,), chains) for i, item in enumerate(node.items)), node.line)
    return piped(node, lambda e: e.items[0].text == 'for-each') if path in chains else node


def in_one(text, trees, every=False):
    """The root module and what use reaches from it as the trees of one program, with the names of the program; and what
    the reader found about the modules. every: also the expressions that do not belong to it (MOD-25)."""
    block = pieces(text, trees)
    program = reached(block)
    many, flat, forced, outside = len(program) > 1 or getattr(text, 'many', False), [], [], []
    unique = {n: u for u in program for n, kind, owner in carried(u) if kind in UNIQUE}
    for m in program:
        def owned(word, m=m):
            types = {in_program(u, n, kind, many) for u in program for n, kind, owner in carried(u) if kind == 'type'}
            return meaning(word, sight(m, program, many, block), m, program, many)[0] in types
        m.nameless = [d for d in definitions(m.forms, 'defop') if any(nameless(d, owned) for nameless in NAMELESS)]
    for m in program:
        s = sight(m, program, many, block)
        if s.outside:
            outside.append(m)
        for tree in m.forms:
            if m.index and not every and not definition(tree, m.forms, s.brought):
                m.dropped.append(tree)
                continue
            k = len(flat)
            m.places.append((k,))
            names = in_names(s, m, program, forced, many)
            flat.append(placed(renamed(tree, (k,), *names, names_itself(tree)), (k,)))       # the name of a declaration stays (MOD-15)
            binds = {(k, i, j, 0) for i, j, e in island_entries(tree)} if is_form(tree, 'defisland') else ()
            forced[:] = [f for f in forced if f[1] not in binds]             # an input binds its name, whatever a module calls so (PORT-20)
            forced += [('E-NAME-07', place, w, m) for place, w in unique_words(tree, (k,), names[2])
                       if w in unique and w not in s.unique and not s.outside]
    out = Program(flat)
    out.modules = Modules(block, program, forced, outside, many)
    return out


def signature_types(tree):
    """The places of a type in the signature of a defop, or of a definterface with its methods, where a name with a small letter
    is a type variable (TYPE-08)."""
    if is_form(tree, 'defop') and defop_parts(tree) is not None:
        name, params, result, body = defop_parts(tree)
        return [p.items[1] for p in params if not is_keyword(p)] + [result] + [var for iface, var in where_parts(option_value(tree, ':where')) or ()]
    if is_form(tree, 'definterface') and interface_parts(tree) is not None:
        return [tree.items[2]] + [typ for m, params, result in interface_parts(tree)[2] for typ in [*(p.items[1] for p in params), result]]
    return []


def own_names(program):
    """The program with every word that means no definition as it is written: a name that a form binds, which nothing outside
    the form sees, a type variable (TYPE-08), the name behind :step; a word with a prefix means one (MOD-21). So it stays the
    same word where a definition of that name comes to the module, and a swap finds what has the same name (SWAP-08, STEP-34)."""
    typed = {in_program(u, n, kind, program.modules.many) for u in program.modules.program for n, kind, owner in carried(u) if kind in ('type', 'case', 'interface')}
    if not program.modules.many and not any(map(small, typed)):
        return program
    facts = scanned(program)
    inner = [b for b in facts.bindings if b.at is not None]
    local = {b.at for b in inner} | {u.path for u in facts.uses if any(u.binding is b for b in inner)}
    means = {u.path for u in facts.uses} - local
    means |= {d.path + (1,) for d in definitions(program, *CARRIED)}
    means |= {(k, i, 0) for k, tree in enumerate(program) if is_form(tree, 'definterface') or is_form(tree, 'instance')
              for i, part in enumerate(tree.items) if is_call(part)}      # each method, but not the type parameter
    variables = {n.path for tree in program for typ in signature_types(tree) for n in lower_names(typ)}

    def over(node):
        if isinstance(node, Atom):
            meant = isinstance(node, Prefixed) or node.path in means or node.text in typed and node.path not in variables
            plain = node.path in local or small(node.text) and not meant
            return replace(node, text=written_name(node.text)) if plain else node
        return Seq(node.open, tuple(map(over, node.items)), node.line, node.path)
    out = Program(map(over, program))
    out.modules = program.modules
    return out


def modules_anew(trees, out, now):
    """What the reader found about the modules holds for the program written anew; a word stands at its new place."""
    out.modules = replace(trees.modules, forced=[(code, now[place], word, m) for code, place, word, m in trees.modules.forced])


PROGRAMS.insert(0, modules_read)      # first: what else the reader does, it does to one program (10-reading)
ANEW.append(modules_anew)




def read_beside(modules, tree, place, named):
    """A tree that stands beside the program, as the module reads it in whose text its line lies, and what is forced; a
    name that this module does not see, as the module reads it in whose text the line named lies (ADR-0186)."""
    def read_in(line):
        m, forced = modules.block[sum(m.line < line for m in modules.block[1:])], []
        s = sight(m, modules.program, modules.many, modules.block)
        return renamed(tree, place, *in_names(s, m, modules.program, forced, modules.many)), forced

    def unseen(forced):
        return {p for code, p, *_ in forced if code == 'E-NAME-07'}
    (read, forced), (other, theirs) = read_in(tree.line), read_in(named)
    helped = unseen(forced) - unseen(theirs)

    def both(ours, their, here):
        if here in helped:
            return their
        if isinstance(ours, Atom):
            return ours
        return replace(ours, items=tuple(both(a, b, here + (i,)) for i, (a, b) in enumerate(zip(ours.items, their.items))))
    return both(read, other, place), [f for f in forced if f[1] not in helped] + [f for f in theirs if f[1] in helped]
```

Danach schreibt er die Umschreibungen aus, `(prev x start :reset c)` und `hold-when` ([[40-state]]), in einer Zeile des Drehbuchs auch die Pipe `|>` ([[DEFOP-31]]): Erst jetzt steht fest, welchen Namen ein Modul meint, und ob eine Bindung das Wort `hold-when` oder `|>` verdeckt. Was der Leser zu einem Wort notiert hat, bleibt bei seinem Knoten.

```python
def written_out(text, trees):
    """The program with the tree in the place of each rewriting of REWRITES and, beside it, of each chain of |> (10-reading
    writes it anew)."""
    if not any(word in text for word in ('|>', ':reset', 'hold-when', 'try')):
        return trees
    facts = scanned(trees)
    chains = {node.path: whole for node, whole in facts.notes.get('chains', [])}

    def over(node, around):
        if not isinstance(node, Seq):
            return node
        node = chains.get(node.path, node)
        head = built_in(node, facts)
        holds = head in ('hold-when', 'try')
        whole = Seq(node.open, tuple(over(item, around + 'v' * holds) for item in node.items), node.line, node.path)
        return head in REWRITES and REWRITES[head](whole, around) or whole
    return written_anew(trees, [over(tree, 'v') for tree in trees])


PROGRAMS.append(written_out)
```

Hinter `count` kann ein Wort mit Vorsatz einen Ordner aus Bildern nennen ([[FILE-30]]). Nennt es keinen, meint es, was es an jeder anderen Stelle meint, und kein Befund kommt dazu: Das Modul `core` hat `sin` und `pi` ([[MOD-21]]), und `pi` ist keine Sammlung.

```fuga finding=E-TYP-07@2
(use core :as x)
(count x/sin)
```

```fuga finding=E-TYP-07@2
(use core :as x)
(count x/pi)
```

Das gilt auch, wenn das Programm einen Ordner `pi` hat; ihn meint `pi` ohne Vorsatz:

```fuga finding=E-TYP-07@3
(use core :as x)
(Images pi :folder "a/" :watch true)
(count x/pi)
```

```fuga clean value=0
(use core :as x)
(Images pi :folder "a/" :watch true)
(count pi)
```

```fuga finding=E-TYP-07@3
(use core :as x)
(Images sin :folder "a/" :watch true)
(count x/sin)
```

Lässt `:only` ihn aus, sieht das Modul ihn nicht ([[MOD-53]]), und ein Ordner oder ein Control dieses Namens ändert daran nichts:

```fuga finding=E-NAME-07@3 open=library
(use core :as x :only [sin])
(Images pi :folder "a/" :watch true)
(count x/pi)
```

```fuga finding=E-NAME-07@3 open=library
(use core :as x :only [sin])
(Control pi :default 0.5)
(count x/pi)
```

Hat ein Modul des Projekts den Namen nicht, meldet ihn die Regel für jedes Wort ([[MOD-23]]):

```fuga finding=E-NAME-07@3 open=library
(module haupt)
(use fx :as f)
(count f/nichts)
;; ---
(module fx)
(defop glow [(x Float)] -> Float (* x 0.5))
```

Hat der Text keine Trennzeile, ist er ein Modul, und der Leser gibt seine Bäume, wie sie sind. Ebenso, wenn der Text kein Block ist: Dann ist `;; ---` ein Kommentar wie jeder andere ([[READ-02]]):

```pycon
>>> [text_of(t) for t in read('(module haupt)\n(defop f [] -> Int 1)\n(f)')]
['(module haupt)', '(defop f [] -> Int 1)', '(f)']
>>> [text_of(t) for t in read('(defop f [] -> Int 1)\n;; ---\n(f)')]
['(defop f [] -> Int 1)', '(f)']
>>> [m.name for m in read('(module haupt)\n(f)').modules.program], read('1').modules.program[0].name is None
(['haupt'], True)
```

Mit zwei Modulen tragen die Namen den ihres Moduls; der Name im Wurzelmodul meint den aus `fx`, den `use` bringt:

```pycon
>>> [text_of(t) for t in read(Block('(use fx)\n(glow 1.0)\n;; ---\n(module fx)\n(defop glow [(x Float)] -> Float x)'))]
['(use fx)', '(glow{fx} 1.0)', '(module fx)', '(defop glow{fx} [(x Float)] -> Float x)']
```

Ein Feld, ein Port, eine Island und ein Ziel behalten ihr Wort, auch wo ein Modul einen gleichnamigen `defop` hat; der Record, das Enum und sein Fall tragen den Namen ihres Moduls, hier die 0 des Wurzelmoduls:

```pycon
>>> text = ('(use a)\n(defrecord P (x Float))\n(defisland x :tick 60 :out [(x Int :init 0)] (send 1 -> x))\n'
...         '(defenum E (C (x Float)))\n(+ (port x x) (x))\n;; ---\n(module a)\n(defop x [] -> Int 2)')
>>> [text_of(t) for t in read(Block(text))][1:5]
['(defrecord P{0} (x Float))', '(defisland x :tick 60 :out [(x Int :init 0)] (send 1 -> x))', '(defenum E{0} (C{0} (x Float)))', '(+ (port x x) (x{a}))']
```

Auch ein Vorsatz an einem solchen Wort bleibt stehen; aus `b/x` wird dort nicht der `defop` aus `a`:

```pycon
>>> text = ('(use a :as b)\n(defrecord P (b/x Float))\n(defenum E (C (b/x Float)))\n(defisland i :tick 60 :out [(b/x Int :init 0)] (send 1 -> b/x))\n'
...         '(port i b/x)\n;; ---\n(module a)\n(defop x [] -> Int 2)')
>>> [text_of(t) for t in read(Block(text))][1:5]
['(defrecord P{0} (b/x Float))', '(defenum E{0} (C{0} (b/x Float)))', '(defisland i :tick 60 :out [(b/x Int :init 0)] (send 1 -> b/x))', '(port i b/x)']
```

Ein Modul hinter der ersten Trennzeile ohne `(module …)` kann kein `use` erreichen:

```pycon
>>> read(Block('(use fx)\n;; ---\n(defop f [] -> Int 1)'))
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
        apart(node, (), scope, owner, facts)             # like a hole (FIND-12)


SCANNERS['use'] = scan_module


def module_of(tree, facts):
    """The module in which a form of the program stands."""
    return next(m for m in facts.modules.program if tree.path[:1] in m.places)


def own_words(m, form):
    """What may stand after :private: a name the module defines or declares and that is no case (MOD-27)."""
    return {n for n, kind, owner in carried(m) if kind != 'case'}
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

![[MOD-53]]

![[NR-59]]

![[MOD-46]]

![[MOD-52]]

## Welche Namen ein Modul sieht

Ein Wort, zu dem der Leser sich gemerkt hat, dass das Modul seinen Namen nicht sieht, meldet die Regel des Befunds nur, wo das Wort im Programm einen Namen eines Moduls meint: wo es kein `let`, kein Parameter, kein Muster und kein Eingang einer Island bindet und keine solche Bindung meint ([[LET-08]], [[PORT-20]]). Er steht an jeder solchen Stelle ([[FIND-05]]).

```python
def defines(b, facts):
    """The binding is the name a module defines: a defop, a record, an enum, a case, an interface or a method."""
    head = text_of(facts.top[b.place[0]].items[0]) if len(b.place) == 1 else None
    return head in ('defrecord', 'defenum', 'definterface') or head == 'defop' and b.index is None


def meant_here(place, word, facts):
    """The word at this place means a name of a module: it names an island or a declaration, or it neither means nor is a name
    that something binds there; a type and a case never do, whatever has their name (PORT-20)."""
    if names_unique(place, facts):
        return True
    use = next((u for u in facts.uses if u.path == place), None)
    if use is not None:
        return use.binding is None or defines(use.binding, facts)
    if small(word) and not is_prefixed(word):
        return False                                      # a type variable (TYPE-08) or the name of a method in an instance
    return not any(b.at is not None and lies_in(place, b.at) for b in facts.bindings)


def names_unique(place, facts):
    """Does the word at this place name an island or a declaration, also a folder of pictures after count (FILE-30)? Under
    a head that something binds there it does not (LET-08), nor in brackets that are no call (no_calls)."""
    if any(n.path + (1,) == place for n in facts.notes.get('file-reads', [])):
        return True
    above = [(node_at(facts, place[:-d]), place[-d:]) for d in (1, 2, 3, 4) if len(place) > d]
    bound = {u.path[:-1] for u in facts.uses if u.binding is not None and u.path[-1:] == (0,)}
    no_call = lambda path: any(path[-d:] in no_calls(node_at(facts, path[:-d])) for d in (1, 2) if len(path) > d and path[:-d] not in bound)
    return any(p in unique_refs(node) | from_show(node) | targets(node) for node, p in above if node.path not in bound and not no_call(node.path))


def looked_at(place, facts):
    """Does the checker look at the name at this place? The head of a form it does not know it does see (FIND-02)."""
    form = node_at(facts, place[:-1]) if len(place) > 1 else None
    return not unchecked(form if place[-1] == 0 and is_call(form) else node_at(facts, place), facts, False)


def unseen(facts):
    """The words with a prefix that mean nothing the program names, as the reader left them: a use is like a hole (FIND-12),
    also where only the library knows the name; the reader stops there. And the places of a name that two modules bring (MOD-12)."""
    return [place if code == 'E-NAME-06' else word for code, place, word, m in (facts.modules.forced if facts.modules else ())
            if code == 'E-NAME-06' or is_prefixed(word)]


LIKE_HOLES.append(unseen)


def forced_findings(facts, code, prefixed):
    """A finding of the code at each place where the reader wrote a word on a name the module does not see (FIND-05)."""
    places = sorted({place for c, place, word, m in (facts.modules.forced if facts.modules else ())
                     if c == code and is_prefixed(word) == prefixed and looked_at(place, facts)
                     and meant_here(place, node_at(facts, place).text, facts)})
    return [Finding(code, node_at(facts, place).line, 'ein Name, den das Modul so nicht sieht') for place in places]


def brought_by_one(facts):
    """Where two modules bring a module one name (MOD-12), for each of them the words there as if it alone brought the name."""
    said, ms = [(place, word, m) for code, place, word, m in (facts.modules.forced if facts.modules else ())
                if code == 'E-NAME-06' and meant_here(place, node_at(facts, place).text, facts)], facts.modules
    for word, m in dict.fromkeys((word, m.index) for place, word, m in said):
        first, *others = sight(ms.block[m], ms.program, ms.many, ms.block).brought[word]
        for new in others:
            yield {place: replace(node_at(facts, place), text=new + node_at(facts, place).text.removeprefix(first)) for place, w, x in said if (w, x.index) == (word, m)}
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

![[MOD-54]]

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
