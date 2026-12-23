---
type: chapter
title: "bypass"
status: draft
date: 2026-12-23
needs:
  - "[[46-entered]]"
  - "[[48-for-each]]"
  - "[[52-defop]]"
  - "[[54-types]]"
---
# `bypass`

`(bypass c e)` überbrückt einen Aufruf: Mit `c` wahr gibt es statt des Ergebnisses den ersten Eingang des Aufrufs, und der Aufruf rechnet nicht. So schaltet man im Graph einen Knoten ab, ohne ihn und seine Verbindungen zu löschen ([[ADR-0132]]). `bypass` ist eine Umschreibung wie `when` und `|>` und keine neue Kernform.

## Wofür es steht

![[BYPASS-01]]

![[BYPASS-02]]

![[BYPASS-03]]

## In der Kette

![[BYPASS-04]]

## Die Stelle bleibt

Ein `bypass` kommt und geht, während das Programm läuft. Damit dabei kein Zustand und kein Zufall wechselt, der im überbrückten Aufruf steht, sind die Bindung und der Zweig, die es schreibt, für die Stelle, den Swap und `(entered?)` nicht zu sehen.

![[BYPASS-05]]

![[BYPASS-08]]

![[BYPASS-06]]

![[BYPASS-10]]

![[BYPASS-09]]

## Der Name

![[BYPASS-07]]

## Wie das Modell es rechnet

Das Modell schreibt jedes `bypass` am Ende des Lesens aus, nach den Modulen ([[70-modules]]), und Prüfer und Lauf rechnen danach mit dem `let` und dem `if`, für die es steht. Nur wo eine Regel von oben etwas anderes sagt, erkennen sie es noch: am Namen, den es bindet. Vorher geht der Prüfer einmal über das Programm und merkt sich jedes `bypass`, das keine Bindung verdeckt, und den Ort seines ersten Eingangs ([[BYPASS-02]]). Ein `bypass` ohne ersten Eingang bleibt stehen, wie es ist, und der Prüfer meldet es ([[BYPASS-03]]). Eine Kette schreibt das Modell in einem solchen Programm mit aus, denn erst dann steht ihr Wert, wo der Aufruf seinen ersten Eingang hat ([[DEFOP-31]]).

Den Namen `x` aus [[BYPASS-01]] trägt der Ort des `bypass` im Programm; in Fuga kann ihn niemand schreiben, denn kein Wort hält eine geschweifte Klammer ([[READ-01]]). Wo ein Befund den ersten Eingang meint, nennt sein Text diesen Namen.

```python
HULL = '{bypass}'         # how the model marks a bypass; no word in Fuga carries a curly bracket (READ-01)


def written_out(node, chains, hulls):
    """The tree with each |> as the calls it stands for (DEFOP-31) and each bypass as its let and its if (BYPASS-01);
    each node of the program keeps its place, a |> its own."""
    place, node = node.path, chains.get(node.path, node)
    if isinstance(node, Atom):
        return node
    items = tuple(written_out(item, chains, hulls) for item in node.items)
    if node.path not in hulls:
        return Seq(node.open, items, node.line, place)
    x = Atom(HULL + '-'.join(map(str, node.path)), node.line)
    first, rest = swapped_in(items[2], hulls[node.path], x)
    branches = Seq('(', (Atom('if', node.line), items[1], x, rest), node.line)
    return Seq('(', (Atom('let', node.line), Seq('[', (x, first), node.line), branches), node.line, place)


def swapped_in(node, path, x):
    """The node that stands at this place, and the tree with x in its place."""
    if node.path == path:
        return node, x
    found, items = None, []
    for item in getattr(node, 'items', ()):
        first, rest = swapped_in(item, path, x)
        found = found or first
        items.append(rest)
    return found, Seq(node.open, tuple(items), node.line, node.path) if found else node


def places_in(node, placed_node):
    """The place of each node before it was written out and the one it has after that."""
    yield node.path, placed_node.path
    for item, placed_item in zip(getattr(node, 'items', ()), getattr(placed_node, 'items', ())):
        yield from places_in(item, placed_item)


def bypasses_read(text, trees):
    """The program with each bypass written out; what the reader found about its modules follows its words."""
    if all(leaf.text != 'bypass' for leaf in leaves(trees)):
        return trees
    notes = gather(trees).notes
    chains, hulls = ({node.path: other for node, other in notes.get(key, [])} for key in ('pipes', 'bypasses'))
    plain = [written_out(tree, chains, hulls) for tree in trees]
    out = type(trees)(placed(tree, (k,)) for k, tree in enumerate(plain))
    now = {old: new for a, b in zip(plain, out) for old, new in places_in(a, b)}
    out.modules = trees.modules
    out.modules.forced = [(code, now[place], word, m) for code, place, word, m in trees.modules.forced]
    return out


PROGRAMS.append(bypasses_read)
```

Woran das Modell ein ausgeschriebenes `bypass` erkennt, und wie es für [[BYPASS-05]] und [[BYPASS-08]] wieder aussieht, wie es im Programm steht:

```python
def is_hull(node):
    """Is this the let that a bypass writes?"""
    parts = let_parts(node) if is_call(node) and node.items[0].text == 'let' else None
    return parts is not None and any(name.text.startswith(HULL) for name in parts[0])


def nodes_of(node):
    """The node and everything that stands in it."""
    yield node
    for item in getattr(node, 'items', ()):
        yield from nodes_of(item)


def as_written(node):
    """The tree with each bypass as the program writes it, its head HULL; each node at its place in the written-out program."""
    if isinstance(node, Atom):
        return node
    items = tuple(as_written(item) for item in node.items)
    if not is_hull(node):
        return Seq(node.open, items, node.line, node.path)
    (x, first), (_, condition, _, rest) = items[1].items, items[2].items
    return Seq('(', (Atom(HULL, node.line), condition, put_back(rest, x.text, first)), node.line, node.path)


def put_back(node, name, first):
    """The tree with the first input where the name stands."""
    if isinstance(node, Atom):
        return first if node.text == name else node
    return Seq(node.open, tuple(put_back(item, name, first) for item in node.items), node.line, node.path)
```

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert: ein `bypass` um einen Aufruf von `+`, überbrückt oder nicht, in Programmen bis vier Knoten ([[ADR-0061]]). Mit jeder Form im `bypass` und jeder Bedingung davor wären es bis fünf Knoten rund 60000 Programme mehr, fast alle mit einem Fehler im Typ.

```small 4
(bypass true (+ {} {}))
(bypass false (+ {} {}))
```
