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
  - "[[67-rasters]]"
---
# Der Swap

Was ein Swap mit dem Zustand tut: welche Zelle der neuen Fassung welche Zelle der alten übernimmt, was ein Verlust ist, was mit `(entered?)` und dem Körper eines `every-when` geschieht (N1 bis N6 und N8 in `brainstorming/nd-abschluss.md`, kern 7 Nr. 19, E16 Regel 6). Die Sätze stehen in [[ADR-0074]] und [[ADR-0108]]; wie ein Beispiel einen Swap schreibt, sagt [[ADR-0076]] ([[65-stored]]). Die Zuordnungshinweise stehen in [[ADR-0144]]. Der Ablauf eines Swaps, der Plan und die Bewährungszeit gehören zu einem späteren Paket; die Kästen unten nennen, was dem Modell fehlt.

Im Modell geschieht ein Swap zwischen zwei Ticks von `main`, nach dem Tick, den die Trennzeile nennt. Alles andere läuft weiter: Nachrichten, die unterwegs sind, kommen an ([[60-islands]]), die `Stored` halten, was gespeichert ist, und jede Island zählt ihre Ticks weiter. Die neue Fassung beginnt mit leeren Zellen ([[SWAP-13]]), und der Swap legt hinein, was er zuordnet. Lehnt er ab, läuft die alte Fassung, als wäre nichts geschehen ([[SWAP-01]]).

## Was der Swap zuordnet

Eine Seite eines Swaps ist eine Fassung des Programms, so wie die Umschreibungen sie lassen ([[REWRITE-02]]): jedes `every` als sein `every-when`, ein `is` und ein `became?` aber so, wie sie dastehen ([[SWAP-57]], [[SWAP-66]]), jeder Knoten an der Stelle, an der er geschrieben steht. Dazu gehört, was der Prüfer an ihr aufschreibt, und der Typ jedes Ausdrucks. Ein Paar ist ein Körper der alten Fassung A und der Körper der neuen Fassung B, den der Swap für ihn findet: zuerst der Körper jeder Island ([[SWAP-03]]), dann der Körper jeder Instanz eines Operators und jedes Elements ([[SWAP-04]] bis [[SWAP-07]]).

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
        for n in inside(t) if head_of(t) != 'Moved' else [t]:    # a Stelle is no part of the program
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


def walk(s, without):
    """This spot of a body and each in it, in the order of the rewritten tree, but none at the places in `without`: what a
    hint names belongs to a pair of its own (SWAP-37). The branch that stands there stays, without its expression, where
    the hint names a call or a form and not the branch."""
    if s.node.path not in without:
        yield s
        for kid in right_under(s):
            yield from walk(kid, without)
    elif s.role == 'branch' and not without[s.node.path]:
        yield replace(s, node=Atom('_', s.node.line, s.node.path))


def right_under(s):
    """The spots right under this one."""
    node, around = s.node, s.around + (s,)
    if head_of(node) == 'let' and let_parts(node):
        names, values, body = let_parts(node)
        for n, v in zip(names, values):
            bound, role = (s.bound, None) if is_blank(n) else (stelle(s.labels, s.bound, n.text), 'value')
            yield Spot(v, s.labels, bound, role, around)
        for b in body:
            yield Spot(b, s.labels, s.bound, None, around)
    elif isinstance(node, Seq):
        for i, kid in enumerate(node.items[:APART.get(head_of(node))]):
            label = branch_label(node, i)
            yield Spot(kid, s.labels + label, s.bound, 'branch' if label else None, around)


LABELLED = {}             # head -> function(node, i): does item i of the form begin with a pattern that names it like a branch of a match (chapter 94)?


def branch_label(node, i):
    """What names the branch at this place of a form in a Stelle: its position in an if, also in the if a when stands
    for, its case in a match and in an xfade (SWAP-09, SWAP-22); () where no branch stands."""
    head = head_of(node)
    if i > 1 and head in ('if', 'when'):
        return (('if', i),)
    if (i > 1 and head == 'match' or head == 'xfade' and xfade_parts(node) and i >= len(node.items) - len(xfade_parts(node)[2])
            or head in LABELLED and LABELLED[head](node, i)):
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
    the name: `names` all of them, `cells` those that hold a cell for it. The names of an element are cells in its body
    (SWAP-07), and stand only there and in `wires`; it knows their for-each as the element. What hints name in it is left out (SWAP-37)."""
    def __init__(self, side, roots, role=None, element=None, named=(), value=None):
        """value: where a hint names a binding whose value is the root, its let and its name in B."""
        here = [n for n in named if not n.way]
        self.moved = {n.cell for n in here} | {cell for n in named if n.node for cell, around in holding(n.written(), side).items() if around}
        without = {n.node.path: n.branch for n in sorted(here, key=lambda n: n.branch) if n.node}
        let = value and Spot(value[0])
        top = dict(bound=stelle((), None, value[1]), role='value', around=(let,)) if value else dict(role=role)
        self.side, self.spots, self.at = side, [s for r in roots for s in walk(Spot(r, **top), without)], {}
        self.element = element and Spot(element)
        for s in self.spots + [self.element] * bool(element):
            self.at.setdefault(s.node.path, s)
        self.binders = [(s, b) for b in side.facts.bindings for s in [self.at.get(cell_place(b, side.facts))] if s
                        and (s is self.element or head_of(s.node) != 'for-each') and not is_blank(s.node)]
        bound = [(s, b.name) for s, b in self.binders if (() if s is self.element else s.node.path, b.name) not in self.moved]
        self.names = by_stelle([(s, n) for s, n in bound if s is not self.element])
        self.cells = by_stelle([(s, n) for s, n in bound if keeps_value((s.node.path, n), side)])
        self.wires = by_stelle(bound)
        if value:
            self.at.setdefault(let.node.path, let)
            self.names[stelle((), None, value[1])] = self.wires[stelle((), None, value[1])] = [let.node.path]


def by_stelle(bound):
    """The places of the forms that bind these names, by the Stelle of each name."""
    out = {}
    for s, name in bound:
        out.setdefault(stelle(s.labels, s.bound, name), []).append(s.node.path)
    return out


LOST = '(lost)'                       # the binding of a spot of A that B has no binding for; no Stelle looks like it


class Pair:
    """A body of A and the body of B the swap finds for it, each given by its roots and their role, that of an element also
    by its for-each. Where a hint names a node, `given` says that the two roots are the same; where it names a binding,
    `value` gives its let and its name in B, which both roots then have."""
    def __init__(self, a, b, ra, rb, role=None, ea=None, eb=None, hints=None, given=False, value=None):
        self.a, self.b, self.hints, self.given, self.known = a, b, hints or Hints(), given, {}
        self.old, self.new = Body(a, ra, role, ea, self.hints.old, value), Body(b, rb, role, eb, self.hints.new, value)

    def bound(self, s, body):
        """The Stelle of the binding whose expression holds this spot, as B has it; LOST where B has none for it, None
        where no binding holds the spot."""
        return s.bound and (found(s.bound, self.old.names, self.new.names) or LOST) if body is self.old else s.bound

    def reads(self, side):
        """How the swap reads an expression of this version, in this body or in the one that `body` names from the top of the
        island on, to compare it with one of the other version (SWAP-46)."""
        def read(node, body=None):
            hints = self.hints if body is None else self.hints.seen_from(body, side is self.b)
            names = self.once((names_by_hints, id(side), id(hints)), lambda: names_by_hints(self, side, hints))
            return named_as(node, lambda path: names(path, () if body is None else body[len(hints.start[side is self.b]):]))
        return read

    def once(self, what, compute):
        """What compute gives, computed once for this pair."""
        if what not in self.known:
            self.known[what] = compute()
        return self.known[what]
```

![[SWAP-01]]

![[SWAP-02]]

![[SWAP-03]]

## Zuordnungshinweise

Ein Zuordnungshinweis `(Moved [alt] [neu])` sagt dem Swap, was in Fassung B das ist, was in Fassung A woanders stand oder anders hieß. Er steht als Deklaration in Fassung B. Der Editor kann ihn auch mit dem Swap schicken, statt ihn in den Text zu schreiben (E16, „letztere stehen im Journal“); er sagt dann dasselbe.

![[SWAP-35]]

![[SWAP-36]]

![[SWAP-37]]

![[SWAP-51]]

![[SWAP-56]]

![[SWAP-67]]

![[NR-208]]

![[SWAP-38]]

![[SWAP-47]]

![[SWAP-39]]

![[SWAP-40]]

![[SWAP-50]]

![[SWAP-41]]

![[SWAP-42]]

![[SWAP-49]]

![[SWAP-43]]

![[SWAP-44]]

![[SWAP-48]]

![[SWAP-45]]

![[SWAP-52]]

![[SWAP-46]]

`segments` liest eine Stelle, `stands_for` findet in einer Fassung, was sie nennt: ein `Named` sagt den Weg vom Körper, in dem die Stelle beginnt, zu dem, in dem das Genannte steht, die Zelle seines Namens dort und seinen Ausdruck. `hints_of` hält die Zuordnungshinweise eines Swaps. Ein Paar von Körpern kennt die, die in ihm beginnen, und was irgendeiner in ihm nennt; das nimmt an den Schritten der Zuordnung nicht teil. `by_hint` gibt `frame` für einen Ort, den ein Zuordnungshinweis nennt, das Paar aus den beiden genannten Ausdrücken.

```python
from dataclasses import replace


@dataclass(frozen=True)
class Named:
    """What a Stelle names in one version: the way to its body, a step (place, AT) into each call and (place, key) into
    each for-each, the key None for every element; the cell of its name in that body; and its expression: the value of a
    binding, or a call, a form or a branch. Of a name also its binding."""
    way: tuple
    cell: tuple = None
    node: object = None
    branch: bool = False
    bound: object = None

    def call(self):
        return self.cell is None and not self.branch

    def written(self):
        """The place of its expression behind the calls on the way, without the elements; where it has none, as the name of an
        element, that of the form that binds it."""
        return self.body() + (self.node.path if self.node else self.bound.place)

    def body(self):
        """The calls on the way, without the elements."""
        return tuple(k for at, key in self.way if key == AT for k in at + (AT,))

    def value(self, side):
        """Where its value is computed, seen from the body where the Stelle begins (place_of_value)."""
        written = self.written()
        return place_of_value(written, side) if self.node else computed_by(self.bound, written, side)

    def holds(self, other):
        """Does the expression that this names hold what the other names, seen from the same body?"""
        at, there = self.node.path, other.written()
        return lies_in(there, at) and (there != at or not other.node or other.call() and not self.call())


@dataclass(frozen=True)
class Move:
    """What a hint names in A and in B; of a binding with a value in B its let there and its name."""
    old: Named
    new: Named


@dataclass
class Hints:
    """The hints of a swap by the names of the bodies in A and B where they begin, and the defops each says are the same;
    for one pair of bodies: the hints that begin there, what hints name in it and behind it, the hints for the names
    that can stand in it, where the two lie in the run, and the hints for the bodies around them. kin: what the defops of A
    and of B are called of which only the module is another (kin_of)."""
    moves: dict = field(default_factory=dict)
    same: dict = field(default_factory=dict)
    here: list = field(default_factory=list)
    old: list = field(default_factory=list)
    new: list = field(default_factory=list)
    near: list = field(default_factory=list)
    start: tuple = ((), ())
    around: object = None
    kin: tuple = ({}, {})

    def seen_from(self, body, new):
        """The hints for the names in this body of the run of A or of B: those of the innermost bodies around it."""
        return self if body[:len(self.start[new])] == self.start[new] else self.around.seen_from(body, new)

    def called(self, name, new):
        """What the swap calls a defop of A or of B that is the same as one with another name; None for any other."""
        same = {y: y for y in self.same.values()} if new else {**self.kin[0], **self.same}
        return same.get(name) or self.kin[1].get(name)

    def behind(self, old, new, here=()):
        """The hints for the bodies behind these ways, of which these begin there."""
        near = [(m.old and inside_of(m.old, old), m.new and inside_of(m.new, new)) for m in self.near]
        return Hints(self.moves, self.same, list(here), farther(self.old, old) + [m.old for m in here], farther(self.new, new) + [m.new for m in here],
                     [Move(x, y) for x, y in near if x or y] + list(here),
                     tuple(start + tuple(k for at, key in way for k in at + (AT,)) for start, way in zip(self.start, (old, new))), self, self.kin)


def farther(names, way):
    """What lies behind this way, seen from there."""
    return [replace(n, way=n.way[len(way):]) for n in names if len(n.way) >= len(way) and all(
        at == there and (key is None or key == AT or key == step) for (at, key), (there, step) in zip(n.way, way))]


def inside_of(named, way):
    """The same seen from the end of this way: in an element the names around it still stand, in the body of a call only its
    own; None where no name there means it."""
    for step in way:
        if step[1] != AT and [step[0]] != [at for at, key in named.way[:1]]:
            continue
        seen = farther([named], (step,))
        if not seen:
            return None
        named = seen[0]
    return named


def along_way(way, place):
    """The keys of the elements on this way that the hint leaves open, as this place goes it, and the place behind the way;
    None where the place goes elsewhere."""
    keys = []
    for at, key in way:
        step, place = place[len(at):len(at) + 1], place[len(at) + 1:] if place[:len(at)] == at else None
        if place is None or not step or (step != (AT,) if key == AT else not isinstance(step[0], tuple) or key not in (None, step[0])):
            return None
        keys += [step[0]] if key is None else []
        place = place[1:] if key != AT else place
    return keys, place


def place_behind(way, keys):
    """The place in the run where this way leads, with these keys where the hint leaves them open."""
    keys, out = iter(keys), ()
    for at, key in way:
        out += at + ((AT,) if key == AT else (key or next(keys), AT))
    return out


def by_hint(move, place, name, p):
    """What frame gives for a cell of A that this hint takes along; None where it does not, False where B has no place for it."""
    found = along_way(move.old.way, place)
    if found is None:
        return None
    rest, before = found[1], place_behind(move.new.way, found[0])
    if move.old.cell == (rest, name):
        return bool(move.new.cell) and (None, before, move.new.cell)
    old, new = move.old.node, move.new.node
    root = rest[:first_step(rest)]
    if not (old and new and root in [n.path for n in inside(old)]) or (
            root == old.path and of_branch(name) and not move.old.branch and rest == root):
        return None                                      # the bit of a branch belongs to the form around it
    f = frame(rest, p.once(id(move), lambda: named_pair(move, p)), name)
    return bool(f) and (f[0], before + f[1], f[2])


def of_operator(move, p):
    """The hints that begin in the defop of the last call on the way to what this one names, seen from there."""
    ways, starts = [], []
    for named, side in ((move.old, p.a), (move.new, p.b)):
        calls = [i for i, (at, key) in enumerate(named.way) if key == AT]
        if not calls:
            return []
        ways.append(named.way[calls[-1] + 1:])
        starts.append(defops_at(side.facts)[named.way[calls[-1]][0]].items[1].text)
    return [Move(old, new) for m in p.hints.moves.get(tuple(starts), []) for old, new in zip(farther([m.old], ways[0]), farther([m.new], ways[1]))]


def named_pair(move, p):
    """The pair of the two expressions a hint names (SWAP-37)."""
    old, new = move.old, move.new
    hints = p.hints.behind(old.way, new.way, of_operator(move, p))
    hints.here, hints.old, hints.new = ([m for m in hints.here if old.holds(m.old)], [n for n in hints.old if old.holds(n)],
                                        [n for n in hints.new if new.holds(n)])
    if old.cell and new.cell:
        return Pair(p.a, p.b, [old.node], [new.node], hints=hints, value=(p.b.nodes[new.cell[0]], new.cell[1]))
    return Pair(p.a, p.b, [old.node], [new.node], 'branch' if new.branch else None, hints=hints, given=True)
```

Die Segmente hinter dem ersten sind Zweige, Schlüssel und Namen, jeder mit einer Nummer oder ohne ([[SWAP-39]] bis [[SWAP-42]], [[SWAP-49]], [[SWAP-50]]).

```python
SIDES = {'then': 2, 'else': 3}        # the branches of an if, by their position in it


def segment(node):
    """What a segment of a Stelle after the first says: ('branch', its label), ('key', the key) or ('name', the name, its
    number or None); None where it is not written as one."""
    if is_name(node):
        return 'name', node.text, None
    if is_blank(node):
        return 'branch', ('case', '_')
    if not is_call(node) or not is_name(node.items[0]):
        return None
    head, rest = node.items[0].text, node.items[1:]
    if head in SIDES and not rest:
        return 'branch', ('if', SIDES[head])
    if head == 'key':
        return ('key', literal_key(rest[0])) if len(rest) == 1 and (is_string(rest[0]) or is_number(rest[0])) else None
    if written_name(head)[:1].isupper() and not literals_in(node):      # no pattern holds a number (MATCH-01)
        return 'branch', ('case', text_of(node) if rest else head)       # as case_of writes it (SWAP-21)
    whole = len(rest) == 1 and is_number(rest[0]) and number_of(rest[0])
    return ('name', head, whole) if is_int(whole) and whole > 0 else None


def literal_key(node):
    return string_of(node.text) if is_string(node) else number_of(node)


def segments(node):
    """The segments of a Stelle after the first, the name of an island or a defop; None where it is not written as one."""
    if not (isinstance(node, Seq) and node.open == '[' and node.items and is_name(node.items[0])):
        return None
    out = [segment(n) for n in node.items[1:]]
    return None if None in out else out


def meant(found, segments):
    """Of these (labels, binding, name, what), in the order of the rewritten text, those that the segments mean."""
    labels, words = tuple(s[1] for s in segments if s[0] == 'branch'), [s[1:] for s in segments if s[0] == 'name']
    if [s[0] for s in segments] != ['name'] * (len(words) - 1) + ['branch'] * len(labels) + ['name'] or any(number for word, number in words[:-1]):
        return []
    hits = [what for around, bound, name, what in found if as_written(around) == labels
            and [written_name(n) for n in (bound, name) if n] == [written_name(word) for word, number in words]]
    number = words[-1][1]
    return hits if number is None else hits[number - 1:number]


def as_written(labels):
    """The branches to a spot, their cases as the program writes them (written_name)."""
    return tuple((kind, written_name(label) if kind == 'case' else label) for kind, label in labels)


def bound_in(body, way):
    """Each name bound in a body, with its Stelle and what a hint names by it."""
    own = [b for d, b in body.side.facts.notes.get('defops', [])]
    order = {s: i for i, s in enumerate([body.element] + body.spots)}            # first the names of an element
    for s, b in sorted(body.binders, key=lambda binder: order[binder[0]]):
        if any(b is o for o in own):                     # the name of a defop is bound around it, not in its body
            continue
        labels, bound, _ = stelle(s.labels, s.bound, b.name)
        yield labels, bound, b.name, Named(way, (() if s is body.element else s.node.path, b.name), bound_value(s.node, b.name), bound=b)


def nodes_of(body):
    """Each call and each form in a body, with its Stelle: its head stands for its name."""
    operators = defops_at(body.side.facts)
    for s in body.spots:
        head = head_of(s.node) or s.node.path in operators and s.node.text
        head = 'if' if head == 'when' else head          # the if that stands for it (REWRITE-02)
        if head and head != 'defop' and not any(hidden_in(outer, inner) for outer, inner in zip(s.around, s.around[1:] + (s,))):
            yield s.labels, s.bound and (s.bound[1] or s.bound[2]), head, s


def hidden_in(outer, inner):
    """Is the inner spot the pattern of a branch or a part of a defop before its body? In them stand no calls to name."""
    if outer.role == 'branch' and outer.labels[-1][0] == 'case':
        return inner.node is outer.node.items[0]
    return head_of(outer.node) == 'defop' and not any(inner.node is n for n in defop_parts(outer.node)[3])


def stands_for(segments, body, way=()):
    """What the segments name from this body on: a binding, else a call or a form, with a number the other way round; else
    a branch, else what lies behind a call."""
    nodes = list(nodes_of(body))
    found = [meant(bound_in(body, way), segments), [Named(way, node=s.node) for s in meant(nodes, segments)], branches(segments, body, way)]
    if segments[-1][0] == 'name' and segments[-1][2]:    # it counts the bindings only where no call and no form has this head
        found = [found[1]] if meant(nodes, segments[:-1] + [('name', segments[-1][1], None)]) else [found[0]]
    if any(found):
        return next(hits for hits in found if hits)
    return [hit for i in range(1, len(segments)) for s in meant(nodes, segments[:i]) for hit in behind_call(s.node, segments[i:], body.side, way)]


def branches(segments, body, way):
    """The branch the segments name where the last one is a branch."""
    labels, words = tuple(s[1] for s in segments if s[0] == 'branch'), [s[1] for s in segments if s[0] == 'name']
    if [s[0] for s in segments] != ['name'] * len(words) + ['branch'] * len(labels) or not labels:
        return []
    return [Named(way, node=s.node, branch=True) for s in body.spots if s.role == 'branch'
            and as_written(s.labels) == labels and words == ([written_name(s.bound[1] or s.bound[2])] if s.bound else [])]


def behind_call(node, segments, side, way):
    """What the segments name in the body of a call of a defop or in the elements of a for-each (SWAP-42)."""
    if node.path in defops_at(side.facts):
        return stands_for(segments, Body(side, [defop_of(side, node)]), way + ((node.path, AT),))
    if head_of(node) in APART and head_of(node) != 'for-each':
        raise Unspecified('hints', f'eine Stelle in dem Ablauf in Zeile {node.line}')
    if head_of(node) != 'for-each':
        return []
    one = segments[0][0] == 'key'
    segments, key = segments[one:], (EACH, segments[0][1], 0) if one else None
    return stands_for(segments, Body(side, each_parts(node)[2], element=node), way + ((node.path, key),)) if segments else []


def begins(node, side):
    """Where a Stelle can begin: ('island' or 'defop', its name, the roots of its body)."""
    name = node.items[0].text
    islands = [('island', name, body_of(side.trees, name))] if name == 'main' or name in island_heads(side.trees) else []
    return islands + [('defop', d.items[1].text, [side.nodes[d.path]]) for d, b in side.facts.notes.get('defops', []) if written_name(d.items[1].text) == name]


def written_hints(trees):
    """Each Moved of a version (SWAP-35)."""
    return [t for t in trees if is_call(t) and t.items[0].text == 'Moved']


def hints_of(a, b):
    """The hints that version B brings, and of each that says nothing the Moved and why (SWAP-44, SWAP-45)."""
    out, wrong, old = Hints(kin=kin_of(a, b)), [], [text_of(t) for t in written_hints(a.trees)]
    for t in written_hints(b.trees):
        if text_of(t) not in old:
            why = add_hint(t, a, b, out)
            wrong += [(t, why)] if why else []
    for moves in out.moves.values():                     # what lies in another is looked at first (SWAP-37)
        moves.sort(key=lambda m: (-len(m.old.way), len(list(inside(m.old.node)) if m.old.node else []), not m.old.call()))
    return out, wrong


def add_hint(t, a, b, out):
    """Put this Moved into the hints, or say why it cannot be."""
    if any(is_name(n) and '/' in n.text.strip('/') for n in inside(t)):
        raise Unspecified('hints', f'ein Operator in der Schreibweise mit Modul in Zeile {t.line}')
    starts, found = [], []
    for node, side in zip(t.items[1:], (a, b)):
        rest = segments(node)
        hits = [(start, hit) for start in begins(node, side) for hit in (stands_for(rest, Body(side, start[2])) if rest else [None])]
        if len(hits) != 1:
            return f'{text_of(node)} nennt in der {"alten" if side is a else "neuen"} Fassung {"mehreres" if hits else "nichts"}'
        starts, found = starts + [hits[0][0]], found + [hits[0][1]]
    (kind, x, _), (other, y, _), old, new = *starts, *found
    if kind != other or (old is None) != (new is None) or old and [k for _, k in old.way].count(None) != [k for _, k in new.way].count(None):
        return 'die beiden Stellen nennen nicht dieselbe Art von Ort'
    if kind == 'island' and (x != y or old is None):
        raise Unspecified('hints', f'der Zuordnungshinweis in Zeile {t.line} nennt eine ganze Island oder zwei verschiedene')
    if old is None:
        if x in out.same or y in out.same.values():
            return 'ein Zuordnungshinweis davor nennt schon einen der beiden'
        out.same[x] = y
    else:
        if any(same_named(m.old, p, old, x, a) or same_named(m.new, q, new, y, b) for (p, q), ms in out.moves.items() for m in ms):
            return 'ein Zuordnungshinweis davor nennt schon eine der beiden Stellen'
        out.moves.setdefault((x, y), []).append(Move(old, new))


def same_named(n, x, m, y, side):
    """Do two hints name the same in some instance or element of a version, the one from the body x on, the other from y on?"""
    if len(n.way) < len(m.way):
        n, x, m, y = m, y, n, x
    cut = len(n.way) - len(m.way)
    if cut:                                              # the shorter way must begin in the defop that the longer one goes through
        at, key = n.way[cut - 1]
        x = defops_at(side.facts)[at].items[1].text if key == AT else None
    return x == y and all(at == there and (None in (key, step) or key == step) for (at, key), (there, step) in zip(n.way[cut:], m.way)) and (
        (n.cell, n.branch, n.node and n.node.path) == (m.cell, m.branch, m.node and m.node.path))
```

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


def methods(side):
    """The methods of the instances, by interface, type and name; none holds state (IFACE-03)."""
    return {(*key, m.items[0].text): side.nodes[m.path] for key, inst in instances_in(tuple(side.trees))[1].items() for m in inst.items[3:]}


INSIDE = []               # functions(place, pair) -> the pair of bodies in a form in APART that a written place lies in: None where it lies in none, False where the swap finds none for it (chapter 91)


def first_step(place):
    """Where in a place the first instance or element stands; None where there is none."""
    return next((i for i, s in enumerate(place) if s == AT or isinstance(s, tuple)), None)


def frame(place, p, name=None):
    """The pair of bodies the last part of a place lies in, the place in B before that part, and that part as it is
    written; None where the swap finds no instance on the way. Where a hint names the cell itself, there is no pair, and
    the last part is that cell in B (SWAP-36)."""
    for move in p.hints.here:
        there = by_hint(move, place, name, p)
        if there is not None:
            return there or None
    cut = first_step(place)
    for find in INSIDE:
        inner = find(place[:cut], p)                     # up to the first instance or element; without one, the whole place
        if inner is not None:
            return frame(place, inner, name) if inner else None
    if cut is None:
        return p, (), place
    for key, method in methods(p.a).items():
        if place[cut:][:len(method.path) + 1] == (AT,) + method.path:      # in the same method of B, at the call that B has for this one
            at, other = p.old.at.get(place[:cut]), methods(p.b).get(key)
            call = at and partner(at, None, p)
            f = call and other and frame(place[cut + 1:], Pair(p.a, p.b, [method], [other]), name)
            return f and (f[0], call.node.path + (AT,) + f[1], f[2])
    there = p.once(instances, lambda: instances(p)).get(place[:cut])
    if there is None:
        return None
    here = p.a.nodes[place[:cut]]
    if (head_of(there) == 'for-each') != isinstance(place[cut], tuple):
        return None                                      # an element finds no body of an operator, nor the reverse
    inner = p.once((here.path, place[cut]), lambda: pair_inside(p, here, there, place[cut]))
    step = tuple(AT if s == AT else s for s in place[cut:cut + 1 + isinstance(place[cut], tuple)])     # not that of A, which knows the call in A (way_to)
    f = frame(place[cut + len(step):], inner, name)
    return f and (f[0], there.path + step + f[1], f[2])


def pair_inside(p, here, there, step):
    """The bodies of an instance of A and of the one of B that is it: of an element by its key and rank (SWAP-07, EACH-29), or
    of a call."""
    if isinstance(step, tuple):
        hints = p.hints.behind(((here.path, step),), ((there.path, step),))
        return Pair(p.a, p.b, each_parts(here)[2], each_parts(there)[2], ea=here, eb=there, hints=hints)
    da, db = defop_of(p.a, here), defop_of(p.b, there)
    hints = p.hints.behind(((here.path, AT),), ((there.path, AT),), p.hints.moves.get((da.items[1].text, db.items[1].text), []))
    return Pair(p.a, p.b, [da], [db], hints=hints)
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
def moved(cell, top, state):
    """The cell in B that takes over a cell of A in an island, with a type that fits; None where B has none."""
    there = follows(cell, top)
    return there if there and takes_over(cell, there, top, state) else None


def takes_over(cell, there, top, state):
    """Does this cell of B take over the value? One on the GPU begins anew where its type changes (SWAP-63) or its pool comes to
    the CPU (SWAP-65); for any other a change of its type stops the model."""
    if not on_gpu(cell, state, top.a):
        type_stays(top, cell, there)
        return True
    own = of_cell(cell, top.a)
    whole = there if cell == own else follows(own, top)
    return bool(whole) and fits_there(own, whole, state, top)


def follows(cell, top):
    """The cell in B that a cell of A in an island is, whatever its type; None where B has none."""
    return next(iter(takers(cell, top)), None)


def takers(cell, top):
    """The cells in B that take over the value of a cell of A in an island: the one that it is and, where what a hint names
    stands in it and gives its value, each other of B of which that is so (SWAP-51)."""
    around, there = holds_value(cell, top)
    there = {c: v for c, v in there.items() if c[1] is None or keeps_value(c, top.b)}
    named = [c for c in there if c[1] == cell[1]]
    own = None if around else own_place(cell, top)
    return named + [c for c in there if there[c] and c not in named] if around else [own] if own else named


def own_place(cell, top, wire=False):
    """The cell in B that a cell of A finds by itself, by its place or because a hint names it. For a wire, cell is any name
    that A binds, and what is found the name in B, whether or not a prev reads them (SWAP-56)."""
    place, name = cell
    f = frame(place, top, name)
    if f is None:
        return None
    p, before, last = f
    if p is None:                                        # a hint names it; that of an element lies before its body
        there = before + last[0] if last[0] else before[:-1], last[1]
        return there if wire or keeps_value(there, top.b) else None
    if isinstance(name, tuple) and name[0] == ENTRY:     # an every-when holds what the entries of its context were
        there = follows((name[1], None), top)
        if not there:
            return None
        name = (name[0], there[0])
    if not wire and not last and not keeps_value(cell, top.a):       # the context of the island or of an element
        return before, name
    here = p.old.at.get(last) if last else p.old.element
    there = here and (same_wire if wire else partner)(here, name, p)
    if not there:
        return None
    if holds(there.node) and ending(str(name)):
        name = holds(there.node)                         # as many hold-when and try as stand around it there (SWAP-53)
    before = before if last else before + (AT,)          # the body of an element lies behind it
    if there is p.new.element:
        return before[:-1], name
    return before + there.node.path, name


def place_of_value(place, side, seen=()):
    """What computes the value of the expression at this place of the run, as its place and None: a let gives that of its
    last expression, a call that of the body of its defop, a name that of its binding; where the binding has no expression,
    as an input, the place of the form that binds it, and the name. A defop whose value is its own call computes none: the
    place where that is seen."""
    node, body, seen = side.nodes[site((place, None))], place[:len(place) - len(written(place))], seen + (written(place),)
    if head_of(node) == 'let' and let_parts(node):
        there = let_parts(node)[2][-1].path
    elif is_call(node) and node.path in defops_at(side.facts):
        there = node.path + (AT,) + defop_parts(defop_of(side, node))[3][-1].path
    else:
        b = binding_at(node, side) if is_name(node) else None
        return computed_by(b, body + b.place, side, seen) if b and b.name == node.text else (place, None)
    return place_of_value(body + there, side, seen) if written(there) not in seen else (place, None)


def computed_by(b, place, side, seen=()):
    """The same of a binding whose form lies at this place of the run."""
    value = bound_value(side.nodes[b.place], b.name)
    if not value:
        return place, b.name
    return place_of_value(place_beside(place, value.path), side, seen) if value.path not in seen else (place_beside(place, value.path), None)


def values_kept(node, side):
    """The expressions whose value a form keeps, each with the name of its cell: of a let what it binds, of a prev without a
    name what it looks back at."""
    if head_of(node) == 'let' and let_parts(node):
        return [(n.text, v) for n, v in zip(*let_parts(node)[:2]) if not is_blank(n)]
    return [(None, node.items[1])] if head_of(node) == 'prev' and node.path not in named_prevs(side.facts) else []


def same_wire(s, name, p):
    """The spot of B that binds this name as this one of A does: the one of its Stelle or its name; of several the one that
    has the same number among them, where both versions have as many."""
    key = next((k for k, places in p.old.wires.items() if s.node.path in places and k[2] == name), None)
    if key is None:                                      # no name, such as the entry into a branch
        return None
    here, there = p.old.wires[key], p.new.wires.get(found(key, p.old.wires, p.new.wires), ())
    return p.new.at[there[here.index(s.node.path)]] if len(here) == len(there) else None


def bodies_around(place):
    """The places before the body of the run that holds this place and before each around it, from outside."""
    return [()] + [place[:i + 1] for i, step in enumerate(place) if step == AT]


def holding(place, side):
    """The cells that hold exactly the value of the expression at this place of the run, a binding of a let or a prev without
    a name, and of each whether the expression stands in it (SWAP-51)."""
    end = place_of_value(place, side)
    return {(body + at, name): lies_in(place, body + value.path) for body in bodies_around(end[0]) for at, node in side.nodes.items()
            for name, value in values_kept(node, side) if place_of_value(body + value.path, side) == end}


def holds_value(cell, top):
    """Does what a hint names stand in this cell of A and give its value, and the cells of B with the value of the same, each
    with whether what the hint names stands in it; of several hints those of whose this is so (SWAP-51)."""
    a, (place, name), node = top.a, cell, top.a.nodes.get(site(cell))
    hits = {}
    for value in [v for n, v in values_kept(node, a) if n == name] if node else ():
        whole = place[:len(place) - len(written(place))] + value.path
        end = place_of_value(whole, a)
        for body in bodies_around(end[0]):
            f = frame(body, top)
            for move in f[0].hints.here if f else ():
                on = along_way(move.old.way, end[0][len(body):]) if move.old.node and move.new.node else None
                at = on and end[0][:len(end[0]) - len(on[1])] + move.old.node.path
                if at and place_of_value(at, a) == end:
                    there = holding(f[1] + place_behind(move.new.way, on[0]) + move.new.node.path, top.b)
                    found = hits.setdefault(lies_in(at, whole), {})
                    found.update({c: v or found.get(c, False) for c, v in there.items()})
    around = True in hits
    return around, hits.get(around, {})


OF_BRANCH = [ENTRY, ENTRIES]


def of_branch(name):
    """Is this cell the bit of a branch, or does it hold what entered there (ENTER-08)?"""
    return name in OF_BRANCH or isinstance(name, tuple) and name[0] == ENTRY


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
        there = value and p.new.at.get(value.path)       # none where a hint names it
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

![[SWAP-57]]

![[NR-209]]

![[SWAP-66]]

![[NR-233]]

![[SWAP-13]]

![[SWAP-14]]

## Zustand auf der GPU

Ein Bild mit Rückkopplung, ein Pool auf der GPU und der Wert, auf den ein `readback` wartet, liegen auf der GPU. Für sie gelten dieselben Schritte wie für jede Zelle ([[SWAP-08]] bis [[SWAP-11]]), und dazu, was hier steht. Ihr Verlust braucht keine Bestätigung, solange kein `readback` ihren Wert in die Logik trägt. Findet ein solcher Wert über Stelle und Name keinen Platz, sucht der Swap ihn über seinen Ausdruck.

![[SWAP-58]]

![[SWAP-59]]

![[SWAP-60]]

![[SWAP-61]]

![[SWAP-62]]

![[SWAP-63]]

![[SWAP-64]]

![[SWAP-69]]

![[SWAP-65]]

## Der Swap

`swap` beginnt die neue Fassung zur Zeit des nächsten Ticks von `main`, mit den Nachrichten und den `Stored` des Laufs, und legt in jede Island jede Zelle mit Zustand, die es zuordnet. Die oberste Ebene jeder Island, die es behält und die schon gerechnet hat, ist ein zugeordneter Kontext ([[ENTER-13]]); eine Island, die ein Neustart frisch beginnt, tritt in ihrem ersten Tick ein ([[STORE-21]]). Für jedes `every-when`, dessen Körper sich ändert und der rein ist, schreibt es auf, dass der Körper einmal läuft, in jeder Instanz und jedem Element; ebenso für eines, dessen Körper seit einem früheren Swap darauf wartet ([[EVERY-16]]). Eine Nachricht, die schon gesendet ist, hat den Typ ihres Ports; ändert der Swap diesen Typ oder die Definition eines Records oder Enums, den er nennt, sagt E17, was gilt, und das Modell hält an (Kasten `shapes`); lässt ein Loch den Typ eines Ausgangs von `main` offen, sagt ihn der Wert der Nachricht. Was dabei keinen Platz findet, ist ein Verlust ([[SWAP-12]]), außer dem Bit eines Zweigs, eines Elements oder einer Island, in deren Form weder Zustand noch ein `(entered?)` steht ([[SWAP-34]]). Kommen als Eingang eines aufgelösten Aufrufs mehrere Zellen in Frage, nimmt es die, die zuletzt gerechnet wurde ([[SWAP-67]]); hat der Draht selbst eine, nimmt es sie. Wo ein Hinweis zwei Zellen zu einer macht, weil in der einen das Genannte steht und in der anderen derselbe Wert ([[SWAP-51]]), ist es gleich, welche. Mit einem Verlust ohne Bestätigung gibt es den alten Lauf zurück.

```python
def body_of(trees, name):
    """What an island computes: for main the expressions on the top level, for show nothing of the program, else the
    body of its defisland, after its name, where the cells of its inputs lie (61-ports)."""
    if name in ('main', 'show'):
        return expressions(trees) if name == 'main' else []
    return [island_heads(trees)[name].name, *island_heads(trees)[name].body]


def pair_for(a, b, name):
    """The bodies of an island in the two versions of a swap, with the hints of the new one."""
    hints = hints_of(a, b)[0]
    return Pair(a, b, body_of(a.trees, name), body_of(b.trees, name), hints=hints.behind((), (), hints.moves.get((name, name), [])))


def handed_on(facts):
    """The places whose value goes on without being called there: the end of each defop, fn and method, and each default."""
    defops = [node for node, own in facts.notes.get('defops', [])]
    forms = defops + [fn for fn, owner in facts.notes.get('fns', [])] + [m for find in METHOD_CALLS for call, methods in find(facts) for m in methods]
    return [f.items[-1].path for f in forms] + [p.items[3].path for d in defops for word, p in param_parts(defop_parts(d)[1])[1] if len(p.items) == 4]


def is_taken(path, facts):
    """Does a form of the library get what arrives at this place, which calls it if it is a function (EVERY-25)?"""
    return let_binding(path, facts) is None and value_place(path, facts) == path and path not in handed_on(facts)


def functions_at(p, side, seen=()):
    """The code of the function that the expression at this place of the run gives, or nothing where it gives none."""
    facts, q, node = side.facts, written(p), side.nodes[written(p)]
    here = beside_calls(p, side), told_apart(types_at(p, side.program), side.program)
    if here in seen or comes_again(p, side):
        return []
    at = lambda place: functions_at(place, side, (*seen, here))
    if is_call(node) and node.items[0].text == 'fn':
        return [p]
    if is_call(node) and node.items[0].text in ('let', 'do', '|>'):
        return at(place_beside(p, node.items[-1].path))
    if bound_expression(node, facts) is not None:
        return at(place_beside(p, bound_expression(node, facts).path))
    found = [p + (AT,) + defop.path for use, defop in bare_operator_names(facts) if use.path == q]
    found += [body for use, body in instances_taken(p, side.program) if use.path == q and not is_call(use)]
    for form, inside in run_there(p, side, at):                    # what the call gives
        found += at(inside + form.items[-1].path)
    for b in [u.binding for u in facts.uses if u.path == q and u.binding is not None]:
        outer = call_around(p, b.place)                            # what the call around it gives its parameter
        for form, inside in run_there(outer, side, at) if outer else ():
            found += [f for x, given in params_given(side.nodes[written(outer)], form, facts) if x is b
                      for f in at(place_beside(outer if lies_in(given.path, written(outer)) else inside, given.path))]
    return found


def run_there(p, side, at):
    """What the call at this place of the run runs: each defop, method or fn, with where its body lies in the run."""
    facts, q = side.facts, written(p)
    for call, head in facts.notes.get('calls', []):
        if call.path == q:
            form, name = meant_by(head, facts), uses_behind(head, facts)[-1]
            its = q if name is head else name.path                 # where the types of a method are known: at the call, or at its bare name
            forms = [side.nodes[written(b)] for use, b in instances_taken(place_beside(p, its), side.program) if use.path == its]
            if forms or form is not None and form.items[0].text == 'defop':
                return [(f, p + (AT,)) for f in forms or [form]]
            return [(side.nodes[written(f)], into_body(f, p)) for f in at(place_beside(p, head.path))]
    return []


def call_around(p, form):
    """The call through which this place of the run lies in the body of this defop, this method or this fn; nothing for main."""
    around = p[:len(p) - len(written(p))]
    if around and isinstance(around[-1], Called):
        return around[-1].caller if written(around[-1].function) == form else call_around(around[-1].function, form)
    return around[:-1]


def beside_calls(p, side):
    """The written place, and the calls on the way to it that hand on a function: what a call gives its parameter, another
    may give otherwise."""
    around = p[:len(p) - len(written(p))]
    ways = [around[-1].function, around[-1].caller] if around and isinstance(around[-1], Called) else [around[:-1]]
    return written(p), *(beside_calls(way, side) for way in ways if way and (written(way) in handing_on(side.facts) or way is not ways[-1]))


def comes_again(p, side):
    """Does the way to this place lead so often through one defop or method that hands on functions to itself that they
    came to each of its parameters before? A round brings one from one parameter to another, or a new one to the first."""
    hands, calls = handing_on(side.facts), [i for i, step in enumerate(p) if step == AT and written(p[:i]) in handing_on(side.facts)]
    into = [next(f.path for f in operators_written(side.facts) if lies_in(p[i + 1:], f.path)) for i in calls]
    return any(into[:k].count(form) > hands.count(written(p[:i])) for k, (i, form) in enumerate(zip(calls, into)))


def handing_on(facts):
    """The places of the calls that have a function among their arguments, once for each that is one."""
    if 'handing-on' not in facts.notes:
        facts.notes['handing-on'] = [call.path for call, head in facts.notes.get('calls', []) for e in call.items[1:] if is_function(final_type(e, typing(facts)))]
    return facts.notes['handing-on']


def params_given(call, form, facts):
    """Each parameter of the defop, the method or the fn with what the call gives it, or with its default."""
    params = [b for b in facts.bindings if b.place == form.path and b.index is not None]
    if form.items[0].text != 'defop':
        return [(b, call.items[1 + b.index]) for b in params]
    given = {p.items[0].text: p.items[3] for word, p in param_parts(defop_parts(form)[1])[1] if len(p.items) == 4} | dict(passed(call, form))
    return [(b, given[b.name]) for b in params if b.name in given]


def code_at(places, side, read=lambda node, body: node):
    """The code that computes at these places of the run: what stands there and the bodies of each defop, fn and method that
    it calls by name, also through those (EVERY-20) and through what it hands them to (EVERY-25); of a method that of the
    instance the call takes (IFACE-11). `read` gives each text as the swap reads it in its body of the run (SWAP-46)."""
    facts = side.facts

    def calls(p):
        fns = [fn.path for fn, owner in facts.notes.get('fns', []) if fn.path != written(p) and lies_in(fn.path, written(p))]
        here = [place_beside(p, q) for q in side.nodes if lies_in(q, written(p)) and not any(q != f and lies_in(q, f) for f in fns)]
        runs = [(side.nodes[written(q)], run_there(q, side, lambda place: functions_at(place, side))) for q in here]
        known = [part.path for call, forms in runs if forms for part in call.items]       # what stands there, the body it runs calls
        found = ([(call.path, inside + form.path) for call, forms in runs for form, inside in forms]
                 + [(written(q), f) for q in here if written(q) not in known and is_taken(written(q), facts)
                    for f in functions_at(q, side)]
                 + [(use.path, place) for use, place in instances_taken(p, side.program) if is_call(use) and place_beside(p, use.path) in here])
        return [(call, place) for call, place in found if not comes_again(place, side)]
    return Code(places, lambda p: as_code(read(side.nodes[written(p)], place_beside(p, ()))), calls, side.program, lambda p: beside_calls(p, side))


def changed(cell, there, p):
    """Does the swap change the code of the body of an every-when, the cells of which these are: itself, its literals or
    what it calls?"""
    def body(cell, side):
        path = tuple(k for k in cell[0] if not isinstance(k, tuple))
        return code_at([place_beside(path, n.path) for n in every_when_parts(side.nodes[site(cell)])[1]], side, p.reads(side))
    return body(cell, p.a) != body(there, p.b)


def pair_around(cell, top):
    """The pair of bodies in which a cell of a form lies."""
    found = frame(cell[0], top)
    return found[0] if found else top


def names_by_hints(p, side, hints):
    """The name that the swap gives a name of this version where it compares texts of the two bodies, by the place where it
    is written and the body of the run it lies in, seen from the one of these hints (SWAP-46); None where it stays as it is
    written. The hints of a body have numbers, the same in both versions."""
    old, defops, known = side is p.a, defops_at(side.facts), {}
    if not (hints.same or hints.kin[0] or hints.near or hints.moves):
        return lambda path, body: None
    others = names_without_hints(p, p.b if old else p.a, hints)
    uses = {u.path: u.binding for u in side.facts.uses if u.binding} | {where_bound(b, side): b for b in side.facts.bindings}

    def numbers(b, body, moves):
        """Of the hints that begin in the body from which on this one is seen: the numbers of those that name the binding, or
        else of those whose value it has."""
        named = known.setdefault(id(moves), numbered(moves, p, side))
        return [n for x, value, n in named if x.bound is b and x.body() == body] or [
            n for x, value, n in named if value == computed_by(b, body + b.place, side)] * (b.name not in others.get(home_of(b, p, side), ()))

    def name_at(path, body):
        b = uses.get(path)
        if b is None or any(b is x for d, x in side.facts.notes.get('defops', [])):
            called = b and hints.called(b.name, not old)
            return f'({called})' if called else None
        begins = [((), '', hints.near)]                # where hints begin: in this body, or in the defop of a call on the way
        for i in [i for i, step in enumerate(body) if step == AT and written(body[:i]) in defops]:
            name = defops[written(body[:i])].items[1].text
            begins += [(body[:i + 1], names, moves) for names, moves in hints.moves.items() if names[not old] == name]
        for way, names, moves in begins:
            for n in numbers(b, body[len(way):], moves):
                return f'({n} {names})'
        return None
    return name_at


def numbered(moves, p, side):
    """What each of these hints names in this version, the value of that, and the number of the hint. Hints that name what
    has the same value in one of the two versions have the same number."""
    number = list(range(len(moves)))
    for version in (p.a, p.b):
        values = [x and x.value(version) for x in [m.old if version is p.a else m.new for m in moves]]
        for i, j in itertools.combinations(range(len(moves)), 2):
            if values[i] and values[i] == values[j]:
                number = [number[i] if n == number[j] else n for n in number]
    return [(x, x.value(side), n) for x, n in zip([m.old if side is p.a else m.new for m in moves], number) if x]


def home_of(b, p, side):
    """The island or the defop in which a name is bound, a defop by its name in B; None for main."""
    form = side.nodes.get(b.place[:1])
    name = form.items[1].text if head_of(form) in ('defop', 'defisland') else None
    return p.hints.called(name, side is p.b) or name


def names_without_hints(p, side, hints):
    """The names of this version that no hint names, by the island or the defop in which they are bound."""
    named = [m.old if side is p.a else m.new for m in hints.near + [m for moves in hints.moves.values() for m in moves]]
    out = {}
    for b in side.facts.bindings:
        if not any(x and x.bound is b for x in named):
            out.setdefault(home_of(b, p, side), set()).add(b.name)
    return out


def where_bound(b, side):
    """The place of the name itself in the form that binds it."""
    form = side.nodes[b.place]
    if bound_by_let(b, side.facts):
        return let_parts(form)[0][b.index].path
    if any(b is x for d, x in side.facts.notes.get('defops', [])):
        return form.path + (1,)
    return next((n.path for n in inside(form) if isinstance(n, Atom) and n.text == b.name and n.path != form.path + (1,)), None)


def named_as(node, name_at):
    """The node with the name that name_at gives at each place, None for its own; what follows a point stays."""
    if isinstance(node, Seq):
        return Seq(node.open, tuple(named_as(n, name_at) for n in node.items), node.line, node.path)
    name = name_at(node.path)
    return Atom('.'.join([name] + node.text.split('.')[1:]), node.line, node.path) if name else node


def pure_body(node, side):
    """Has the body of the every-when neither state nor an effect?"""
    places = state_places(side.facts) + effect_places(side.facts)
    return not any(found_in(n, places, side.facts) for n in every_when_parts(node)[1])


def port_types(trees):
    """The type of each port that an island, main or show sends to, by its sender: each output of an island and each
    input without :from, as its head writes it, and each output of main and each Control, as the typing gives it
    (PORT-34, SRC-25, SRC-29), with ? for what a hole leaves open in it, and for a Control without a :default that
    nobody reads."""
    types = types_of(trees)
    out = {('main', name): text_of(e.type) for name, e in main_outputs(trees, types).items()}
    for name, head in island_heads(trees).items():
        out.update({(name, e.name.text): text_of(e.type) for e in entries(head, ':out')})
        out.update({('show', (name, e.name.text)): text_of(e.type) for e in entries(head, ':in') if e.get(':from') is None})
    out.update({('show', t.items[1].text): types.get(t.path, '?') for t in trees if head_of(t) == 'Control'})
    return out


def sent_typed(s, trees):
    """A message keeps the type of its port: where the swap changes that type, or the definition of a record or an
    enum it names (STORE-14), E17 decides (box shapes). Where a hole leaves the type of an output of main open, each
    message says its own; where nobody reads the output, it does no harm."""
    old = s.islands.trees
    before, after, read = port_types(old), port_types(trees), {n.text for n in read_of_main(trees)}
    for (sender, port), letters in s.islands.letters.items():
        k = (sender, port)
        if not letters or k not in before or k not in after:
            continue
        was, now = before[k], after[k]
        if sender != 'main' or ANY.name not in words_in(f'{was} {now}'):
            same = was == now and named_definitions(old, was) == named_definitions(trees, was)
            said = f'hat den Typ {was}, der Port in der neuen Fassung einen anderen'
            if same and sender == 'main' and port in read:
                same = all(has_type(letter.value, now, trees) is not False for letter in letters)
                said = f'ist älter als der Typ des Ports und hat ihn nicht: {now}'
        elif port in read and ANY.name in words_in(was) and port not in {n.text for n in read_of_main(old)}:
            same, said = False, 'kommt von einem Ausgang, den niemand las und dessen Typ ein Loch offen ließ'
        else:
            same = port not in read or all(fits_main(typ, port, old, trees) for typ in types_in(letters, trees))
            said = f'passt nicht zur neuen Fassung, oder das Modell kennt ihren Typ nicht; der Port hat dort den Typ {now}'
        if not same:
            raise Unspecified('shapes', f'eine Nachricht an {port} {said}')


def types_in(letters, trees):
    """The types of these messages, each once; None for one the model does not know."""
    types = [type_of_value(letter.value, trees) for letter in letters]
    return {typ and show_type(typ): typ for typ in types}.values()


def fits_main(typ, port, old, trees):
    """May a message of this type wait at this output of main in the new version? It fits what main sends there and its
    readers name (open_outputs in 61-ports); the checker says of the program with this type what it says without; and the
    definitions it names stay."""
    if typ is None or named_definitions(old, show_type(typ)) != named_definitions(trees, show_type(typ)):
        return False
    facts, found = said_by_rules(trees)
    t = typing(facts)
    with_it, found_then = said_by_rules(trees, notes={'given-types': {('main', port): whole(typ, t)}})
    return (fits(typ, facts.notes['main-port-types'][port], t.trail) and not differs(t, typing(with_it))
            and {(f.code, f.line) for f in found} == {(f.code, f.line) for f in found_then} and set(with_it.undetermined) <= set(facts.undetermined))


SWAPPED = []              # functions(session before, session after) told of a swap that is done (86-devices)
UNDONE = []               # functions({cell of A: the cell of B that takes it over, or None}, pair, the cells of A, the cells of B so
                          # far), told what the swap found: they take back what is lost with another cell and add what B needs beside it (chapter 91)


def words(form):
    """The words of a form, each up to its first point."""
    return [n.text.partition('.')[0] for n in inside(form) if isinstance(n, Atom)]


def names_given(form):
    """The names a definition gives: its own, those of the cases of an enum and of the methods of an interface."""
    return [form.items[1].text] + [c.items[0].text for c in form.items[2:] if is_call(c) and form.items[0].text != 'defop']


def same_code(old, new, among):
    """Those of these pairs of definitions of two versions that have the same code: the same text without the marks of the
    modules, in which each name means the same, by itself or by such a pair (ADR-0074, P15). old, new: the name in the program
    -> the definition."""
    text = [{name: written_name(as_code(form)) for name, form in forms.items()} for forms in (old, new)]
    pairs, before = [(x, y) for x, y in among if text[0][x] == text[1][y]], None
    while pairs != before:
        before, same = pairs, {names for x, y in pairs for names in zip(names_given(old[x]), names_given(new[y]))}
        pairs = [(x, y) for x, y in pairs if all(v == w or (v, w) in same for v, w in zip(words(old[x]), words(new[y])))]
    return pairs


def kin_of(a, b):
    """What the defops of A that wandered are called, those that B has in another module and not as they were, and the ones
    of B they can be: those of the same code have one name."""
    old, new = ({d.items[1].text: side.nodes[d.path] for d, own in side.facts.notes.get('defops', [])} for side in (a, b))
    same = same_code(old, new, [(x, y) for x in old for y in new])
    pairs = [(x, y) for x, y in same if (x, x) not in same]
    called = {x: min(y for z, y in pairs if z == x) for x, _ in pairs}
    return called, {y: min(called[x] for x, z in pairs if z == y) for _, y in pairs}


def renamed_words(trees, names):
    """The program with other names for these words."""
    def over(node):
        if isinstance(node, Atom):
            first, dot, rest = node.text.partition('.')
            return type(node)(names.get(first, first) + dot + rest, node.line, node.path)
        return Seq(node.open, tuple(map(over, node.items)), node.line, node.path)
    return written_anew(trees, tuple(map(over, trees)))


def typed_as_before(trees, s):
    """The new version with the names that the values of the session carry for its types and interfaces: one that is in both
    versions, or that wandered, keeps its name, and no other gets it. And these names, by the one in the text."""
    def types(trees):
        return {t.items[1].text: t for t in trees if is_call(t) and t.items[0].text in ('defrecord', 'defenum', 'definterface')}

    def free(name, used):
        while name in used:
            name = name[:-1] + "'}"
        return name
    used = [*s.types.values()]
    names = {name: s.types.get(name) or free(name, used) for t in types(trees).values() for name in names_given(t)}
    old, new, chosen = types(s.islands.trees), types(renamed_words(trees, names)), {}
    same = same_code(old, new, [(x, y) for x in old for y in new])
    pairs = [(x, y) for x, y in same if (x, x) not in same and (y, y) not in same]
    for x, y in pairs:
        if sum(x == v for v, _ in pairs) > 1 < sum(y == w for _, w in pairs):
            raise Unspecified('shapes', f'welcher von mehreren gleichen Typen {written_name(x)} der in Zeile {old[x].line} ist')
        if y not in chosen and x not in chosen.values():
            chosen[y] = x
    kept = {n: m for x, y in same_code(old, new, [(x, y) for y, x in chosen.items()]) for n, m in zip(names_given(new[y]), names_given(old[x]))}
    names = {name: kept.get(now) or (free(now, used + [*kept.values()]) if now in kept.values() else now) for name, now in names.items()}
    return renamed_words(trees, names), {name: now for name, now in names.items() if name != now}


def swap(s, trees, confirm):
    """The swap to the program after the tick of main that the line names. Where the text does not show whether a pool lies on
    the GPU, it goes through it for both, and stops where that makes a difference (box pool-domains)."""
    trees, names = typed_as_before(trees, s)
    UNSAID[:] = [False]
    new = version_after(s, trees, confirm)
    if len(UNSAID) > 1:
        line, UNSAID[:] = UNSAID[1], [True]
        other = version_after(s, trees, confirm)
        if (new and new.cells) != (other and other.cells):
            raise Unspecified('pool-domains', f'der Pool in Zeile {line} kann auf der CPU oder der GPU liegen')
    if new is None:
        return s
    new.types = names
    for told in SWAPPED:
        told(s, new)
    return new


def version_after(s, trees, confirm):
    """The session with the program as its new version; None where it loses something without a confirmation (SWAP-34)."""
    a, b, heads = side_of(s.islands.trees), side_of(trees), s.islands.heads
    sent_typed(s, trees)
    now = DISPLAY.begins(s.done['main'])
    new = begin(trees, s.islands.kept, now)
    new.size = s.size
    gone = {port for port, typ in port_types(s.islands.trees).items() if not typ.startswith('(Events')} - port_types(trees).keys()
    new.islands.letters, new.islands.went = [{port: v for port, v in held.items() if port not in gone}
                                             for held in (s.islands.letters, s.islands.went)]
    new.islands.saves = s.islands.saves
    new.islands.earlier = {n: (turn_of(s.islands, n, k, None), new.done[n], now) for n, k in s.done.items() if n in new.done}
    lost, sized, bare = False, [], Run({}, {}, size=s.size)
    for name, cells in s.cells.items():
        state = {c: v for c, v in cells.items() if not computed_anew(c, a) and not without_state(c, a)}
        if name not in new.cells:                        # an island by its name (SWAP-03)
            lost = lost or any(is_loss(c, a, name) for c in state)          # no island but main has state on the GPU here (67-rasters)
            continue
        top, light = pair_for(a, b, name), transient(state, a, name)
        if name in s.ran:                                # its top level ran: a context the swap finds, no entry (ENTER-13)
            new.cells[name][(TOP, ENTRY)] = True
        cells_of_b, hinted = {cell: moved(cell, top, state) for cell in state}, [cell for cell in state if any(holds_value(cell, top))]
        held = {there for cell in hinted for there in takers(cell, top)}
        cells_of_b.update({cell: None for cell, there in cells_of_b.items() if there in held and cell not in hinted})     # a hint goes first (SWAP-36)
        for undo in UNDONE:
            undo(cells_of_b, top, state, new.cells[name])
        taken = {there for there in cells_of_b.values() if there} | held
        cells_of_b.update(by_content([cell for cell, there in cells_of_b.items() if cell in light and not there and cell not in hinted], taken, state, top, name))
        more = [(cell, there) for cell in hinted for there in takers(cell, top) if takes_over(cell, there, top, state)]
        inputs = handed_over(state, top)
        when = s.islands.computed.get(name, {})
        pairs = {there: cell for cell, there in sorted(more + inputs, key=lambda pair: when[pair[0]])}      # the value computed last (SWAP-67)
        pairs.update({there: cell for cell, there in cells_of_b.items() if there})
        new.islands.computed[name] = {there: when[cell] for there, cell in pairs.items() if cell in when}
        lost = lost or any(is_loss(cell, a, name) for cell in {c for c, there in cells_of_b.items() if not there} - {c for c, there in inputs} - light)
        for there, cell in pairs.items():
            here, now, value = a.nodes.get(site(cell)), b.nodes.get(site(there)), state[cell]    # no nodes at the bit of the top level
            waits = cell[0] in s.islands.forced.get(name, ())                # its body has not run since an earlier swap
            if cell[1] is None and head_of(here) == 'every-when' and (waits or changed(cell, there, pair_around(cell, top))) and pure_body(now, b):
                new.islands.forced.setdefault(name, set()).add(there[0])        # its value is computed anew
            else:
                value, less = refitted(value, cell, there, top, name in heads and is_exact(heads[name]))
                lost = lost or less and cell not in light
            useless = out_of_reach(there, b) or looks_elsewhere(cell, there, pairs, top)
            lost = lost or cell not in light and (useless or misses_last(cell, there, top))
            if useless:
                continue
            value = new.cells[name][there] = GUARD['swapped'](there, value, new.islands.heads.get(name), trees)
            waits = sizes_before(value, cell, there, top, s.islands.resized.get(name, {}).get(cell, ()), bare)
            if waits:
                new.islands.resized.setdefault(name, {})[there] = waits
                sized += [(value, waits, cell, there, top)] * (cell not in light)
        side_by_side(new.cells[name], b)
    smaller = [] if lost or confirm else [found for changed in sized for found in gets_smaller(*changed, bare)]
    if smaller and True not in smaller:                  # none is surely lost, and of this one the model does not know it
        raise smaller[0]
    return new if confirm or not (lost or smaller) else None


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

Was `main` sendet, sagt der Typ des Ausgangs, auch an einem Leser mit `:read :all`, der kein `:init` hat ([[PORT-07]]). Bleibt er, wie er war, läuft die Island weiter:

```fuga clean value=0,0,1,1 effects=1->p,1->p,1->p,1->p ticks=4
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send 1 -> p)
(port a n)
;; === swap 2
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send 1 -> p)
(port a n)
```

Ändert ihn der Swap, läse die Island im Tick danach noch die 1 der alten Fassung, und das Modell hält an (Kasten `shapes`):

```fuga clean open=shapes ticks=4
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send 1 -> p)
(port a n)
;; === swap 2
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send true -> p)
(port a n)
```

Es zählt der Typ, nicht der Wert. Auch eine leere Liste, die in beiden Fassungen dieselbe ist, kommt nicht an, wenn sie erst eine von `Int` und dann eine von `Bool` ist:

```fuga clean open=shapes ticks=4
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send (if true [] [1]) -> p)
(port a n)
;; === swap 2
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send (if true [] [true]) -> p)
(port a n)
```

Lässt ein Loch ihn offen, sagt jede Nachricht, die noch wartet, ihren Typ durch ihren Wert. Passt er zu dem, was `main` jetzt sendet, zu dem, was die Leser nennen, und zu dem, was sie mit ihm tun, kommt sie an:

```fuga clean unfinished=6 value=0,0,1,1 ticks=4
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send 1 -> p)
(port a n)
;; === swap 2
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send _ -> p)
(port a n)
```

```fuga clean unfinished=6 open=shapes ticks=4
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send 1 -> p)
(port a n)
;; === swap 2
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send [_] -> p)
(port a n)
```

```fuga clean unfinished=7 open=shapes ticks=4
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send 1 -> p)
(port a n)
;; === swap 2
(defisland a :tick 60 :out [(n Int :init 0)]
  (send (fold 0 (port main p :read :all) (fn [s x] (if x 10 20))) -> n))
(send _ -> p)
(port a n)
```

Zu dem, was sie mit ihm tun, gehört auch, was erst eine Regel sagt, hier zu einer Liste im GPU-Körper ([[GPU-41]]), und ein Halt, den erst der Typ zeigt:

```fuga finding=W-KOSTEN-01@5 unfinished=4 open=shapes ticks=4
(send [1] -> p)
(count (port main p :read :all))
;; === swap 2
(send _ -> p)
(count (for-each [e (port main p :read :all)] (generate (vox 2 1 1) (fn [q] (count e)))))
```

```fuga finding=W-KOSTEN-01@10 unfinished=8 open=shapes ticks=4
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell (List Int) (hell [x] x))
(send [1] -> p)
(count (port main p :read :all))
;; === swap 2
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell (List Int) (hell [x] x))
(send _ -> p)
(count (for-each [x (port main p :read :all)]
  (let [xs (hell x) bild (generate (vox 2 1 1) (fn [q] (sum xs)))] 1)))
```

Ebenso, wo der Typ nur in einem Teil offen ist; hier sind die Elemente der Liste von Typ `Int`:

```fuga clean unfinished=7 value=0,0,1,1 ticks=4
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send [1] -> p)
(port a n)
;; === swap 2
(defisland a :tick 60 :out [(n Int :init 0)]
  (send (fold 0 (port main p :read :all) (fn [s x] (+ s (or-else (at x 0) 7)))) -> n))
(send [_] -> p)
(port a n)
```

```fuga clean unfinished=7 open=shapes ticks=4
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send [1] -> p)
(port a n)
;; === swap 2
(defisland a :tick 60 :out [(n Int :init 0)]
  (send (fold 0 (port main p :read :all) (fn [s x] (if (or-else (at x 0) true) 10 20))) -> n))
(send [_] -> p)
(port a n)
```

Auch das `:init` eines Lesers nennt einen Typ ([[PORT-34]]). Zu Listen von `Bool` passt `[1]` nicht, und eine leere Liste, die eine von `Int` war, auch nicht:

```fuga clean unfinished=6 open=shapes ticks=4
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send [1] -> p)
(port a n)
;; === swap 2
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :init [true])) -> n))
(send _ -> p)
(port a n)
```

```fuga clean unfinished=6 open=shapes ticks=4
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send (if true [] [1]) -> p)
(port a n)
;; === swap 2
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :init [true])) -> n))
(send _ -> p)
(port a n)
```

Was der Wert offen lässt, passt zu allem. Eine leere Liste sagt nicht, wovon sie eine ist, und zu `(Ok 1)` gehört jeder Typ eines Fehlers:

```fuga clean unfinished=7 value=0,0,1,0 ticks=4
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send (if true [] [1]) -> p)
(port a n)
;; === swap 2
(defisland a :tick 60 :out [(n Int :init 0)]
  (send (fold 0 (port main p :read :all) (fn [s x] (+ s (count x)))) -> n))
(send _ -> p)
(port a n)
```

```fuga clean unfinished=7 value=0,0,1,1 ticks=4
(defisland a :tick 60 :in [(p (Result Int) :from main :read :all)] :out [(n Int :init 0)]
  (send (count p) -> n))
(send (Ok 1) -> p)
(port a n)
;; === swap 2
(defisland a :tick 60 :in [(p (Result Int) :from main :read :all)] :out [(n Int :init 0)] (send (count p) -> n))
(send _ -> p)
(port a n)
```

Ebenso, wo der neue Leser nur den Wert hinter `Ok` nimmt und `main` dort ein Loch sendet:

```fuga clean unfinished=7 value=0,0,1,1 ticks=4
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send (Ok 1) -> p)
(port a n)
;; === swap 2
(defisland a :tick 60 :out [(n Int :init 0)]
  (send (fold 0 (port main p :read :all) (fn [s x] (match x ((Ok v) (+ s v)) ((Err e) s)))) -> n))
(send (Ok _) -> p)
(port a n)
```

Lässt ihn schon die alte Fassung offen, ist es dasselbe, auch wenn `main` bleibt, wie es ist:

```fuga clean unfinished=2,6 value=0,0,1,1 ticks=4
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send (if true 1 _) -> p)
(port a n)
;; === swap 2
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send (if true 1 _) -> p)
(port a n)
```

```fuga clean unfinished=2,7 open=shapes ticks=4
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send (if true 1 _) -> p)
(port a n)
;; === swap 2
(defisland a :tick 60 :out [(n Int :init 0)]
  (send (fold 0 (port main p :read :all) (fn [s x] (+ s (count x)))) -> n))
(send _ -> p)
(port a n)
```

Las ihn dort niemand, sagt nichts, ob die alten Nachrichten dem passen, der ihn jetzt liest ([[SWAP-11]]):

```fuga clean unfinished=1,5 open=shapes ticks=4
(send (if true 1 _) -> p)
0
;; === swap 2
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send _ -> p)
(port a n)
```

Was ein Leser nennt, ist der Typ seines `:init` oder der eines Eingangs im Kopf ([[PORT-42]]). Ein Loch als `:init` nennt keinen; dass zwei Leser Verschiedenes nennen, ist schon ohne den Swap ein Befund ([[PORT-34]]):

```fuga clean unfinished=2,7,8 value=0,0,1,1 ticks=4
(defisland a :tick 60 :out [(n Int :init 0)]
  (send (let [x (port main p :init 0) y (port main p :init _)] x) -> n))
(send 1 -> p)
(port a n)
;; === swap 2
(defisland a :tick 60 :out [(n Int :init 0)]
  (send (let [x (port main p :init 0) y (port main p :init _)] x) -> n))
(send _ -> p)
(port a n)
```

```fuga clean unfinished=6 value=0,0,1,1 ticks=4
(defisland a :tick 60 :in [(p Int :from main :read :all)] :out [(n Int :init 0)] (send (count p) -> n))
(send 1 -> p)
(port a n)
;; === swap 2
(defisland a :tick 60 :in [(p Int :from main :read :all)] :out [(n Int :init 0)] (send (count p) -> n))
(send _ -> p)
(port a n)
```

```fuga clean unfinished=6 open=shapes ticks=4
(defisland a :tick 60 :out [(n Int :init 0)] (send (port main p :init 0) -> n))
(send 1 -> p)
(port a n)
;; === swap 2
(defisland a :tick 60 :in [(p Bool :from main :read :all)] :out [(n Int :init 0)] (send (fold 0 p (fn [s x] (if x 10 20))) -> n))
(send _ -> p)
(port a n)
```

Eine Nachricht kann älter sein als der Typ ihres Ports. Hier schickt die erste Fassung eine 5, die zweite lässt den Typ offen, und die dritte und die vierte nennen `Float`, senden aber nichts:

```fuga clean unfinished=3 open=shapes ticks=6
(send 5 -> q)
;; === swap 2
(send _ -> q)
;; === swap 3
(when false (send 1.5 -> q))
;; === swap 4
(defisland w :tick 60 :out [(y Float :init 0.0)] (send (port main q :init 0.0) -> y))
(when false (send 1.5 -> q))
(port w y)
```

```fuga clean unfinished=3 value=(),(),_,(),5,5 effects=5->q,5->q,-,-,-,- ticks=6
(send 5 -> q)
;; === swap 2
(send _ -> q)
;; === swap 3
(when false (send 1 -> q))
;; === swap 4
(defisland w :tick 60 :out [(y Int :init 5)] (send (port main q :init 0) -> y))
(when false (send 1 -> q))
(port w y)
```

Auch der Wert einer Nachricht kann einen Record oder ein Enum des Programms nennen, dessen Definition der Swap ändert:

```fuga clean unfinished=8 value=0,0,1,1 ticks=4
(defenum Farbe (Rot) (Blau))
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send [(Rot)] -> p)
(port a n)
;; === swap 2
(defenum Farbe (Rot) (Blau))
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send [_] -> p)
(port a n)
```

```fuga clean unfinished=8 open=shapes ticks=4
(defenum Farbe (Rot) (Blau))
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send [(Rot)] -> p)
(port a n)
;; === swap 2
(defenum Farbe (Rot) (Blau) (Gelb))
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send [_] -> p)
(port a n)
```

Von welchem Typ manche Werte sind, weiß das Modell nicht, so bei einer `Id`; auch dort hält es an:

```fuga clean unfinished=6 open=shapes ticks=4
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send (id-of 1) -> p)
(port a n)
;; === swap 2
(defisland a :tick 60 :out [(n Int :init 0)] (send (count (port main p :read :all)) -> n))
(send _ -> p)
(port a n)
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

```python
@scanner('Moved')
def scan_moved(node, scope, owner, facts):
    facts.note('moved', node)
```

`Keep` und einen Zuordnungshinweis für eine ganze Island kennt das Modell nicht; es hält daran an (Kasten `hints`):

```python
@scanner('Keep')
def scan_hint(node, scope, owner, facts):
    unread(node, scope, facts, 'hints', f'ein Hinweis für den Swap in Zeile {node.line}')
```

```fuga clean open=hints
(let [a (+ (prev a 0) 1)
      k (Keep [main a])]
  a)
```

```fuga clean open=hints ticks=4
(defisland a :tick 60 :out [(p Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> p)))
(port a p)
;; === swap 2
(Moved [a] [b])
(defisland b :tick 60 :out [(p Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> p)))
(port b p)
```

Auch wo beide dieselbe Island nennen, und wo eine Zelle in eine andere Island wandert:

```fuga clean open=hints ticks=4
(defisland a :tick 60 :out [(p Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> p)))
(port a p)
;; === swap 2
(Moved [a] [a])
(defisland a :tick 60 :out [(p Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> p)))
(port a p)
```

```fuga clean open=hints ticks=4
(defisland a :tick 60 :out [(p Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> p)))
(port a p)
;; === swap 2
(Moved [a n] [main n])
(defisland a :tick 60 :out [(p Int :init 0)] (send 1 -> p))
(let [n (+ (prev n 0) 1)] (+ n (port a p)))
```

Ebenso an einer Stelle in einem Schritt eines Ablaufs, denn für das Segment „Schritt“ gibt N8 keine Schreibweise an:

```fuga clean open=hints ticks=4
(sequence
  (stay (let [n (+ (prev n 0) 1)] n) :for 0.1)
  (stay 7))
;; === swap 2
(Moved [main sequence n] [main sequence m])
(sequence
  (stay (let [m (+ (prev m 0) 1)] m) :for 0.1)
  (stay 7))
```

Ebenso an einem Operator in der Schreibweise mit Modul:

```fuga clean open=hints ticks=4
(module haupt)
(use fx :as f)
(let [a (f/glow 1.0)] a)
;; ---
(module fx)
(defop glow [(x Float)] -> Float (let [n (+ (prev n 0.0) x)] n))
;; === swap 2
(module haupt)
(use fx :as f)
(Moved [f/glow n] [f/glow m])
(let [a (f/glow 1.0)] a)
;; ---
(module fx)
(defop glow [(x Float)] -> Float (let [m (+ (prev m 0.0) x)] m))
```

Eine Zelle auf der GPU folgt denselben Schritten ([[SWAP-58]]), auch im Körper eines Elements; dass jedes Element eine eigene Textur hält, meldet der Prüfer ([[GPU-68]]):

```fuga finding=W-KOSTEN-01@2,W-KOSTEN-01@5 value=[2x1[1.0;1.0]],[2x1[2.0;2.0]],[2x1[30.0;30.0]],[2x1[40.0;40.0]] size=2x1
(for-each [x [1.0]]
  (let [s (+ (prev s (generate (rel 1.0) (fn [p] 0.0))) x)] s))
;; === swap 2
(for-each [x [1.0]]
  (let [s (+ (prev s (generate (rel 1.0) (fn [p] 0.0))) x)] (* 10.0 s)))
```

Ein `readback` blickt zurück wie ein `prev` ([[GPU-49]]), und was es liest, liegt auf der GPU. Der Swap lässt keinen Wert aus, der noch unterwegs ist:

```fuga clean value=0.0,0.0,1.0,20.0,30.0 size=2x1
(let [t (+ (prev t 0.0) 1.0)
      g (mean (generate (rel 1.0) (fn [p] t)) :else 0.0)]
  (readback g 0.0 :delay 2))
;; === swap 3
(let [t (+ (prev t 0.0) 1.0)
      g (mean (generate (rel 1.0) (fn [p] t)) :else 0.0)]
  (* 10.0 (readback g 0.0 :delay 2)))
```

Ein Name, den kein `prev` und kein `readback` liest, ist keine Zelle ([[SWAP-12]]), auch wenn sein Wert ein Raster ist, wie hier der eines Elements; jeder Tick rechnet es neu:

```fuga clean size=2x2 value=[2x2[1.0;1.0|1.0;1.0]],[2x2[1.0;1.0|1.0;1.0]],[2x2[2.0;2.0|2.0;2.0]]
(for-each [r [(generate (rel 1.0) (fn [p] 1.0))]] r)
;; === swap 2
(for-each [r [(generate (rel 1.0) (fn [p] 2.0))]] r)
```

Liest eine Island dieselben Events an zwei Stellen mit verschiedenem `:offset` und nach dem Swap ohne eines, hält das Modell am Kasten `offsets` an; ändert der Swap daran nichts, liest jede Stelle weiter, was ihr zusteht:

```fuga clean open=offsets ticks=5
(defisland s :tick 60 :out [(e (Events Int))] (send 1 -> e))
(defisland k :tick 480 :block 4 :out [(m Int :init 0)]
  (let [c (+ (prev c 0) (+ (count (port s e :offset 16)) (count (port s e :offset 0))))] (send c -> m)))
(port k m)
;; === swap 3
(defisland s :tick 60 :out [(e (Events Int))] (send 1 -> e))
(defisland k :tick 60 :out [(m Int :init 0)]
  (let [c (+ (prev c 0) (+ (count (port s e)) (count (port s e))))] (send c -> m)))
(port k m)
```

```fuga clean value=0,1,2,4,6,8
(defisland s :tick 60 :out [(e (Events Int))] (send 1 -> e))
(defisland k :tick 480 :block 4 :out [(m Int :init 0)]
  (let [c (+ (prev c 0) (+ (count (port s e :offset 16)) (count (port s e :offset 0))))] (send c -> m)))
(port k m)
;; === swap 3
(defisland s :tick 60 :out [(e (Events Int))] (send 1 -> e))
(defisland k :tick 480 :block 4 :out [(m Int :init 0)]
  (let [c (+ (prev c 0) (+ (count (port s e :offset 16)) (count (port s e :offset 0))))] (send c -> m)))
(port k m)
```

## Was ein Swap ändert

![[SWAP-15]]

![[SWAP-16]]

![[SWAP-17]]

![[SWAP-68]]

## Was das Modell weglässt

> [!missing] hints
> Zuordnungshinweise außer `Moved`: `Keep`, und `:was` und `:keep` an Definitionen und Bindungen (N7, N8, B2). Ein `Moved` für eine ganze Island oder zwischen zwei Islands, für Controls, Cues und einen Schritt eines Ablaufs, und eines, das einen Operator in der Schreibweise mit Modul nennt (Paket Module). Der Zuordnungshinweis, den der Editor mit dem Swap schickt, statt ihn in den Text zu schreiben (E16), der Plan, der Verluste vor dem Swap nennt, und die Bestätigung im Werkzeug. Das Modell kennt `Moved` im Text und `confirm` an der Trennzeile ([[ADR-0076]]); an den übrigen hält es an.

> [!missing] gpu-state
> Zustand auf der GPU über einen Neustart: „GPU-Zustand auf Wunsch“ (kern 4.2 Nr. 4), denn kein Text sagt, wie man ihn wünscht; eine Island außer `main` mit einem Wert auf der GPU kennt das Modell schon vorher nicht ([[67-rasters]]). Über einen Swap hält es an, wo es der Größe im Startwert nicht folgt, etwa durch eine Rechnung, und das Bild in der Zelle eine andere hat; bei einem festen Bild schon beim Swap, wenn dieser am Startwert etwas ändert, das Modell der Größe dort nicht folgt, auch im Startwert eines ganzen Records, oder erst der Tick sagt, ob `:reset` gilt, und kein `confirm` dabei steht; und bei Bildern in einer Liste, wenn der Swap an ihrem Startwert etwas ändert ([[SWAP-64]]); wo ein Bild nach seinem Inhalt in mehr oder weniger Schleifen stünde als vorher ([[SWAP-60]]); wo zwei `prev` dasselbe Bild mit verschieden großen Startwerten lesen und der Swap an einem davon etwas ändert ([[SWAP-64]]); wo ein `every-when` in einen Zweig kommt, der schon einmal eintrat, und sein Körper nach dem Eintritt fragt, denn das Modell hält nicht fest, ob der vor dem letzten Lauf des Körpers lag ([[SWAP-60]]); und wo erst der Tick sagt, ob ein Pool auf der GPU liegt ([[SWAP-65]]).

> [!missing] structure
> Welche Literale Struktur sind, wo der Weg zu einer Kapazität, einer Obergrenze, einer Größe, einer Schrittzahl oder einem `:key` weiter führt, als das Modell ihn verfolgt ([[SWAP-24]]), und ob es `:octaves` von `fbm` und die Zahl von `take`, `take-last` und `drop-last` sind ([[SWAP-25]]). Das Modell hält an, wo die Zuordnung eines Swaps davon abhängt.

> [!missing] shapes
> Ein Typ, der sich ändert: was E17 über verträgliche Typen, `Migrate` und Felder mit `:was` sagt, und eine Zelle, deren Typ ein Loch offen lässt; `ne-abschluss.md` 6.1a F4 friert sie ein ([[SWAP-11]]). Das Modell hält an, wo eine Zelle oder der Port einer Nachricht, die schon gesendet ist, auch ein Control, in der neuen Fassung einen anderen Typ hat oder wo die neue Fassung die Definition eines Records oder Enums ändert, den ihr Typ nennt. Lässt ein Loch den Typ eines Ausgangs von `main` offen, hält es an, wo der Wert einer Nachricht nicht zu der neuen Fassung passt, wo es seinen Typ nicht kennt und wo den Ausgang vorher niemand las ([[SWAP-11]]). Ebenso, wo ein Swap die Kapazität oder das `:overflow` eines Pools ändern kann und nicht zu sehen ist, wie: wo er an den `pool` etwas ändert, aus denen der Pool kommen kann, und diese verschiedene Kapazitäten oder verschiedenes `:overflow` haben ([[SWAP-33]]), wo der Weg zu ihr weiter führt, als das Modell ihn verfolgt, und wo er in einer Liste, einer Map, einem Paar oder einem Enum steht oder ein `retain` ihn hält ([[SWAP-28]]). Bekommt ein Pool mit `:init` neue Plätze, hält es auch an, wo kein `prev` die Zelle liest, wo ein Ablauf sie hält, wo ein `prev`, das sie liest, nicht mit einem frischen Pool mit ebenso vielen Plätzen beginnt oder das Modell dem Startwert nicht folgt, wo dasselbe `:init` zweimal dasteht und wo ein zweiter Swap es ändert, bevor jemand die Plätze liest ([[SWAP-32]]).

> [!missing] offsets
> Welche Stelle der neuen Fassung welche Stelle der alten ist, an der eine Island Events mit `:offset` liest ([[ISLAND-33]]). Hat eine Island der alten Fassung dieselben Events an mehreren Stellen mit verschiedenem `:offset` gelesen und liest die neue sie mit keinem davon, weiß das Modell nicht, welche Events sie schon hat, und hält an.

> [!missing] probation
> Die Bewährungszeit, das Zurücknehmen eines Swaps, der Rückfall, Nachzügler und die Ablage, aus der ein Zweig zurückkommt (kern 7 Nr. 19, N19, E16 Regel 6). Im Modell gilt ein Swap, sobald er nicht abgelehnt ist, und nichts wird nachgespielt ([[STORE-27]]). Was ein bestätigter Swap verworfen hat, bringt kein späterer zurück, auch keiner zu einem früheren Text: weder eine Zelle noch den Platz eines Pools ([[SWAP-32]]).
