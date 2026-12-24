---
type: rule
id: PORT-44
title: "Ein Name, den niemand deklariert"
status: decided
decisions:
  - "[[ADR-0124]]"
diagnostic: E-PORT-03
---
# PORT-44 Ein Name, den niemand deklariert

> Nennt `port` oder `:from` einen Namen, den im Programm weder eine Island noch eine Deklaration trägt und der nicht `main`, `show` oder `system` ist, meldet der Prüfer `E-PORT-03`.

Satz N60 zu W2 ([[ADR-0124]]). Der Wortlaut setzt um, was `nd-abschluss.md` (Zeile 379) sagt: „Liest ein Programm etwas, das es nicht gibt, ist das ein Fehler beim Übersetzen“.

```fuga finding=E-PORT-03@2
(OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
(port sensr abstand)
```
```fuga clean value=3.0
(OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
(port sensor abstand)
```
```fuga finding=E-PORT-03@1
(defisland a :tick 60 :in [(finger Int :from tisch :init 0)] :out [(n Int :init 0)] (send finger -> n))
(port a n)
```

An einer Deklaration, deren Art das Modell nicht kennt, hält es an (Kasten `library` in [[20-expressions]]). Kann der Name aus einem Modul kommen, das nicht im Programm steht, meldet der Prüfer ihn nicht ([[MOD-52]]); ein Modul der Bibliothek bringt ohne `:as` keinen Namen ([[MOD-06]]):

```fuga open=library
(Tracker kinect :device 1)
(count (port kinect bodies))
```
```fuga clean open=library
(Venue Foyer (Surface boden) (Surface) (Output wand :display 1))
(port boden lage)
```
```fuga finding=E-MODUL-01@1
(use sensorik)
(port kinect bodies)
```
```fuga finding=E-PORT-03@2
(use core input)
(port kinect bodies)
```

## Modell

```python
def sources_named(facts):
    """(form, line, name, output) for each source that port or :from names."""
    out = [(node, node.line, node.items[1].text, node.items[2].text) for node in facts.notes.get('port-reads', [])]
    return out + [(e.node, e.node.line, text_of(e.get(':from')), e.name.text) for b, e in facts.notes.get('inputs', []) if e.get(':from') is not None]


@rule('PORT-44')
def unknown_source(facts):
    known = {'main', 'show', 'system', *written_islands(facts.top), *declared_names(facts.top)}
    for node, line, name, output in sources_named(facts):
        if name not in known and not from_outside(node, name, facts):
            yield Finding('E-PORT-03', line, f'{name} gibt es nicht')
```
