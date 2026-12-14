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

Eine Liste ist im Modell ein Tupel ihrer Elemente, ein Pool ein Tupel seiner Plätze, jeder mit einem Wert oder leer, dazu je Platz die Generation und die Reihenfolge, in der die Plätze belegt wurden. Eine `Seq` ist für den Typ eine Liste ([[COLL-06]]); das Modell hält sie als Liste. Events sind im Modell eine Sammlung für sich, ein Tupel ihrer Werte in der Folge, in der ein Tick sie liest ([[PORT-05]]), aber keine Liste. Dass die Sammlung eines `for-each` Events sind, sieht der Prüfer nicht, und dort hält er an (Kasten `signatures` in [[20-expressions]]). In den Beispielen steht eine Liste als `[1|2|3]`, weil ein Leerzeichen dort die Ticks trennt, ein Pool als `<1|_|3>`, mit `_` für einen leeren Platz, ein Pool auf der GPU mit `gpu` davor ([[66-gpu]]).

Die Art der Elemente rechnet das Modell nur, wo es sie sieht: Eine Liste aus Zahlen einer Art ist eine Liste dieser Art, eine Liste aus `Int` und `Float` hat Elemente verschiedener Art, und was dann gilt, sagen die Typen, die das Modell nicht prüft (Kasten `signatures` in [[20-expressions]]).

Eine Liste oder einen Pool mit Elementen vom Typ `Unit` hält das Modell nicht, obwohl `Unit` wie jeder Typ in einem anderen stehen darf ([[EFFECT-04]]). Es hält an ihnen an, wie an jedem Typ, in dem `Unit` steht (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
[(nothing)]
```

Ebenso hält es keine Liste, deren Elemente Events sind; was dann gilt, sagen die Typen. Ein Beispiel steht in [[61-ports]] unter „Lesen“.

```fuga clean open=signatures
(list Unit)
```

```fuga clean open=signatures
(pool Unit :capacity 2 :domain :cpu)
```

```python
class Items(tuple):
    """A list: its elements in their order."""
    kind = None           # the kind of its elements; None where the model does not see it

    def __str__(self):
        return '[' + '|'.join(show_value(v) for v in self) + ']'


class Events(tuple):
    """Events: their values in the order in which a tick reads them (61-ports). A collection, but no list."""
    kind = None           # the kind of its values

    def __str__(self):
        return '[' + '|'.join(show_value(v) for v in self) + ']'


EVENTS = {}


def events_of(kind):
    """The class of the events whose values are of this kind."""
    if kind not in EVENTS:
        EVENTS[kind] = type('Events', (Events,), {'kind': kind})
    return EVENTS[kind]


LISTS = {}


def list_of(kind):
    """The class of the lists whose elements are of this kind: a list of Int and a list of Float differ in kind. A list of Unit or of events the model does not hold."""
    if kind is Unit:
        not_modelled('signatures', 'eine Liste mit Elementen vom Typ Unit')
    if isinstance(kind, type) and issubclass(kind, Events):
        not_modelled('signatures', 'eine Liste, deren Elemente Events sind')
    if kind not in LISTS:
        LISTS[kind] = type('Items', (Items,), {'kind': kind})
    return LISTS[kind]


def items(values, what, *kinds):
    """A list of these values; where they differ in kind, the types decide, and the model does not know them."""
    found = {type(v) for v in values} | {k for k in kinds if k is not None}
    if len(found) > 1:
        not_modelled('signatures', f'{what} hat Elemente verschiedener Art')
    return list_of(found.pop() if found else None)(values)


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

    kind = None

    def __str__(self):
        return ('gpu' if self.gpu else '') + '<' + '|'.join('_' if v is EMPTY else show_value(v) for v in self.places) + '>'


POOLS = {}


def pool_of(kind, gpu=False):
    """The class of the pools whose values are of this kind, on the CPU or on the GPU (gpu, chapter 66). A pool of Unit the
    model does not hold."""
    if kind is Unit:
        not_modelled('signatures', 'ein Pool mit Werten vom Typ Unit')
    if (kind, gpu) not in POOLS:
        POOLS[(kind, gpu)] = type('Pool', (Pool,), {'kind': kind, 'gpu': gpu})
    return POOLS[(kind, gpu)]
```

## Die Form

Ein `for-each` hat genau diese Schreibweise ([[FORM-01]]): `(for-each [name sammlung … :index name :key ausdruck :wrap true] körper)`. Im Vektor stehen Paare: mindestens ein Name mit seiner Sammlung und die Angaben `:index`, `:key` und `:wrap`, jede höchstens einmal; hinter `:index` steht ein Name oder `_`. Was anders geschrieben ist, meldet der Prüfer mit `E-FORM-03`. Der Körper ist wie jeder Körper eine Folge von Ausdrücken (kern 2 Nr. 12); vor dem letzten steht nur, was den Typ `Unit` hat ([[LET-12]]). Hinter `:wrap` kennt das Modell nur `true` und hält sonst an (Kasten `signatures` in [[20-expressions]]).

Die Sammlungen liest der Prüfer, wo der `for-each` steht. Die Namen gelten im Körper und im Ausdruck hinter `:key`: je Sammlung ihr Element, hinter `:index` der Index. `_` an der Stelle eines Namens bindet nichts ([[LET-15]]). Ein Binder, der zerlegt, hält das Modell an (Kasten `destructuring` unten), ebenso zwei gleiche Namen ([[NR-56]]).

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


def binders(pairs, options):
    """The names a for-each binds for each element: one per collection, then the index."""
    return [name for name, collection in pairs] + ([options[':index']] if ':index' in options else [])


@scanner('for-each')
def scan_for_each(node, scope, owner, facts):
    parts = each_parts(node)
    if parts is None:
        facts.malformed.append((node.line, 'for-each ist nicht als (for-each [name sammlung … :index name :key ausdruck :wrap true] körper) geschrieben'))
        return
    pairs, options, body = parts
    names = binders(pairs, options)
    if any(isinstance(n, Seq) for n in names):
        leave_open(facts, 'destructuring', f'ein Binder, der zerlegt, im for-each in Zeile {node.line}')
        return
    named = [n for n in names if not is_blank(n)]       # _ binds nothing (LET-15)
    if len({n.text for n in named}) < len(named):
        leave_open(facts, 'NR-56', f'zwei Namen gleich im for-each in Zeile {node.line}')
        return
    for name, collection in pairs:
        scan(collection, scope, owner, facts)
    frame = Frame([Binding(n.text, n.line, node.path, i) for i, n in enumerate(names) if not is_blank(n)], len(names))
    facts.bindings.extend(frame.bindings)
    facts.note('for-eachs', node)
    facts.note('bodies', list(body))
    for e in ([options[':key']] if ':key' in options else []) + list(body):
        scan(e, scope + (frame,), owner, facts)
    if ':wrap' in options and text_of(options[':wrap']) != 'true':
        leave_open(facts, 'signatures', f':wrap {text_of(options[":wrap"])} in Zeile {node.line}')
```

![[NR-56]]

![[EACH-01]]

![[EACH-02]]

![[EACH-03]]

![[EACH-04]]

## Reihenfolge und mehrere Sammlungen

![[EACH-05]]

![[EACH-06]]

![[EACH-07]]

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

![[EACH-15]]

![[EACH-16]]

![[EACH-17]]

![[EACH-18]]

![[EACH-19]]

## Schlüssel

![[EACH-20]]

![[EACH-21]]

![[EACH-22]]

![[EACH-23]]

![[EACH-24]]

![[EACH-25]]

![[EACH-26]]

![[EACH-27]]

![[EACH-28]]

![[EACH-29]]

Den Hinweis zu `:key` ohne Zustand im Körper, die Warnung ohne `:key` und was hinter `:key` stehen darf, prüft der Prüfer mit dem, was [[64-collections]] über Sammlungen und Zustand weiß ([[COLL-55]] bis [[COLL-58]]).

## Events

![[EACH-30]]

![[EACH-31]]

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
