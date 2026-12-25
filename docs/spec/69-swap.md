---
type: chapter
title: "Der Swap"
status: draft
date: 2026-12-16
needs:
  - "[[44-every-when]]"
  - "[[46-entered]]"
  - "[[48-for-each]]"
  - "[[52-defop]]"
  - "[[58-match]]"
  - "[[63-transitions]]"
  - "[[65-stored]]"
  - "[[66-gpu]]"
---
# Der Swap

Was ein Swap mit dem Zustand tut: welche Zelle der neuen Fassung welche Zelle der alten übernimmt, was ein Verlust ist, was mit `(entered?)` und dem Körper eines `every-when` geschieht (N1 bis N6 und N8 in `brainstorming/nd-abschluss.md`, kern 7 Nr. 19, E16 Regel 6). Die Sätze stehen in [[ADR-0074]] und [[ADR-0108]]; wie ein Beispiel einen Swap schreibt, sagt [[ADR-0076]] ([[65-stored]]). Der Ablauf eines Swaps, seine Hinweise, der Plan und die Bewährungszeit gehören zu einem späteren Paket; die Kästen unten nennen, was dem Modell fehlt.

Im Modell geschieht ein Swap zwischen zwei Ticks von `main`, nach dem Tick, den die Trennzeile nennt. Alles andere läuft weiter: Nachrichten, die unterwegs sind, kommen an ([[60-islands]]), die `Stored` halten, was gespeichert ist, und jede Island zählt ihre Ticks weiter. Die neue Fassung beginnt mit leeren Zellen ([[SWAP-13]]), und der Swap legt hinein, was er zuordnet. Lehnt er ab, läuft die alte Fassung, als wäre nichts geschehen ([[SWAP-01]]).

## Was der Swap zuordnet

Eine Seite eines Swaps ist eine Fassung des Programms, so wie die Umschreibungen sie lassen ([[REWRITE-02]]): jedes `every` als sein `every-when`, jeder Knoten an der Stelle, an der er geschrieben steht. Dazu gehört, was der Prüfer an ihr aufschreibt, und der Typ jedes Ausdrucks. Ein Paar ist ein Körper der alten Fassung A und der Körper der neuen Fassung B, den der Swap für ihn findet: zuerst der Körper jeder Island ([[SWAP-03]]), dann der Körper jeder Instanz eines Operators und jedes Elements ([[SWAP-04]] bis [[SWAP-07]]).

`walk` geht durch einen Körper und gibt jedem Knoten einen `Spot`: die Zweige zu ihm, die Bindung, in deren Wert er steht, was um ihn steht, und seine Rolle, `'branch'` für einen Zweig, `'value'` für den ganzen Wert einer Bindung. Der Körper eines `for-each` ist ein eigener Körper. `stelle` setzt daraus die Stelle eines Namens zusammen: die Zweige, die äußerste Bindung, in deren Ausdruck die Form steht, die ihn bindet, und den Namen ([[SWAP-08]], [[SWAP-09]]). Ein `Body` hält die Knoten eines Körpers und zu jeder Stelle die Orte der Zellen, die so heißen; mehr als einer sind es, wo die Stelle sie nicht unterscheidet.

```python
@dataclass
class SwapSide:
    """One version of a swap: its program as it is written, and as the rewritings leave it (REWRITE-02), what the checker
    gathered from it, the type of each expression and each node by its written place."""
    program: tuple
    trees: list
    facts: object
    types: dict
    nodes: dict
    fixed: set = field(default_factory=set)              # the places at which a literal is of structure (SWAP-24)
    unclear: set = field(default_factory=set)            # those at which one may be (box structure)


def side_of(trees):
    facts = gather(trees)
    whole = {w.path: w for w in facts.notes.get('every-whens', [])}
    plain, nodes = [rewritten(t, whole) for t in trees], {}
    for t in plain:
        for n in inside(t):
            nodes.setdefault(n.path, n)                  # the beat of an every lies at the place of its n (44-every-when)
    return structured(SwapSide(trees, plain, facts, types_of(trees), nodes))


def rewritten(node, whole):
    """A tree with each every as the every-when it stands for, each node at its written place."""
    node = whole.get(node.path, node)
    if isinstance(node, Seq):
        return Seq(node.open, tuple(rewritten(n, whole) for n in node.items), node.line, node.path)
    return node


def head_of(node):
    return node.items[0].text if is_call(node) and is_name(node.items[0]) else None


def stelle(labels, bound, name):
    """The Stelle of a name a form binds: the branches to the form, the outermost binding whose expression holds the
    form, and the name (N8)."""
    return labels, bound and (bound[1] or bound[2]), name


@dataclass(eq=False)
class Spot:
    """A node in a body: the branches to it from outside in, the Stelle of the binding whose expression holds it, its
    role, and the spots of the nodes around it from outside in."""
    node: object
    labels: tuple = ()
    bound: tuple = None
    role: str = None
    around: tuple = ()


APART = {'for-each': 2}   # head -> how many items of the form belong to the body around it; the rest is a body of its own (chapter 91)


def walk(s):
    """This spot of a body and each in it, in the order of the rewritten tree."""
    yield s
    node, around = s.node, s.around + (s,)
    if head_of(node) == 'let' and let_parts(node):
        names, values, body = let_parts(node)
        for n, v in zip(names, values):
            bound, role = (s.bound, None) if is_blank(n) else (stelle(s.labels, s.bound, n.text), 'value')
            yield from walk(Spot(v, s.labels, bound, role, around))
        for b in body:
            yield from walk(Spot(b, s.labels, s.bound, None, around))
    elif isinstance(node, Seq):
        for i, kid in enumerate(node.items[:APART.get(head_of(node))]):
            label = branch_label(node, i)
            yield from walk(Spot(kid, s.labels + label, s.bound, 'branch' if label else None, around))


def branch_label(node, i):
    """What names the branch at this place of a form in a Stelle: its position in an if, also in the if a when stands
    for, its case in a match and in an xfade (SWAP-09, SWAP-22); () where no branch stands."""
    head = head_of(node)
    if i > 1 and head in ('if', 'when'):
        return (('if', i),)
    if i > 1 and head == 'match' or head == 'xfade' and xfade_parts(node) and i >= len(node.items) - len(xfade_parts(node)[2]):
        return (('case', case_of(node.items[i].items[0])),)
    return ()


def site(cell):
    """Where a cell lies in the program as it is written: that of an element at its for-each."""
    return tuple(k for k in written(cell[0]) if not isinstance(k, tuple))


def cell_place(b, facts):
    """Where the cell of a name lies: at the form that binds it, that of an input at the name of its island (61-ports)."""
    return b.place + (1,) if any(b is i for i, e in facts.notes.get('inputs', [])) else b.place


class Body:
    """A body of one version: its spots, the first at each place, and the forms that bind a name in it by the Stelle of
    the name, all of them and those that hold a cell for it. The names of an element are cells in its body (SWAP-07); it
    knows their for-each as the element."""
    def __init__(self, side, roots, role=None, element=None):
        self.side, self.spots, self.at = side, [s for r in roots for s in walk(Spot(r, role=role))], {}
        self.element = element and Spot(element)
        for s in self.spots + [self.element] * bool(element):
            self.at.setdefault(s.node.path, s)
        bound = [(s, b.name) for b in side.facts.bindings for s in [self.at.get(cell_place(b, side.facts))] if s]
        self.names = by_stelle([(s, n) for s, n in bound if head_of(s.node) != 'for-each'])
        self.cells = by_stelle([(s, n) for s, n in bound if (s is self.element or head_of(s.node) != 'for-each')
                                and keeps_value((s.node.path, n), side)])


def by_stelle(bound):
    """The places of the forms that bind these names, by the Stelle of each name."""
    out = {}
    for s, name in bound:
        out.setdefault(stelle(s.labels, s.bound, name), []).append(s.node.path)
    return out


LOST = '(lost)'                       # the binding of a spot of A that B has no binding for; no Stelle looks like it


class Pair:
    """A body of A and the body of B the swap finds for it, each given by its roots and their role, that of an element also
    by its for-each."""
    def __init__(self, a, b, ra, rb, role=None, ea=None, eb=None):
        self.a, self.b, self.old, self.new = a, b, Body(a, ra, role, ea), Body(b, rb, role, eb)

    def bound(self, s, body):
        """The Stelle of the binding whose expression holds this spot, as B has it; LOST where B has none for it, None
        where no binding holds the spot."""
        return s.bound and (found(s.bound, self.old.names, self.new.names) or LOST) if body is self.old else s.bound
```

![[SWAP-01]]

![[SWAP-02]]

![[SWAP-03]]

## Instanzen und Elemente

Eine Instanz ist ein Aufruf eines `defop`, dessen Körper Zustand hat, oder ein `for-each`, mit der Bindung, in deren Wert sie steht. `frame` geht eine Stelle von außen nach innen entlang: über jede Instanz und jedes Element auf dem Weg zum Körper, in dem ihr letztes Stück liegt. Ein Element liegt in einem `for-each` und findet seinen Körper über den Schlüssel ([[SWAP-07]]); ordnet der Swap einem `for-each` den Aufruf eines `defop` zu oder umgekehrt ([[SWAP-06]]), findet keine Zelle darin einen Platz.

```python
def defops_at(facts):
    """The defop of each instance by its place: that of a call, or of a bare name that stands as a function (FN-16)."""
    return {c.path: d for c, d in operator_calls(facts) + bare_operator_names(facts)}


def operators(body):
    """The instances of a body: each of a defop and each for-each, with its operator and whether that holds state."""
    facts = body.side.facts
    holds = {q: in_body(d, state_places(facts), facts) for q, d in defops_at(facts).items()}
    return [(s, (holds.get(s.node.path, True), head_of(s.node) or s.node.text)) for s in body.spots
            if s.node.path in holds or head_of(s.node) == 'for-each']


def defop_of(side, node):
    return side.nodes[defops_at(side.facts)[node.path].path]


INSIDE = []               # functions(place, pair) -> the pair of bodies in a form in APART that a written place lies in: None where it lies in none, False where the swap finds none for it (chapter 91)


def frame(place, p):
    """The pair of bodies the last part of a place lies in, the place in B before that part, and that part as it is
    written; None where the swap finds no instance on the way."""
    cut = next((i for i, s in enumerate(place) if s == AT or isinstance(s, tuple)), None)
    for find in INSIDE:
        inner = find(place[:cut], p)                     # up to the first instance or element; without one, the whole place
        if inner is not None:
            return frame(place, inner) if inner else None
    if cut is None:
        return p, (), place
    there = instances(p).get(place[:cut])
    if there is None:
        return None
    here = p.a.nodes[place[:cut]]
    if (head_of(there) == 'for-each') != isinstance(place[cut], tuple):
        return None                                      # an element finds no body of an operator, nor the reverse
    if isinstance(place[cut], tuple):                    # an element, by its key and rank (SWAP-07, EACH-29)
        inner = Pair(p.a, p.b, each_parts(here)[2], each_parts(there)[2], ea=here, eb=there)
        f = frame(place[cut + 2:], inner)
        return f and (f[0], there.path + place[cut:cut + 2] + f[1], f[2])
    f = frame(place[cut + 1:], Pair(p.a, p.b, [defop_of(p.a, here)], [defop_of(p.b, there)]))
    return f and (f[0], there.path + (AT,) + f[1], f[2])
```

![[SWAP-04]]

![[SWAP-05]]

![[SWAP-24]]

![[SWAP-25]]

![[SWAP-26]]

![[SWAP-27]]

![[SWAP-54]]

![[NR-203]]

![[SWAP-06]]

![[SWAP-07]]

## Zellen in einem zugeordneten Körper

`moved` gibt einer Zelle von A die Zelle von B, die sie übernimmt, oder nichts, und prüft, ob beide denselben Typ haben ([[SWAP-11]]). `follows` findet sie. Eine Zelle, die ein Name ist, folgt ihrer Stelle ([[SWAP-08]], [[SWAP-10]]); gesucht wird sie in B nur unter den Namen, die dort ein `prev` liest, denn die übrigen sind keine Zellen ([[SWAP-12]]). Der Name eines Elements hat seine Stelle im Körper des Elements ([[SWAP-07]]); die Zelle einer Form, die der ganze Wert einer Bindung ist, folgt der Bindung ([[SWAP-18]]). Was die Stelle danach nicht unterscheidet, ordnet `twins` ([[SWAP-19]]): zwei Formen, die denselben Namen binden, zwei Formen ohne eigenen Namen, zwei Zweige; ein Zweig und was in einer solchen Form steht, geht mit ihr ([[SWAP-20]]), und das Bit eines Zweigs folgt dem Zweig ([[ENTER-13]]). Das Bit der obersten Ebene oder eines Elements folgt seinem Kontext, und was ein `every-when` sich über seinen Kontext merkt, ebenso.

```python
def moved(cell, top):
    """The cell in B that takes over a cell of A in an island, with a type that fits; None where B has none."""
    there = follows(cell, top)
    if there:
        type_stays(top, cell, there)
    return there


def follows(cell, top):
    """The cell in B that a cell of A in an island is, whatever its type; None where B has none."""
    place, name = cell
    f = frame(place, top)
    if f is None:
        return None
    p, before, last = f
    if isinstance(name, tuple):                          # an every-when holds what the entries of its context were
        there = follows((name[1], None), top)
        if not there:
            return None
        name = (name[0], there[0])
    if not last and not keeps_value(cell, top.a):        # the context of the island or of an element
        return before, name
    here = p.old.at.get(last) if last else p.old.element
    there = here and partner(here, name, p)
    if not there:
        return None
    if holds(there.node) and ending(str(name)):
        name = holds(there.node)                         # as many hold-when and try as stand around it there (SWAP-53)
    before = before if last else before + (AT,)          # the body of an element lies behind it
    if there is p.new.element:
        return before[:-1], name
    return before + there.node.path, name


OF_BRANCH = [ENTRY, ENTRIES]


def of_branch(name):
    """Is this cell the bit of a branch, or does it hold what entered there (ENTER-08)?"""
    return name in OF_BRANCH or isinstance(name, tuple)


def binder(s, name, p, old, new):
    """The spot of B that binds this name as this form or branch of A does, both by these names of the two bodies."""
    held = held_pairs(p) if holds(s.node) else {}
    if s in held:
        return held[s]
    key = next(k for k, places in old.items() if s.node.path in places and k[2] == name)
    there = [q for q in new.get(found(key, old, new), ()) if p.new.at[q] not in held.values()]    # by its Stelle or its name (SWAP-08, SWAP-10)
    if len(old[key]) == len(there) == 1:
        return p.new.at[there[0]]
    if head_of(s.node) == 'let':
        return None if holds(s.node) else twin(let_kind(name, s.node, p.a), s, p)
    if s.role == 'branch':                               # a pattern binds its names at its branch
        mate = twin(BRANCH, s, p)
        return mate if mate and mate.node.path in new.get(stelle(mate.labels, mate.bound, name), ()) else None
    spots = map(p.new.at.get, there)                     # the element, the defop or the island binds the name
    return next((t for t in spots if t.role != 'branch' and head_of(t.node) != 'let'), None)


def binds(s, name, names):
    """Does this form bind the name, among these names of its body?"""
    return any(s.node.path in places and k[2] == name for k, places in names.items())


def partner(s, name, p):
    """The spot of B that takes over what a form or a branch of A holds under this name."""
    if binds(s, name, p.old.cells):
        return binder(s, name, p, p.old.cells, p.new.cells)
    if binds(s, name, p.old.names):
        return binder(s, name, p, p.old.names, p.new.names)
    if of_branch(name):                                  # the bit of a branch (ENTER-13)
        return twin(BRANCH, s, p)
    if s.role != 'value':
        there = twin(form_kind(s, p.a), s, p)
    else:                                                # the whole value of a binding (SWAP-18)
        let = binder(s.around[-1], s.bound[2], p, p.old.names, p.new.names)
        value = let and bound_value(let.node, s.bound[2])
        there = value and p.new.at[value.path]
        there = there if there and form_kind(there, p.b) == form_kind(s, p.a) else None
    return there if there and (name != ':time' or name in xfade_parts(there.node)[1]) else None    # without :time it holds none


CELL_TYPES = {}           # name of a cell that no program can bind -> function(node, side): the type of what it holds; later chapters add theirs


def cell_type(cell, side):
    """The type of what a cell holds: that of the form where the cell has no name, for the weights behind :time that of
    what the xfade looks at, else that of a prev on the name, whose start value alone says it (PREV-07), or of the name
    where none reads it whole; None for a bit."""
    place, name = site(cell), cell[1]
    if name in CELL_TYPES:
        return CELL_TYPES[name](side.nodes[place], side)
    if name == ':time':
        return side.types[side.nodes[place].items[1].path]
    if name is None or name == head_of(side.nodes.get(place)) == 'retain':
        return side.types[place]
    own = typing(side.facts).own
    b = next((b for b in side.facts.bindings if (cell_place(b, side.facts), b.name) == (place, name)), None)
    read = [p.place for p in side.facts.notes.get('prevs', []) if p.target and p.target.binding is b and is_name(side.nodes[p.place].items[1])]
    return None if b is None else side.types[read[0]] if read else show_type(own[b])


def named_prevs(facts):
    """The places of the prevs that read the cell of a name, also behind a field path (cell_of in PREV-02)."""
    return {p.place for p in facts.notes.get('prevs', []) if p.target and p.target.binding}


def bound_value(node, name):
    """The whole expression of the binding of this name in a let; None where the form is no let."""
    names, values, body = let_parts(node) if head_of(node) == 'let' else ((), (), ())
    return next((v for n, v in zip(names, values) if n.text == name), None)
```

![[SWAP-08]]

![[SWAP-18]]

![[SWAP-19]]

![[SWAP-20]]

![[NR-60]]

![[SWAP-53]]

![[NR-124]]

![[SWAP-09]]

![[SWAP-21]]

![[SWAP-22]]

![[SWAP-23]]

![[SWAP-10]]

![[SWAP-11]]

## Pools mit anderer Kapazität

Ein Pool in einer Zelle hat nach dem Swap so viele Plätze, wie die neue Fassung ihm gibt. `refitted` rechnet das aus ([[SWAP-28]]) und sagt, ob der Swap deshalb eine Bestätigung braucht: sonst immer, wenn er kleiner wird ([[SWAP-29]]), in einer exakten Island nur, wenn ein belegter Platz wegfällt ([[SWAP-30]]). Wird der Pool größer, beginnen die neuen Plätze mit dem Wert aus `:init`, wenn er eines hat ([[SWAP-32]]). Ein geändertes `:overflow` gilt sofort ([[SWAP-33]]). Der Wert eines `every-when`, dessen Körper nach dem Swap einmal läuft, wird neu gerechnet ([[EVERY-16]]); an ihm verliert der Swap nichts.

![[SWAP-28]]

![[SWAP-29]]

![[SWAP-30]]

![[SWAP-31]]

![[SWAP-32]]

![[SWAP-33]]

![[NR-205]]

![[NR-206]]

![[SWAP-55]]

![[NR-207]]

## Verlust und Ablehnung

![[SWAP-12]]

![[SWAP-34]]

![[SWAP-13]]

![[SWAP-14]]

## Der Swap

`swap` beginnt die neue Fassung zur Zeit des nächsten Ticks von `main`, mit den Nachrichten und den `Stored` des Laufs, und legt in jede Island jede Zelle mit Zustand, die es zuordnet. Die oberste Ebene jeder Island, die es behält und die schon gerechnet hat, ist ein zugeordneter Kontext ([[ENTER-13]]); eine Island, die ein Neustart frisch beginnt, tritt in ihrem ersten Tick ein ([[STORE-21]]). Für jedes `every-when`, dessen Körper sich ändert und der rein ist, schreibt es auf, dass der Körper einmal läuft, in jeder Instanz und jedem Element; ebenso für eines, dessen Körper seit einem früheren Swap darauf wartet ([[EVERY-16]]). Eine Nachricht, die schon gesendet ist, hat den Typ ihres Ports; ändert der Swap diesen Typ oder die Definition eines Records oder Enums, den er nennt, sagt E17, was gilt, und das Modell hält an (Kasten `shapes`). Was dabei keinen Platz findet, ist ein Verlust ([[SWAP-12]]), außer dem Bit eines Zweigs, eines Elements oder einer Island, in deren Form weder Zustand noch ein `(entered?)` steht ([[SWAP-34]]). Mit einem Verlust ohne Bestätigung gibt es den alten Lauf zurück.

```python
def body_of(trees, name):
    """What an island computes: for main the expressions on the top level, for show nothing of the program, else the
    body of its defisland, after its name, where the cells of its inputs lie (61-ports)."""
    if name in ('main', 'show'):
        return expressions(trees) if name == 'main' else []
    return [island_heads(trees)[name].name, *island_heads(trees)[name].body]


def on_gpu(cells, side):
    """A swap does not take over a value on the GPU yet (box gpu-state)."""
    for cell, value in cells.items():
        if any(isinstance(v, Raster) or isinstance(v, Pool) and v.gpu for v in contents(value)):
            raise Unspecified('gpu-state', f'die Zelle in Zeile {side.nodes[site(cell)].line} hält einen Wert auf der GPU')


def handed_on(facts):
    """The places whose value goes on without being called there: the end of each defop, fn and method, and each default."""
    defops = [node for node, own in facts.notes.get('defops', [])]
    forms = defops + [fn for fn, owner in facts.notes.get('fns', [])] + [m for find in METHOD_CALLS for call, methods in find(facts) for m in methods]
    return [f.items[-1].path for f in forms] + [p.items[3].path for d in defops for word, p in param_parts(defop_parts(d)[1])[1] if len(p.items) == 4]


def is_called(path, facts, seen=()):
    """Does something call the function that arrives at this place: at the head of a call, or as an argument of a form of
    the library or of a defop, a fn or a method that calls its parameter (EVERY-25)?"""
    call, params = parameters_given(path, facts)
    return (let_binding(path, facts) is None and value_place(path, facts) == path and path not in handed_on(facts)
            and (call is None or any(calls_it(param, facts, seen) for param in params if param not in seen)))


def calls_it(param, facts, seen=()):
    """Does the body with this parameter call the function that it gets?"""
    return any(is_called(place, facts, (*seen, param)) for u in uses_of([param], facts) for place in way_of(u.path, facts))


def functions_at(p, side, seen=()):
    """The code of the function that the expression at this place of the run gives, or nothing where it gives none."""
    facts, q, node = side.facts, written(p), side.nodes[written(p)]
    outer = p[:len(p) - len(q) - 1]                                # the call in whose instance the place lies
    at = lambda place: functions_at(place, side, (*seen, q)) if written(place) not in seen else []
    if is_call(node) and node.items[0].text == 'fn':
        return [p]
    if is_call(node) and node.items[0].text in ('let', 'do', '|>'):
        return at(place_beside(p, node.items[-1].path))
    if bound_expression(node, facts) is not None:
        return at(place_beside(p, bound_expression(node, facts).path))
    found = [p + (AT,) + defop.path for use, defop in bare_operator_names(facts) if use.path == q]
    found += [body for use, body in instances_taken(p, side.program) if use.path == q and not is_call(use)]
    for call, defop in operator_calls(facts):
        if call.path == q:                                         # what the call gives
            found += at(p + (AT,) + defop.items[-1].path)
        for b, given in params_given(call, defop, facts) if outer and call.path == written(outer) else ():
            if any(u.path == q and u.binding is b for u in facts.uses):        # what it gives its parameter
                found += at(place_beside(p if lies_in(given.path, defop.path) else outer, given.path))
    for call, head in facts.notes.get('calls', []):
        if call.path == q and head.binding not in [own for d, own in facts.notes.get('defops', [])]:
            found += [f for fn, owner in facts.notes.get('fns', []) if let_binding(fn.path, facts) is head.binding for f in at(place_beside(p, fn.items[-1].path))]
            found += [f for e in call.items[1:] for find in GIVES_BACK if find(e.path, facts) is call for f in at(place_beside(p, e.path))]
    return found


def params_given(call, defop, facts):
    """Each parameter of the defop with what the call gives it, or with its default."""
    given = {p.items[0].text: p.items[3] for word, p in param_parts(defop_parts(defop)[1])[1] if len(p.items) == 4} | dict(passed(call, defop))
    return [(b, given[b.name]) for b in facts.bindings if b.place == defop.path and b.name in given]


def code_at(places, side):
    """The code that computes at these places of the run: what stands there and the bodies of each defop, fn and method that
    it calls by name, also through those (EVERY-20) and through what it hands them to (EVERY-25); of a method that of the
    instance the call takes (IFACE-11)."""
    facts = side.facts

    def calls(p):
        here = [place_beside(p, q) for q in side.nodes if lies_in(q, written(p))]
        return ([(written(q), f) for q in here for f in functions_at(q, side) if written(f) != written(q) and is_called(written(q), facts)]
                + [(call.path, f) for call, defop in operator_calls(facts) if lies_in(call.path, written(p)) for b, e in params_given(call, defop, facts)
                   if lies_in(e.path, defop.path) and calls_it(b, facts) for f in functions_at(place_beside(p, call.path) + (AT,) + e.path, side)]
                + [(call.path, place_beside(p, call.path) + (AT,) + defop.path) for call, defop in operator_calls(facts) if lies_in(call.path, written(p))]
                + [(use.path, place) for use, place in instances_taken(p, side.program) if is_call(use)])
    return Code(places, lambda p: text_of(side.nodes[written(p)]), calls, side.program)


def changed(cell, there, a, b):
    """Does the swap change the code of the body of an every-when, the cells of which these are: itself, its literals or
    what it calls?"""
    def body(cell, side):
        path = tuple(k for k in cell[0] if not isinstance(k, tuple))
        return code_at([place_beside(path, n.path) for n in every_when_parts(side.nodes[site(cell)])[1]], side)
    return body(cell, a) != body(there, b)


def pure_body(node, side):
    """Has the body of the every-when neither state nor an effect?"""
    places = state_places(side.facts) + effect_places(side.facts)
    return not any(found_in(n, places, side.facts) for n in every_when_parts(node)[1])


def main_reads(trees):
    """The type of the :init of a reader of each output of main that has one."""
    types = types_of(trees)
    return {(q, n): next(types[b.path] for a, b in zip(form.items, form.items[1:]) if text_of(a) == ':init')
            for form, line, q, n in sources_named(gather(trees)) if q == 'main'}


def port_types(trees):
    """The type of each port that an island, main or show sends to, by its sender: each output of an island and each
    input without :from, as its head writes it, and each output of main and each Control, as the typing gives it
    (PORT-34, SRC-25, SRC-29), or where a hole leaves it open as its reader has it (TYPE-34); ? for a Control without a
    :default that nobody reads."""
    types = types_of(trees)
    out = {('main', name): text_of(e.type) for name, e in main_outputs(trees, types).items()}
    out.update({k: typ for k, typ in main_reads(trees).items() if out.get(k) == ANY.name})
    for name, head in island_heads(trees).items():
        out.update({(name, e.name.text): text_of(e.type) for e in entries(head, ':out')})
        out.update({('show', (name, e.name.text)): text_of(e.type) for e in entries(head, ':in') if e.get(':from') is None})
    out.update({('show', t.items[1].text): types.get(t.path, '?') for t in trees if head_of(t) == 'Control'})
    return out


def sent_typed(s, trees):
    """A message keeps the type of its port: where the swap changes that type, or the definition of a record or an
    enum it names (STORE-14), E17 decides (box shapes). A type of main that a hole leaves open does no harm where nobody reads."""
    before, after, read = port_types(s.islands.trees), port_types(trees), main_reads(trees)
    changes = {k for k in after if k in before and (
        before[k] != after[k] and (k in read or k[0] != 'main' or ANY.name not in (before[k], after[k])) or named_definitions(s.islands.trees, after[k]) != named_definitions(trees, after[k]))}
    for (sender, port), letters in s.islands.letters.items():
        if letters and (sender, port) in changes:
            raise Unspecified('shapes', f'eine Nachricht an {port} hat den Typ {before[(sender, port)]}, '
                                        f'der Port in der neuen Fassung einen anderen')


SWAPPED = []              # functions(session before, session after) told of a swap that is done (86-devices)
UNDONE = []               # functions({cell of A: the cell of B that takes it over, or None}, pair, the cells of A, the cells of B so
                          # far), told what the swap found: they take back what is lost with another cell and add what B needs beside it (chapter 91)


def swap(s, trees, confirm):
    """The swap to the program after the tick of main that the line names."""
    a, b, heads = side_of(s.islands.trees), side_of(trees), s.islands.heads
    sent_typed(s, trees)
    new = begin(trees, s.islands.kept, DISPLAY.begins(s.done['main']))
    gone = {port for port, typ in port_types(s.islands.trees).items() if not typ.startswith('(Events')} - port_types(trees).keys()
    new.islands.letters = {port: letters for port, letters in s.islands.letters.items() if port not in gone}
    new.islands.arrivals, new.islands.saves = s.islands.arrivals, s.islands.saves
    lost = False
    for name, cells in s.cells.items():
        state = {c: v for c, v in cells.items() if not computed_anew(c, a)}
        if name not in new.cells:                        # an island by its name (SWAP-03)
            lost = lost or any(is_loss(c, a, name) for c in state)
            continue
        on_gpu(state, a)
        top = Pair(a, b, body_of(a.trees, name), body_of(b.trees, name))
        if name in s.ran:                                # its top level ran: a context the swap finds, no entry (ENTER-13)
            new.cells[name][(TOP, ENTRY)] = True
        cells_of_b = {cell: moved(cell, top) for cell in state}
        for undo in UNDONE:
            undo(cells_of_b, top, state, new.cells[name])
        for cell, there in cells_of_b.items():
            if not there:
                lost = lost or is_loss(cell, a, name)
                continue
            here, now, value = a.nodes.get(site(cell)), b.nodes.get(site(there)), state[cell]    # no nodes at the bit of the top level
            waits = cell[0] in s.islands.forced.get(name, ())                # its body has not run since an earlier swap
            if cell[1] is None and head_of(here) == 'every-when' and (waits or changed(cell, there, a, b)) and pure_body(now, b):
                new.islands.forced.setdefault(name, set()).add(there[0])        # its value is computed anew
            else:
                value, less = refitted(value, cell, there, top, name in heads and is_exact(heads[name]))
                lost = lost or less
            new.cells[name][there] = value
        side_by_side(new.cells[name], b)
    if lost and not confirm:
        return s
    for told in SWAPPED:
        told(s, new)
    return new


def side_by_side(cells, b):
    """The if of a later case of a cond is no context (COND-03), but the one it comes from was. Where its bit says that it
    did not run, no case in it ran, whatever their bits still say. An every-when in its condition reads the context around
    the cond now: if its body had seen each entry of the if (ENTER-08), it has seen each there, too."""
    later = {c[0]: b.nodes[site(c)] for c in cells if goes_on(b.nodes.get(site(c)))}
    contexts = [place for place, name in cells if name == ENTRY and place not in later]
    for place, step in later.items():
        listed, around = cells.pop((place, ENTRIES), ()), max((c for c in contexts if lies_in(place, c)), key=len, default=TOP)
        for name in [n for p, n in cells if p == place and isinstance(n, tuple)]:
            if cells.pop((place, name)) == listed:
                cells[(around, name)] = cells.get((around, ENTRIES), ())
        if not cells.pop((place, ENTRY)):
            cells.update({c: False for c in [(place + v.path[len(step.path):], ENTRY) for v in values_of(step)] if c in cells})


SWAPS.append(swap)
```

Der Port behält seinen Typ `Punkt`, aber die neue Fassung ändert, was ein `Punkt` ist; die Nachricht aus der alten Fassung wäre keiner mehr:

```fuga clean open=shapes ticks=4
(defrecord Punkt (x Int))
(defisland a :tick 60 :out [(p Punkt :init (Punkt :x 0))]
  (send (Punkt :x 1) -> p))
(let [p (port a p)] p.x)
;; === swap 2
(defrecord Punkt (x Float))
(defisland a :tick 60 :out [(p Punkt :init (Punkt :x 0.0))]
  (send (Punkt :x 1.5) -> p))
(let [p (port a p)] p.x)
```

Ebenso, wo der Typ des Ports die geänderte Definition nur mittelbar nennt, hier über das Feld `farbe`:

```fuga clean open=shapes ticks=4
(defenum Farbe (Rot) (Blau))
(defrecord Punkt (farbe Farbe))
(defisland a :tick 60 :out [(ps (List Punkt) :init [])]
  (send [(Punkt :farbe (Rot))] -> ps))
(count (port a ps))
;; === swap 2
(defenum Farbe (Blau))
(defrecord Punkt (farbe Farbe))
(defisland a :tick 60 :out [(ps (List Punkt) :init [])]
  (send [(Punkt :farbe (Blau))] -> ps))
(count (port a ps))
```

Ein Control hat den Typ seines `:default` ([[SRC-25]]). Ändert ihn der Swap, läse `main` im Tick danach noch die 1 der alten Fassung, wo der Prüfer einen `Float` kennt. Ebenso, wo in der neuen Fassung der `:default` fehlt und die Leser dem Control einen anderen Typ geben ([[SRC-29]]) oder es keiner liest. Ein anderer Wert desselben Typs ist erlaubt:

```fuga clean open=shapes ticks=6
(Control c :default 1)
(control c)
;; === swap 3
(Control c :default 0.5)
[(control c) 1]
```

```fuga clean open=shapes ticks=6
(Control c :default 1)
(control c)
;; === swap 3
(Control c)
[(control c :init 0.5) 0.5]
```

```fuga clean open=shapes ticks=6
(Control c :default 1)
(control c)
;; === swap 3
(Control c)
2
```

```fuga clean value=1,1,1,1,1,1 ticks=6
(Control c :default 1)
(control c)
;; === swap 3
(Control c)
(control c :init 2)
```

```fuga clean value=1,1,1,1,2,2 ticks=6
(Control c :default 1)
(control c)
;; === swap 3
(Control c :default 2)
(control c)
```

Eine Definition, die kein Port nennt, darf der Swap ändern:

```fuga clean value=0,1,1,2 ticks=4
(defrecord Punkt (x Int))
(defrecord Rand (breite Int))
(defisland a :tick 60 :out [(p Punkt :init (Punkt :x 0))]
  (send (Punkt :x 1) -> p))
(let [p (port a p)] p.x)
;; === swap 2
(defrecord Punkt (x Int))
(defrecord Rand (breite Float))
(defisland a :tick 60 :out [(p Punkt :init (Punkt :x 0))]
  (send (Punkt :x 2) -> p))
(let [p (port a p)] p.x)
```

Die Hinweise eines Swaps, `Moved` und `Keep`, kennt das Modell nicht; es hält an ihnen an (Kasten `hints`):

```python
@scanner('Moved')
@scanner('Keep')
def scan_hint(node, scope, owner, facts):
    unread(node, scope, facts, 'hints', f'ein Hinweis für den Swap in Zeile {node.line}')
```

```fuga clean open=hints
(Moved [main a] [main b])
(let [b (+ (prev b 0) 1)]
  b)
```

```fuga clean open=hints
(let [a (+ (prev a 0) 1)
      k (Keep [main a])]
  a)
```

Ein Wert auf der GPU in einer Zelle hält am Kasten `gpu-state` an:

```fuga clean open=gpu-state size=2x2 ticks=4
(let [s (+ (prev s (generate (rel 1.0) (fn [p] 0.0))) 1.0)]
  s)
;; === swap 2
(let [s (+ (prev s (generate (rel 1.0) (fn [p] 0.0))) 2.0)]
  s)
```

Ebenso eine Zelle im Körper eines Elements; dass jedes Element eine eigene Textur hält, meldet der Prüfer ([[GPU-68]]):

```fuga finding=W-KOSTEN-01@2,W-KOSTEN-01@5 open=gpu-state size=2x2 ticks=4
(for-each [x [1.0]]
  (let [s (+ (prev s (generate (rel 1.0) (fn [p] 0.0))) x)] s))
;; === swap 2
(for-each [x [1.0]]
  (let [s (+ (prev s (generate (rel 1.0) (fn [p] 0.0))) x)] s))
```

Ein `readback` blickt zurück wie ein `prev` ([[GPU-49]]), und was es liest, liegt auf der GPU. Auch dort hält das Modell an, wenn sich am Programm nichts ändert:

```fuga clean open=gpu-state size=2x1 ticks=5
(let [t (+ (prev t 0.0) 1.0)
      g (mean (generate (rel 1.0) (fn [p] t)) :else 0.0)]
  (readback g 0.0))
;; === swap 2
(let [t (+ (prev t 0.0) 1.0)
      g (mean (generate (rel 1.0) (fn [p] t)) :else 0.0)]
  (readback g 0.0))
```

Ein Name, den kein `prev` und kein `readback` liest, ist keine Zelle ([[SWAP-12]]), auch wenn sein Wert ein Raster ist, wie hier der eines Elements; jeder Tick rechnet es neu:

```fuga clean size=2x2 value=[2x2[1.0;1.0|1.0;1.0]],[2x2[1.0;1.0|1.0;1.0]],[2x2[2.0;2.0|2.0;2.0]]
(for-each [r [(generate (rel 1.0) (fn [p] 1.0))]] r)
;; === swap 2
(for-each [r [(generate (rel 1.0) (fn [p] 2.0))]] r)
```

## Was ein Swap ändert

![[SWAP-15]]

![[SWAP-16]]

![[SWAP-17]]

## Was das Modell weglässt

> [!missing] hints
> Die Hinweise eines Swaps (B2): `Moved`, `Keep` und `:was` an Zellen, Operatoren, Islands, Controls und Cues, die das Segment „Operator“ einer Stelle in der Schreibweise mit Modul (Paket Module), der Plan, der Verluste vor dem Swap nennt, und die Bestätigung im Werkzeug. Das Modell kennt nur `confirm` an der Trennzeile ([[ADR-0076]]); an einem Hinweis hält es an.

> [!missing] gpu-state
> Zustand auf der GPU über einen Swap oder einen Neustart: „GPU-Zustand auf Wunsch“ (kern 4.2 Nr. 4), was B1 Regel 1 flüchtig nennt. Das Modell hält an einer Zelle, die einen Wert auf der GPU hält, wenn ein Swap sie übernehmen soll; eine Island außer `main` mit einem Wert auf der GPU kennt es schon vorher nicht ([[67-rasters]]).

> [!missing] structure
> Welche Literale Struktur sind, wo der Weg zu einer Kapazität, einer Obergrenze, einer Größe, einer Schrittzahl oder einem `:key` weiter führt, als das Modell ihn verfolgt ([[SWAP-24]]), und ob es `:octaves` von `fbm` und die Zahl von `take`, `take-last` und `drop-last` sind ([[SWAP-25]]). Das Modell hält an, wo die Zuordnung eines Swaps davon abhängt.

> [!missing] shapes
> Ein Typ, der sich ändert: was E17 über verträgliche Typen, `Migrate` und Felder mit `:was` sagt, und eine Zelle, deren Typ ein Loch offen lässt; `ne-abschluss.md` 6.1a F4 friert sie ein ([[SWAP-11]]). Das Modell hält an, wo eine Zelle oder der Port einer Nachricht, die schon gesendet ist, auch ein Control, in der neuen Fassung einen anderen Typ hat oder wo die neue Fassung die Definition eines Records oder Enums ändert, den ihr Typ nennt. Ebenso, wo ein Swap die Kapazität oder das `:overflow` eines Pools ändern kann und nicht zu sehen ist, wie: wo er an den `pool` etwas ändert, aus denen der Pool kommen kann, und diese verschiedene Kapazitäten oder verschiedenes `:overflow` haben ([[SWAP-33]]), wo der Weg zu ihr weiter führt, als das Modell ihn verfolgt, und wo er in einer Liste, einer Map, einem Paar oder einem Enum steht oder ein `retain` ihn hält ([[SWAP-28]]). Bekommt ein Pool mit `:init` neue Plätze, hält es auch an, wo kein `prev` die Zelle liest, wo ein Ablauf sie hält, wo ein `prev`, das sie liest, nicht mit einem frischen Pool mit ebenso vielen Plätzen beginnt oder das Modell dem Startwert nicht folgt, wo dasselbe `:init` zweimal dasteht und wo ein zweiter Swap es ändert, bevor jemand die Plätze liest ([[SWAP-32]]).

> [!missing] probation
> Die Bewährungszeit, das Zurücknehmen eines Swaps, der Rückfall, Nachzügler und die Ablage, aus der ein Zweig zurückkommt (kern 7 Nr. 19, N19, E16 Regel 6). Im Modell gilt ein Swap, sobald er nicht abgelehnt ist, und nichts wird nachgespielt ([[STORE-27]]). Was ein bestätigter Swap verworfen hat, bringt kein späterer zurück, auch keiner zu einem früheren Text: weder eine Zelle noch den Platz eines Pools ([[SWAP-32]]).
