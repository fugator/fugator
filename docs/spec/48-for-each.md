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

## Sammlungen als Werte

```python
class Items(tuple):
    """A list: its elements in their order."""
    kind = None           # the kind of its elements; None where the model does not see it

    def __str__(self):
        return '[' + '|'.join(show_value(v) for v in self) + ']'


LISTS = {}


def list_of(kind):
    """The class of the lists whose elements are of this kind: a list of Int and a list of Float differ in kind."""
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
    generations: tuple    # per place how often it was filled
    filled: tuple         # the filled places in the order they were filled, the oldest first
    ring: bool = False    # :overflow :ring

    kind = None

    def __str__(self):
        return '<' + '|'.join('_' if v is EMPTY else show_value(v) for v in self.places) + '>'


POOLS = {}


def pool_of(kind):
    """The class of the pools whose values are of this kind."""
    if kind not in POOLS:
        POOLS[kind] = type('Pool', (Pool,), {'kind': kind})
    return POOLS[kind]


def members(collection, node):
    """(position, value) of each element of a collection in its order; of a pool its filled places."""
    if isinstance(collection, Pool):
        return [(i, v) for i, v in enumerate(collection.places) if v is not EMPTY]
    if isinstance(collection, Items):
        return list(enumerate(collection))
    not_modelled('signatures', f'{show_value(collection)} in Zeile {node.line} ist keine Sammlung')
```

## Die Form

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
    if not pairs or (':index' in options and not is_name(options[':index'])):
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
    if any(is_blank(n) for n in names):
        leave_open(facts, 'NR-30', f'_ an der Stelle eines Namens im for-each in Zeile {node.line}')
        return
    if len({n.text for n in names}) < len(names):
        leave_open(facts, 'NR-56', f'zwei Namen gleich im for-each in Zeile {node.line}')
        return
    for name, collection in pairs:
        scan(collection, scope, owner, facts)
    frame = Frame([Binding(n.text, n.line, node.path, i) for i, n in enumerate(names)], len(names))
    facts.bindings.extend(frame.bindings)
    facts.note('for-eachs', node)
    for e in ([options[':key']] if ':key' in options else []) + list(body):
        scan(e, scope + (frame,), owner, facts)
    if ':wrap' in options and text_of(options[':wrap']) != 'true':
        leave_open(facts, 'signatures', f':wrap {text_of(options[":wrap"])} in Zeile {node.line}')


@rule('EACH-WRAP')
def wrap_alone(facts):
    for node in facts.notes.get('for-eachs', []):
        pairs, options, body = each_parts(node)
        if ':wrap' in options and len(pairs) == 1:
            yield Finding('W-HINWEIS-06', node.line, ':wrap bei nur einer Sammlung')
```

## Ein Lauf

```python
EACH = 'each'             # the step from a for-each to one of its elements: (EACH, key, rank)


def element(node, key, rank):
    """The place of an element: the for-each, then its key and its rank among the elements with that key."""
    return node.path + ((EACH, key, rank),)


def rows_of(node, collections, options):
    """For each element the (position, value) it takes from each collection: up to the shortest."""
    lists = [members(c, node) for c in collections]
    if ':wrap' in options and len(lists) > 1:
        return wrapped(lists)
    return [list(row) for row in zip(*lists)]


def wrapped(lists):
    """With :wrap true the first gives the length and the others are read in a circle; one empty, all empty."""
    if not all(lists):
        return []
    return [[l[i % len(l)] for l in lists] for i in range(len(lists[0]))]


def bound(node, row, env, place, run):
    """The names of one element: each binder its element, the index its position in the first collection."""
    pairs, options, body = each_parts(node)
    inner = Env(dict(env.values), dict(env.places))
    for n, v in zip(binders(pairs, options), [v for i, v in row] + [row[0][0]]):
        inner.values[n.text] = v
        if place is not None:
            inner.places[n.text] = place
            run.fresh[(place, n.text)] = v
    return inner


def key_of(node, row, first, options, env, run):
    """The key of an element: in a pool its place and generation, else the value of :key, else its index."""
    if isinstance(first, Pool):
        return row[0][0], first.generations[row[0][0]]
    if ':key' not in options:
        return row[0][0]
    key = evaluate(options[':key'], bound(node, row, env, None, run), run)
    if not is_int(key):
        not_modelled('signatures', f'der Schlüssel {show_value(key)} am for-each in Zeile {node.line}')
    return key


def ended(node, present, run):
    """Elements a run of the for-each does not have: their state ends."""
    depth = len(node.path) + 1
    for place, name in run.cells:
        here = place[:depth]
        if (len(place) >= depth and here[:-1] == node.path and isinstance(here[-1], tuple)
                and here[-1][0] == EACH and here not in present and here not in run.anew):
            run.anew.append(here)


def result_of(node, first, rows, results):
    """The result has the kind of the first collection; over a pool the same places are filled."""
    if not isinstance(first, Pool):
        return items(results, f'das Ergebnis des for-each in Zeile {node.line}')
    kinds = {type(v) for v in results}
    if len(kinds) > 1 or not kinds <= {int, float, bool}:
        not_modelled('signatures', f'das Ergebnis des for-each in Zeile {node.line} über einen Pool')
    places = list(first.places)
    for row, value in zip(rows, results):
        places[row[0][0]] = value
    return pool_of(kinds.pop() if kinds else None)(tuple(places), first.generations, first.filled, first.ring)


@form('for-each')
def eval_for_each(node, env, run):
    pairs, options, body = each_parts(node)
    if len(body) > 1:
        not_modelled('effects', f'for-each in Zeile {node.line} mit {len(body)} Ausdrücken im Körper')
    collections = [evaluate(c, env, run) for name, c in pairs]
    rows = rows_of(node, collections, options)
    present, keys, results = [], [], []
    for row in rows:
        key = key_of(node, row, collections[0], options, env, run)
        place = element(node, key, keys.count(key))
        keys.append(key)
        present.append(place)
        inner = bound(node, row, env, place, run)
        run.fresh[(place, ENTRY)] = True
        results.append(evaluate(placed(body[0], place + (AT,) + body[0].path), inner, run))
    ended(node, present, run)
    return result_of(node, collections[0], rows, results)
```

## Kleine Programme

```small
(for-each [x {}] {})
```
