---
type: rule
id: ISLAND-34
title: "Die Eingänge des Ticks"
status: decided
source: "kern 7 Nr. 12, erster Satz"
decisions:
  - "[[ADR-0056]]"
---
# ISLAND-34 Die Eingänge des Ticks

> Was eine Island liest, sind die "Eingänge des Ticks" aus N1: was in ihrem Kopf steht und was die Operatoren lesen, die sie aufruft (NF Schritt 2, 03.12.2026).

Wortgleich aus kern 7 Nr. 12, wie [[ADR-0056]] unter Z1 ihn zitiert. N1 ist der Vertrag aus `brainstorming/nd-abschluss.md` Block 1: „Jede Island ist nach dem Übersetzen eine reine Schrittfunktion: aus Zustand, Eingängen des Ticks und Werten werden neuer Zustand und Wirkungen.“ Zu den Eingängen einer Island gehört damit, was ihr Kopf unter `:in` nennt ([[PORT-20]]), was ihr Körper mit `port` und `control` liest und ob er `tick-rate` oder `tick-dt` liest, auch wo ein Operator es liest, den sie aufruft. Welche Arten von Eingängen es gibt, zählt NE 8.1 Punkt 3 auf ([[ISLAND-35]]).

`a` ruft den Operator `rate` auf, der `tick-rate` liest; `b` liest den Ausgang von `a` über einen Eingang im Kopf; `main` liest den Ausgang von `b`:

```pycon
>>> text = '''(defop rate [] -> Float tick-rate)
... (defisland a :tick 120 :out [(n Float :init 0.0)] (send (rate) -> n))
... (defisland b :tick 60 :in [(n Float :from a)] :out [(m Float :init 0.0)] (send n -> m))
... (port b m)'''
>>> tick_inputs(read(text))
{'a': ('tick-rate',), 'b': ('in n',), 'main': ('port b m',)}
```

Ebenso, wenn die Island ihn über einen anderen Namen aufruft ([[FN-05]]):

```pycon
>>> tick_inputs(read('''(defop rate [] -> Float tick-rate)
... (defisland a :tick 120 :out [(n Float :init 0.0)] (let [g rate] (send (g) -> n)))
... (port a n)'''))
{'a': ('tick-rate',), 'main': ('port a n',)}
```

Die Angaben eines Lesers ändern nicht, welchen Port er liest:

```pycon
>>> tick_inputs(read('(defisland a :tick 120 :out [(n Float)] (send 1.0 -> n))\n(port a n :init 0.5)'))
{'a': (), 'main': ('port a n',)}
```

Ein Control und ein Trigger sind Eingänge des Ticks, der sie liest ([[SRC-20]]):

```pycon
>>> tick_inputs(read('(Control c :default 0.5)\n(Trigger t)\n(defisland a :tick 60 :out [(n Int :init 0)] (send (if (fired? t) 1 0) -> n))\n(control c)'))
{'a': ('fired? t',), 'main': ('control c',)}
```

## Modell

`tick_inputs` sagt für jede Island des Programms, was ihre Ticks lesen: die Eingänge in ihrem Kopf und, was ihr Körper und die Operatoren und Funktionen, die er aufruft, mit `port`, `control`, `fired?` ([[SRC-20]]) und `tick-rate` lesen, dazu den Zustand eines Geräts und eine Quelle aus einer Datei ([[87-files]]) (`reached` in [[52-defop]]). Was das Modell im Programm nicht kennt, kann es nicht aufzählen; dort hält es an. Eine Deklaration auf oberster Ebene gehört nicht zu `main` ([[TICK-05]]).

```python
def island_bodies(trees, facts):
    """(the head, the places) for each island of the program: main has no head and computes its expressions, every other
    island computes its body."""
    return [(None, [tree.path for tree in expressions(trees)])] + [
        (head, [e.path for e in head.body]) for head in map(island_head, facts.notes.get('islands', []))]


def name_of(head):
    return 'main' if head is None else head.name.text


AT_TICK_DT = []       # functions(facts) -> the calls that read tick-dt without its name; later chapters add theirs (chapter 63)


def tick_inputs(trees):
    """The inputs of a tick of each island, by its name (ISLAND-34, ISLAND-35)."""
    facts = gather(trees)
    if facts.undetermined:
        question, _, what = facts.undetermined[0].partition(': ')
        raise Unspecified(question, what)
    reads = ([(n, 'port ' + ' '.join(i.text for i in n.items[1:3])) for n in facts.notes.get('port-reads', [])]
             + [(n, 'control ' + n.items[1].text) for n in facts.notes.get('control-reads', [])]
             + [(n, 'fired? ' + n.items[1].text) for n in facts.notes.get('fired-reads', [])]
             + [(n, ' '.join(i.text for i in n.items)) for n in facts.notes.get('status-reads', [])]
             + [(n, ' '.join(i.text for i in n.items[:2])) for n in facts.notes.get('file-reads', []) + facts.notes.get('timeline-files', [])]
             + [(u, u.name) for u in facts.uses if u.binding is None and u.name in ('tick-rate',) + TIME]
             + [(n, 'tick-dt') for calls in AT_TICK_DT for n in calls(facts)])
    found = {}
    for head, paths in sorted(island_bodies(trees, facts), key=lambda island: name_of(island[0])):
        places = reached(paths, facts)
        named = {'in ' + e.name.text for e in (() if head is None else entries(head, ':in'))}
        named |= {what for node, what in reads if any(lies_in(node.path, p) for p in places)}
        found[name_of(head)] = tuple(sorted(named))
    return found
```
