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
  - "[[65-stored]]"
  - "[[66-gpu]]"
---
# Der Swap

Was ein Swap mit dem Zustand tut: welche Zelle der neuen Fassung welche Zelle der alten übernimmt, was ein Verlust ist, was mit `(entered?)` und dem Körper eines `every-when` geschieht (N1 bis N6 und N8 in `brainstorming/nd-abschluss.md`, kern 7 Nr. 19, E16 Regel 6). Die Sätze stehen in [[ADR-0074]]; wie ein Beispiel einen Swap schreibt, sagt [[ADR-0076]] ([[65-stored]]). Der Ablauf eines Swaps, seine Hinweise, der Plan und die Bewährungszeit gehören zu einem späteren Paket; die Kästen unten nennen, was dem Modell fehlt.

Im Modell geschieht ein Swap zwischen zwei Ticks von `main`, nach dem Tick, den die Trennzeile nennt. Alles andere läuft weiter: Nachrichten, die unterwegs sind, kommen an ([[60-islands]]), die `Stored` halten, was gespeichert ist, und jede Island zählt ihre Ticks weiter. Die neue Fassung beginnt mit leeren Zellen ([[SWAP-13]]), und der Swap legt hinein, was er zuordnet. Lehnt er ab, läuft die alte Fassung, als wäre nichts geschehen ([[SWAP-01]]).

## Was der Swap zuordnet

Eine Seite eines Swaps ist eine Fassung des Programms mit dem, was der Prüfer an ihr aufschreibt, und dem Typ jedes Ausdrucks. Ein Paar ist ein Körper der alten Fassung A und der Körper der neuen Fassung B, den der Swap für ihn findet: zuerst der Körper jeder Island ([[SWAP-03]]), dann der Körper jeder Instanz eines Operators und jedes Elements ([[SWAP-04]] bis [[SWAP-07]]).

`walk` geht durch einen Körper und gibt jedem Knoten die Zweige zu ihm, die Bindung, in deren Wert er steht, und seine Rolle: `'branch'` für einen Zweig, `'value'` für den ganzen Wert einer Bindung. Der Körper eines `for-each` ist ein eigener Körper. `stellen` gibt jedem Namen, den ein Körper bindet, seine Stelle: die Zweige, die äußerste Bindung, in deren Ausdruck die Form steht, die ihn bindet, und den Namen ([[SWAP-08]], [[SWAP-09]]).

```python
@dataclass
class Side:
    """One version of a swap: its program, what the checker gathered from it, the type of each expression."""
    trees: list
    facts: object
    types: dict


def side_of(trees):
    return Side(trees, gather(trees), types_of(trees))


def head_of(node):
    return node.items[0].text if is_call(node) and is_name(node.items[0]) else None


def case_of(pattern):
    """The case that names a branch of a match; a pattern that is a name or nests another case names none (NR-40)."""
    if not isinstance(pattern, Seq) or any(isinstance(n, Seq) for n in pattern.items[1:]):
        raise Unspecified('NR-40', f'der Zweig in Zeile {pattern.line} hat keinen Fall, der ihn allein nennt')
    return pattern.items[0].text


def stelle(labels, bound, name):
    """The Stelle of a name a form binds: the branches to the form, the outermost binding whose expression holds the
    form, and the name (N8)."""
    return labels, bound and (bound[1] or bound[2]), name


def walk(roots):
    """Each node of a body: the branches to it from outside in, the Stelle of the binding whose expression holds it,
    and its role."""
    out, todo = [], [(r, (), None, None) for r in roots]
    while todo:
        node, labels, bound, role = todo.pop(0)
        out.append((node, labels, bound, role))
        head = head_of(node) if isinstance(node, Seq) else None
        if head == 'let' and let_parts(node):
            names, values, body = let_parts(node)
            todo += [(v, labels, stelle(labels, bound, n.text), 'value') for n, v in zip(names, values)]
            todo += [(b, labels, bound, None) for b in body]
        elif isinstance(node, Seq):
            for i, kid in enumerate(node.items[:2] if head == 'for-each' else node.items):
                label = () if i < 2 else ((head, i),) if head in ('if', 'when') else (('match', case_of(kid.items[0])),) if head == 'match' else ()
                todo.append((kid, labels + label, bound, 'branch' if label else None))
    return out


@dataclass
class Pair:
    """A body of A and the body of B the swap finds for it."""
    a: object             # Side
    b: object
    ra: list              # the roots of the body in A
    rb: list

    def stellen(self, side):
        """Each name the body binds in this side by its Stelle: Stelle -> the places of the forms that bind it."""
        where = {n.path: (l, d) for n, l, d, _ in walk(self.ra if side is self.a else self.rb)}
        out = {}
        for b in side.facts.bindings:
            if b.place in where:
                out.setdefault(stelle(*where[b.place], b.name), []).append(b.place)
        return out


def unclear(what):
    raise Unspecified('NR-60', f'{what} hat im Körper keine eindeutige Stelle')
```

![[SWAP-01]]

![[SWAP-02]]

![[SWAP-03]]

## Instanzen und Elemente

Eine Instanz ist ein Aufruf eines `defop`, dessen Körper Zustand hat, oder ein `for-each`, mit der Bindung, in deren Wert sie steht. `frame` geht eine Stelle von außen nach innen entlang: über jede Instanz und jedes Element auf dem Weg zum Körper, in dem ihr letztes Stück liegt. Ein Element liegt in einem `for-each` und findet seinen Körper über den Schlüssel ([[SWAP-07]]); ordnet der Swap einem `for-each` den Aufruf eines `defop` zu oder umgekehrt ([[SWAP-06]]), findet keine Zelle darin einen Platz.

```python
def operators(side, roots):
    """The instances of a body: each call of a defop with state and each for-each, with the binding whose expression
    holds it and its operator, in the order of the text."""
    stateful = [c for c, d in operator_calls(side.facts) if in_body(d, state_places(side.facts), side.facts)]
    return sorted(((bound, head_of(node), node) for node, labels, bound, role in walk(roots)
                   if any(node is c for c in stateful) or head_of(node) == 'for-each'), key=lambda x: x[2].path)


def defop_of(side, call):
    return next(d for c, d in operator_calls(side.facts) if c is call)


def frame(place, p):
    """The pair of bodies the last part of a place lies in, the place in B before that part, and that part as it is
    written; None where the swap finds no instance on the way."""
    cut = next((i for i, s in enumerate(place) if s == AT or isinstance(s, tuple)), None)
    if cut is None:
        return p, (), place
    there = instances(p).get(place[:cut])
    if there is None:
        return None
    here = node_at(p.a.facts, place[:cut])
    if (head_of(there) == 'for-each') != isinstance(place[cut], tuple):
        return None                                      # an element finds no body of an operator, nor the reverse
    if isinstance(place[cut], tuple):                    # an element, by its key and rank (SWAP-07, EACH-29)
        inner = Pair(p.a, p.b, each_parts(here)[2], each_parts(there)[2])
        f = frame(place[cut + 2:], inner)
        return f and (f[0], there.path + place[cut:cut + 2] + f[1], f[2])
    f = frame(place[cut + 1:], Pair(p.a, p.b, [defop_of(p.a, here)], [defop_of(p.b, there)]))
    return f and (f[0], there.path + (AT,) + f[1], f[2])
```

![[SWAP-04]]

![[SWAP-05]]

![[SWAP-06]]

![[SWAP-07]]

## Zellen in einem zugeordneten Körper

`moved` gibt einer Zelle von A die Zelle von B, die sie übernimmt, oder nichts. Eine Zelle, die ein Name ist, folgt ihrer Stelle ([[SWAP-08]], [[SWAP-10]]); das Bit eines Zweigs folgt dem Zweig an derselben Stelle ([[ENTER-13]]), das Bit der obersten Ebene oder eines Elements seinem Kontext; die Zelle eines `prev` oder `every-when` folgt der Bindung, deren ganzer Wert die Form ist ([[SWAP-18]]). Ein `every-when` merkt sich, was in seinem Kontext eingetreten ist; diese Zelle folgt dem Kontext.

```python
def value_in(p, side, key):
    """The whole expression of the binding at this Stelle, where a let binds it."""
    return next((n for n, l, d, role in walk(p.ra if side is p.a else p.rb) if role == 'value' and d == key), None)


def moved(cell, top):
    """The cell in B that takes over a cell of A in an island; None where B has none."""
    place, name = cell
    f = frame(place, top)
    if f is None:
        return None
    p, before, last = f
    if isinstance(name, tuple):                          # an every-when holds what the entries of its context were
        there = moved((name[1], None), top)
        if not there:
            return None
        name = (name[0], there[0])
    a = p.stellen(p.a)
    keys = [k for k in a if last in a[k] and k[2] == name]
    if keys:                                             # a name the body binds
        key = found(keys[0], p)
        if key:
            fits(p, value_in(p, p.a, keys[0]), value_in(p, p.b, key))
        return key and (before + (p.stellen(p.b)[key][0] if last else ()), name)
    if not last:                                         # the context of the island or of an element
        return before, name
    labels, bound, role = next(((l, d, r) for n, l, d, r in walk(p.ra) if n.path == last), (None, None, None))
    if role == 'branch':
        mine = (labels, bound and found(bound, p))
        there = [n.path for n, l, d, r in walk(p.rb) if r == 'branch' and (l, d) == mine]
        if len(there) > 1 or [(l, d) for n, l, d, r in walk(p.ra) if r == 'branch'].count((labels, bound)) > 1:
            unclear('Ein Zweig')
        return there and (before + there[0], name)
    if role != 'value':
        unclear(f'Die Zelle in Zeile {node_at(p.a.facts, last).line}')
    key = found(bound, p)
    there = key and value_in(p, p.b, key)
    if not there or head_of(there) != head_of(node_at(p.a.facts, last)):
        return None
    fits(p, node_at(p.a.facts, last), there)
    return before + there.path, name
```

![[SWAP-08]]

![[SWAP-18]]

![[NR-60]]

![[SWAP-09]]

![[SWAP-10]]

![[SWAP-11]]

## Verlust und Ablehnung

![[SWAP-12]]

![[SWAP-13]]

![[SWAP-14]]

## Der Swap

`swap` beginnt die neue Fassung zur Zeit des nächsten Ticks von `main`, mit den Nachrichten und den `Stored` des Laufs, und legt in jede Island jede Zelle mit Zustand, die es zuordnet. Die oberste Ebene jeder Island, die es behält und die schon gerechnet hat, ist ein zugeordneter Kontext ([[ENTER-13]]); eine Island, die ein Neustart frisch beginnt, tritt in ihrem ersten Tick ein ([[STORE-21]]). Für jedes `every-when`, dessen Körper sich ändert und das rein ist, schreibt es auf, dass der Körper einmal läuft ([[EVERY-16]]). Eine Nachricht, die schon gesendet ist, hat den Typ ihres Ports; ändert der Swap diesen Typ oder die Definition eines Records oder Enums, den er nennt, sagt E17, was gilt, und das Modell hält an (Kasten `shapes`). Mit einem Verlust ohne Bestätigung gibt es den alten Lauf zurück.

```python
def body_of(trees, name):
    """What an island computes: for main the expressions on the top level, for show nothing of the program, else the
    body of its defisland."""
    return expressions(trees) if name == 'main' else () if name == 'show' else island_heads(trees)[name].body


def on_gpu(cells, side):
    """A swap does not take over a value on the GPU yet (box gpu-state)."""
    for (place, name), value in cells.items():
        if isinstance(value, Raster):
            raise Unspecified('gpu-state', f'die Zelle in Zeile {node_at(side.facts, written(place)).line} hält einen Wert auf der GPU')


def called(places, facts):
    """These places and the bodies of each defop and fn that they call by name, also through those (EVERY-20)."""
    named = facts.notes.get('defops', []) + [(node, owner) for node, owner in facts.notes.get('fns', []) if owner is not None]
    todo, seen = list(places), []
    while todo:
        p = todo.pop()
        if p not in seen:
            seen.append(p)
            todo += [node.path for call, head in facts.notes.get('calls', []) if lies_in(call.path, p)
                     for node, owner in named if head.binding is owner]
    return seen


def changed(here, there, a, b):
    """Does the swap change the code of the body of an every-when: itself, its literals or what it calls?"""
    def code(node, side):
        return sorted(text_of(node_at(side.facts, q)) for q in called([n.path for n in every_when_parts(node)[1]], side.facts))
    return code(here, a) != code(there, b)


def pure_body(node, side):
    """Has the body of the every-when neither state nor an effect?"""
    places = state_places(side.facts) + effect_places(side.facts)
    return not any(found_in(n, places, side.facts) for n in every_when_parts(node)[1])


def port_types(trees):
    """The type of each output of each island, as its head writes it, and of each output of main and each Control, as
    the typing gives it (PORT-34, SRC-25); ? for a Control without a :default (NR-134)."""
    types = types_of(trees)
    out = {('main', name): text_of(e.type) for name, e in main_outputs(trees, types).items()}
    defaults = {t.items[1].text: option(read_parts(t, 1)[1], ':default') for t in trees if head_of(t) == 'Control'}
    out.update({('show', name): '?' if default is None else types[default.path] for name, default in defaults.items()})
    out.update({(name, item.items[0].text): text_of(item.items[1]) for name, head in island_heads(trees).items()
                for item in (head.get(':out').items if head.get(':out') else ())})
    return out


def sent_typed(s, b):
    """A message keeps the type of its port: where the swap changes that type, or the definition of a record or an
    enum it names, E17 decides (box shapes)."""
    before, after = port_types(s.islands.trees), port_types(b.trees)
    changes = {k for k in after if k in before and (
        before[k] != after[k] or named_definitions(s.islands.trees, after[k]) != named_definitions(b.trees, after[k]))}
    for (sender, port), letters in s.islands.letters.items():
        if letters and (sender, port) in changes:
            raise Unspecified('shapes', f'eine Nachricht an {port} hat den Typ {before[(sender, port)]}, '
                                        f'der Port in der neuen Fassung einen anderen')


def named_definitions(trees, typ):
    """The text of each definition of a record or an enum of the program that a type names, also of those their fields
    and cases name."""
    defined = {text_of(t.items[1]): t for t in trees if head_of(t) in ('defrecord', 'defenum')}
    found, names = {}, words_in(typ or '')
    while names:
        name = names.pop()
        if name in defined and name not in found:
            found[name] = text_of(defined[name])
            names += words_in(found[name])
    return found


def words_in(text):
    return text.replace('(', ' ').replace(')', ' ').replace('[', ' ').replace(']', ' ').split()


def swap(s, trees, confirm):
    """The swap to the program after the tick of main that the line names."""
    a, b = side_of(s.islands.trees), side_of(trees)
    sent_typed(s, b)
    new = begin(trees, s.islands.kept, DISPLAY.begins(s.done['main']))
    new.islands.letters, new.islands.arrivals, new.islands.starts, new.islands.saves = (
        s.islands.letters, s.islands.arrivals, s.islands.starts, s.islands.saves)
    lost = False
    for name, cells in s.cells.items():
        state = {c: v for c, v in cells.items() if not computed_anew(c, a)}
        if name not in new.cells:                        # an island by its name (SWAP-03)
            lost = lost or bool(state)
            continue
        on_gpu(state, a)
        top = Pair(a, b, body_of(a.trees, name), body_of(b.trees, name))
        if name in s.ran:                                # its top level ran: a context the swap finds, no entry (ENTER-13)
            new.cells[name][(TOP, ENTRY)] = True
        for cell, value in state.items():
            there = moved(cell, top)
            lost = lost or not there
            if there:
                new.cells[name][there] = value
            if there and cell[1] is None:                # the value a prev or an every-when holds
                here, now = node_at(a.facts, written(cell[0])), node_at(b.facts, written(there[0]))
                if head_of(here) == 'every-when' and changed(here, now, a, b) and pure_body(now, b):
                    new.islands.forced.setdefault(name, set()).add(written(there[0]))
    return s if lost and not confirm else new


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

Ein Control hat den Typ seines `:default` ([[SRC-25]]). Ändert ihn der Swap, läse `main` im Tick danach noch die 1 der alten Fassung, wo der Prüfer einen `Float` kennt. Ebenso, wo der `:default` in der neuen Fassung fehlt und ihr Control keinen bekannten Typ hat ([[NR-134]]). Ein anderer Wert desselben Typs ist erlaubt:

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
    leave_open(facts, 'hints', f'ein Hinweis für den Swap in Zeile {node.line}')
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

## Was ein Swap ändert

![[SWAP-15]]

![[SWAP-16]]

![[SWAP-17]]

## Was das Modell weglässt

> [!missing] hints
> Die Hinweise eines Swaps (B2): `Moved`, `Keep` und `:was` an Zellen, Operatoren, Islands, Controls und Cues, die das Segment „Operator“ einer Stelle in der Schreibweise mit Modul (Paket Module), der Plan, der Verluste vor dem Swap nennt, und die Bestätigung im Werkzeug. Das Modell kennt nur `confirm` an der Trennzeile ([[ADR-0076]]); an einem Hinweis hält es an.

> [!missing] gpu-state
> Zustand auf der GPU über einen Swap oder einen Neustart: „GPU-Zustand auf Wunsch“ (kern 4.2 Nr. 4), was B1 Regel 1 flüchtig nennt. Das Modell hält an einer Zelle, die einen Wert auf der GPU hält, wenn ein Swap sie übernehmen soll; eine Island außer `main` mit einem Wert auf der GPU kennt es schon vorher nicht ([[67-rasters]]).

> [!missing] shapes
> Ein Typ, der sich ändert: was E17 über verträgliche Typen, `Migrate` und Felder mit `:was` sagt ([[SWAP-11]]). Das Modell hält an, wo eine Zelle oder der Port einer Nachricht, die schon gesendet ist, auch ein Control, in der neuen Fassung einen anderen Typ hat.

> [!missing] probation
> Die Bewährungszeit, das Zurücknehmen eines Swaps, der Rückfall, Nachzügler und die Ablage, aus der ein Zweig zurückkommt (kern 7 Nr. 19, N19, E16 Regel 6). Im Modell gilt ein Swap, sobald er nicht abgelehnt ist, und nichts wird nachgespielt ([[STORE-27]]).
