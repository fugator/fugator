---
type: chapter
title: "Eigene Rechenzeichen"
status: draft
date: 2026-12-22
needs:
  - "[[73-library]]"
---
# Eigene Rechenzeichen

Ein Programm darf `+`, `-`, `*` und `/` für seine eigenen Typen festlegen, mit einem `defop`, der so heißt ([[ADR-0130]]):

```fuga clean value=12.0
(defrecord Meter (wert Float))
(defrecord Quadratmeter (wert Float))
(defop * [(a Meter) (b Meter)] -> Quadratmeter
  (Quadratmeter :wert (* a.wert b.wert)))
(let [q (* (Meter :wert 3.0) (Meter :wert 4.0))]
  q.wert)
```

„Eigener Typ“ heißt hier: ein Record oder ein Enum, das das Programm definiert, in welchem Modul auch immer. „Eigenes Rechenzeichen“ heißt: ein `defop`, der nach [[SIGN-01]] so heißt; er legt sein Zeichen für die Typen seiner Parameter fest, in ihrer Reihenfolge. Was die Zeichen über Zahlen und die Typen der Bibliothek rechnen, steht in [[20-expressions]], [[73-library]] und [[74-time]]; daran ändert ein eigenes Rechenzeichen nichts.

## Der Name

![[SIGN-01]]

![[SIGN-02]]

![[SIGN-03]]

![[SIGN-04]]

## Der Aufruf

Welches `defop` ein Zeichen meint, hängt an den Typen seiner Argumente. Deshalb liest der Leser ein Programm mit eigenen Rechenzeichen mehrmals: Erst gibt er jedem seinen Namen, etwa `*(Meter Meter)`, und fragt den Prüfer der Typen ([[54-types]]) an jedem `+`, `-`, `*` und `/`, welches gemeint ist ([[SIGN-05]]). Dann schreibt er den Aufruf auf diesen Namen um. Danach ist er ein Aufruf eines `defop` wie jeder andere: Rekursion, Zustand, die GPU und die Tiefe lesen alle anderen Kapitel an ihm, wie sie es an jedem Aufruf tun. Ein Zeichen mit mehr als zwei Argumenten schreibt er dabei als die Schritte von links, die es ist ([[LIB-04]]); sonst bleibt alles, wie es geschrieben ist. So geht er vor, bis er keinen solchen Aufruf mehr findet, denn was einer ergibt, sagt manchmal erst, was der nächste meint.

```python
from dataclasses import replace


def written_sign(name):
    """An own sign as a message writes it: (* Matrix Vektor) for the name *(Matrix Vektor)."""
    return written_name(f'({name[0]} {name[2:]}')


def named_sign(defop, types):
    """The defop with the name of its own sign: the sign and the types of its parameters, none where they are not known (unread_sign)."""
    name = defop.items[1]
    own = Atom(f"{name.text}({' '.join(text_of(typ) for typ in types)})", name.line, name.path)
    return Seq(defop.open, defop.items[:1] + (own,) + defop.items[2:], defop.line, defop.path)


def named_signs(node, owned):
    """The tree with a name for each own sign, also for one that stands where no defop may (FIND-11)."""
    if isinstance(node, Atom):
        return node
    if own_sign(node, owned) or unread_sign(node):
        node = named_sign(node, sign_types(node) or ())
    return Seq(node.open, tuple(named_signs(item, owned) for item in node.items), node.line, node.path)


def called(node, steps):
    """The tree with each call of an own sign written with its name. steps: (the place of a call, how many items its
    step has) -> the name of the own sign it means."""
    if isinstance(node, Atom):
        return node
    items = tuple(called(item, steps) for item in node.items)
    first = min(len(items), 3)                            # (- a) is one step, (+ a b c) two: (+ (+ a b) c)
    names = {k: steps.get((node.path, k)) for k in range(first, len(items) + 1)}
    if not any(names.values()):
        return Seq(node.open, items, node.line, node.path)
    value = items[1]
    for k, name in names.items():
        head = items[0] if name is None else replace(items[0], text=name)
        value = Seq(node.open, (head, value) + items[2:k][-1:], node.line, node.path)
    return value


def places(node, path):
    """(the place of each part of the tree as it was read, its place now)."""
    yield node.path, path
    for i, item in enumerate(getattr(node, 'items', ())):
        yield from places(item, path + (i,))


def signs_read(text, trees):
    """The program with a name for each own sign and with the calls of them."""
    types = {d.items[1].text for d in definitions(trees, 'defrecord', 'defenum')}    # also of one that is not written as it must be (FIND-11)

    def owned(word):
        return word in types
    named = Program(named_signs(tree, owned) for tree in trees)
    if tuple(named) == tuple(trees):
        return trees
    named.modules = trees.modules
    return signs_called(named)


def signs_called(trees):
    """The program with the calls of its own signs, again while there are any: the type one gives may tell what the next one means."""
    while calls := own_calls(typing(gather(trees))):
        trees = with_names(trees, calls)
    return trees


def own_calls(t):
    """Which own sign each call means; a call with a finding of its own means none (SIGN-05, meet)."""
    return {(path, k): name for (path, k), name in t.facts.notes.get('own-calls', {}).items() if path not in t.places.values()}


def with_names(trees, calls):
    """The program with these calls written with the names of their own signs, each part at its new place."""
    written = [called(tree, calls) for tree in trees]
    now = dict(pair for k, tree in enumerate(written) for pair in places(tree, (k,)))
    out = Program(placed(tree, (k,)) for k, tree in enumerate(written))
    out.modules = replace(trees.modules, forced=[(code, now[place], word, m) for code, place, word, m in trees.modules.forced])
    return out


PROGRAMS.append(signs_read)
BESIDE.append(signs_called)
```

![[SIGN-05]]

![[SIGN-06]]

![[SIGN-07]]

## Über Rastern

![[SIGN-08]]
