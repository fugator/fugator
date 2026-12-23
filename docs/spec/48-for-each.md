---
type: chapter
title: "for-each und Zustand pro Element"
status: draft
date: 2026-12-11
needs:
  - "[[00-foundations]]"
  - "[[10-reading]]"
  - "[[20-expressions]]"
  - "[[30-names]]"
  - "[[35-if]]"
  - "[[40-state]]"
  - "[[46-entered]]"
---
# `for-each` und Zustand pro Element

Das Kapitel bringt die Regeln des Pakets Sammlungen ([[ADR-0052]]) zu `for-each` (kern 4.5 und 5.2): was ein `for-each` liefert, wie er über mehrere Sammlungen läuft, welcher Zustand zu welchem Element gehört und was ein Schlüssel daran ändert. Was die eingebauten Operatoren über Sammlungen rechnen und was der Prüfer an einem `for-each` sonst sieht, steht in [[64-collections]].

## Sammlungen als Werte

Eine Liste ist im Modell ein Tupel ihrer Elemente, ein Pool ein Tupel seiner Plätze, jeder mit einem Wert oder leer, dazu je Platz die Generation und die Reihenfolge, in der die Plätze belegt wurden. Eine `Seq` ist für den Typ eine Liste ([[COLL-06]]); das Modell hält sie als Liste. Events sind im Modell eine Sammlung für sich, ein Tupel ihrer Werte in der Folge, in der ein Tick sie liest ([[PORT-05]]), aber keine Liste; jeder Wert trägt seine Position in der Tick-Ordnung ([[ISLAND-08]]), nach der `merge` sie zusammenführt ([[EACH-33]]). Ob die Sammlung eines `for-each` Events sind, liest der Prüfer am Text und an ihrem Typ ([[61-ports]]); wo keiner es zeigt, hält er an, sobald im Körper Zustand steht (Kasten `signatures` in [[20-expressions]]). In den Beispielen steht eine Liste als `[1|2|3]`, weil ein Leerzeichen dort die Ticks trennt, ein Pool als `<1|_|3>`, mit `_` für einen leeren Platz, ein Pool auf der GPU mit `gpu` davor ([[66-gpu]]).

Welchen Typ die Elemente haben, sagt der Prüfer am Text ([[54-types]]): Die Elemente einer Liste haben einen Typ, den er wie die Argumente jedes Aufrufs gemeinsam bestimmt ([[TYPE-01]]), und ein Zahlliteral ohne Punkt ist dort ein `Float`, wo ein `Float` erwartet wird ([[NUM-08]]). Der Wert trägt seinen Typ nicht; das Modell rechnet ihn, wie der Prüfer ihn festlegt.

Auch eine Liste oder ein Pool mit Elementen vom Typ `Unit` ist ein Wert, denn `Unit` darf wie jeder Typ in einem anderen stehen ([[EFFECT-04]]). Das Element zeigt das Modell als `()`:

```fuga clean value=[()]
[(nothing)]
```

```fuga clean value=[]
(list Unit)
```

```fuga clean value=<_|_>
(pool Unit :capacity 2 :domain :cpu)
```

```python
class Items(tuple):
    """A list: its elements in their order."""

    def __str__(self):
        return '[' + '|'.join(show_value(v) for v in self) + ']'


class Events(tuple):
    """Events: their values in the order in which a tick reads them (61-ports). A collection, but no list."""
    kind = None           # the kind of its values
    at = ()               # the position of each value in the tick order (ISLAND-08)

    def __str__(self):
        return '[' + '|'.join(show_value(v) for v in self) + ']'


EVENTS = {}


def events_of(kind):
    """The class of the events whose values are of this kind."""
    return EVENTS.setdefault(kind, type('Events', (Events,), {'kind': kind}))


def events_at(events, values, at):
    """Events of this class whose values stand at these positions in the tick order."""
    made = events(values)
    made.at = tuple(at)
    return made


def no_events(value, what):
    """Events where no chapter names their type: the types decide, and the checker does not see them (box signatures)."""
    if isinstance(value, Events):
        not_modelled('signatures', f'{what} mit Events')
    return value


class Empty:
    """What an empty place of a pool holds."""


EMPTY = Empty()


@dataclass(frozen=True)
class Pool:
    """A pool: a fixed number of places, each with a value or empty."""
    places: tuple         # per place its value, or EMPTY
    fills: tuple          # each place each time it was filled, in that order; how often a place was filled is its generation
    filled: tuple         # the filled places in the order they were filled, the oldest first
    ring: bool            # :overflow :ring
    gpu: bool = False     # a pool on the GPU (chapter 66)

    def __str__(self):
        return ('gpu' if self.gpu else '') + '<' + '|'.join('_' if v is EMPTY else show_value(v) for v in self.places) + '>'
```

## Die Form

Ein `for-each` hat genau diese Schreibweise ([[FORM-01]]): `(for-each [name sammlung … :index name :key ausdruck :wrap true] körper)`. Im Vektor stehen Paare: mindestens ein Name mit seiner Sammlung und die Angaben `:index`, `:key` und `:wrap`, jede höchstens einmal; hinter `:index` steht ein Name oder `_`. Was anders geschrieben ist, meldet der Prüfer mit `E-FORM-03`. Der Körper ist wie jeder Körper eine Folge von Ausdrücken (kern 2 Nr. 12); vor dem letzten steht nur, was den Typ `Unit` hat ([[LET-12]]). Hinter `:wrap` steht nur `true` ([[EACH-04]]).

Die Sammlungen liest der Prüfer, wo der `for-each` steht. Die Namen gelten im Körper und im Ausdruck hinter `:key`: je Sammlung ihr Element, hinter `:index` der Index. `_` an der Stelle eines Namens bindet nichts ([[LET-15]]). Ein Binder, der zerlegt, hält das Modell an (Kasten `destructuring` unten); zwei gleiche Namen meldet [[EACH-40]]. Steht ein `for-each` in einer Kette aus `|>`, liest der Prüfer ihn so, wie die Kette ihn ausschreibt ([[DEFOP-31]]); wer ihn später an seinem Ort sucht, findet ihn so (`for_each_at`).

```python
OPTIONS = (':index', ':key', ':wrap')


def each_parts(node):
    """The pairs of binder and collection, the options and the body of a for-each; None if it is not written as one."""
    if len(node.items) < 3 or not (isinstance(node.items[1], Seq) and node.items[1].open == '['):
        return None
    vector = node.items[1].items
    if len(vector) % 2:
        return None
    pairs, options = [], {}
    for a, b in zip(vector[0::2], vector[1::2]):
        if is_keyword(a) and a.text in OPTIONS and a.text not in options:
            options[a.text] = b
        elif is_name(a) or is_blank(a) or isinstance(a, Seq):
            pairs.append((a, b))
        else:
            return None
    if not pairs or (':index' in options and not (is_name(options[':index']) or is_blank(options[':index']))):
        return None
    return pairs, options, node.items[2:]


def for_each_at(facts, path):
    """The for-each at this written place as the checker reads it; in a chain of |> as the chain writes it out, with
    the value of the chain as a collection (DEFOP-31)."""
    return next(e for e in facts.notes['for-eachs'] if e.path == path)


def binders(pairs, options):
    """The names a for-each binds for each element: one per collection, then the index."""
    return [name for name, collection in pairs] + ([options[':index']] if ':index' in options else [])


@scanner('for-each')
def scan_for_each(node, scope, owner, facts):
    parts = each_parts(node)
    if parts is None:
        facts.malformed.append((node.line, 'for-each ist nicht als (for-each [name sammlung … :index name :key ausdruck :wrap true] körper) geschrieben'))
        return apart(node, (), scope, owner, facts)
    pairs, options, body = parts
    names = binders(pairs, options)
    if any(isinstance(n, Seq) for n in names):
        return unread(node, scope, facts, 'destructuring', f'ein Binder, der zerlegt, im for-each in Zeile {node.line}')
    if ':wrap' in options and text_of(options[':wrap']) != 'true':
        facts.malformed.append((node.line, f':wrap {text_of(options[":wrap"])}; der Satz schreibt :wrap true'))
        return apart(node, (), scope, owner, facts)
    for name, collection in pairs:
        scan(collection, scope, owner, facts)
    frame = Frame([Binding(n.text, n.line, node.path, i) for i, n in enumerate(names) if not is_blank(n)], len(names))
    facts.bindings.extend(frame.bindings)
    facts.note('for-eachs', node)
    for e in ([options[':key']] if ':key' in options else []) + list(body):
        scan(e, scope + (frame,), owner, facts)
```

![[NR-56]]

![[EACH-40]]

![[EACH-01]]

![[EACH-02]]

![[EACH-03]]

![[EACH-04]]

## Reihenfolge und mehrere Sammlungen

![[EACH-05]]

![[EACH-08]]

![[EACH-09]]

![[EACH-10]]

![[EACH-11]]

Den Hinweis bei zwei bekannten, verschiedenen Längen gibt [[COLL-54]]; er braucht, was [[64-collections]] über die Länge einer Sammlung weiß.

## Zustand pro Element

Jedes Element hat seinen Ort: den Ort des `for-each`, dahinter seinen Schlüssel und seinen Rang unter den Elementen mit diesem Schlüssel. Der Körper liegt für jedes Element unter dessen Ort, wie der Körper eines `defop` unter dem Ort seines Aufrufs ([[DEFOP-03]]); was dort Zustand hat, hat ihn je Element.

![[EACH-12]]

![[EACH-13]]

![[EACH-14]]

![[EACH-39]]

![[EACH-15]]

![[EACH-16]]

![[EACH-17]]

![[EACH-18]]

![[EACH-19]]

## Schlüssel

![[EACH-21]]

![[EACH-22]]

![[EACH-23]]

![[EACH-24]]

![[EACH-26]]

![[EACH-27]]

![[EACH-28]]

![[EACH-29]]

Den Hinweis zu `:key` ohne Zustand im Körper, die Warnung ohne `:key` und was hinter `:key` stehen darf, prüft der Prüfer mit dem, was [[64-collections]] über Sammlungen und Zustand weiß ([[COLL-56]] bis [[COLL-58]]).

## Events

Zustand im Körper eines `for-each` ist, was [[ADR-0042]] Z1 so nennt ([[64-collections]]). Der Prüfer sammelt die Stellen, an denen er entsteht, getrennt nach den zwei Sätzen, die ihn über Events verbieten; ob die Sammlung Events sind, weiß erst [[61-ports]].

```python
def own_cell(p, node):
    """A prev over an expression without a name, or on a name bound in this node, makes a cell of its own, as in a fn (FN-02)."""
    return p.target is None or (p.target.binding is not None and lies_in(p.target.binding.place, node.path))


def state_in(node, facts):
    """Where state arises in the body of this for-each: (line, what) for each prev and each call of an operator with
    state (EACH-31), and the same for every other state (EACH-32)."""
    def inside(place):
        return any(lies_in(place, b.path) for b in each_parts(node)[2])
    calls = [entry for entry in derived(facts) if inside(entry[0].path)]
    return ([(p.line, 'ein prev') for p in facts.notes.get('prevs', []) if inside(p.place) and own_cell(p, node)]
            + [(call_.line, cell) for call_, cell, read in calls if cell is not None],
            [(n.line, 'ein every-when') for n in facts.notes.get('every-whens', []) if inside(n.path)]
            + [(n.line, what) for n, what in library_cells(facts) if inside(n.path)]
            + [(n.line, '(entered?)') for n in facts.notes.get('entered', []) if inside(n.path)]      # the bit of a branch, or of an element (EACH-39)
            + [(call_.line, read) for call_, cell, read in calls if read is not None])
```

![[EACH-31]]

![[NR-201]]

![[EACH-32]]

![[EACH-33]]

## Mehrere Instanzen

![[EACH-34]]

## Wenn ein Wert fehlt

![[EACH-35]]

![[EACH-36]]

![[EACH-37]]

![[EACH-38]]

## Was das Modell noch nicht enthält

> [!missing] destructuring
> Ein Binder, der zerlegt, wie `[[zone liste] (entries gruppen)]` in `31-daten` (N31.7), gehört nicht zu diesem Paket (NH). Das Modell hält an einem Binder des `for-each`, der kein Name ist.

```fuga clean open=destructuring
(for-each [[a b] [1 2]] a)
```

## Kleine Programme

```small
(for-each [x {}] {})
```
