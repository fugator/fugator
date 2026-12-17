---
type: rule
id: PORT-18
title: "Ein Ausgang, den es nicht gibt"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: E-PORT-03
---
# PORT-18 Ein Ausgang, den es nicht gibt

> Liest ein Programm mit `port` einen Ausgang einer Island, den es nicht gibt, ist es `E-PORT-03`.

Aus Z11 ([[ADR-0056]]), mit `brainstorming/nd-abschluss.md` Zeile 379: „Liest ein Programm etwas, das es nicht gibt, ist das ein Fehler beim Übersetzen, und der Swap wird abgelehnt.“ `show` ist eine Island ([[PORT-24]]); ihre Ausgänge sind die Controls und Trigger des Programms, und `(control c)` liest wie `(port show c)` ([[PORT-26]]). Ein Control, das das Programm nicht deklariert, ist darum `E-PORT-03`, mit `port` wie mit `control` (Z1 in [[ADR-0090]]). Einen Ausgang eines Geräts, den es nicht gibt, meldet [[SRC-02]]. Ist der erste Name weder eine Island des Programms noch `show`, ein Gerät oder ein Trigger, hält das Modell am Kasten `sources`: Er kann ein Gerät einer anderen Art oder eine Deklaration nennen. Eine Island eines anderen Moduls des Programms ist eine Island des Programms ([[MOD-14]]); wo der Name aus einem Modul kommen kann, das nicht im Programm steht, hält das Modell am Kasten `library-modules` ([[70-modules]]), auch an einem Control.

Der Fall F41 der Probe, ohne `module`, `use`, `output` und `fill`; die Probe meldet: „Island 'welt' hat keinen Ausgang 'zahlen'. Es gibt: zahl.“

```fuga finding=E-PORT-03@4
(defisland welt :tick 120
  :out [(zahl Float :init 0.0)]
  (send 1.0 -> zahl))
(port welt zahlen)
```

```fuga clean value=0.0,1.0,1.0
(defisland welt :tick 120
  :out [(zahl Float :init 0.0)]
  (send 1.0 -> zahl))
(port welt zahl)
```

`kinect` ist keine Island des Programms:

```fuga clean open=sources
(port kinect bodies)
```

`show` hat kein Control `hell`, mit `port` wie mit `control`:

```fuga finding=E-PORT-03@2
(Control helligkeit :default 0.5)
(port show hell)
```

```fuga finding=E-PORT-03@2
(Control helligkeit :default 0.5)
(+ 1.0 (control hell))
```

Hier nennt `use` ein Modul, das nicht im Programm steht; es könnte ein Control `hell` bringen:

```fuga clean open=library-modules
(use core show)
(control hell :init 0.0)
```

## Modell

```python
@rule('PORT-18')
def no_such_output(facts):
    heads = island_heads(facts.top)
    for node in facts.notes.get('port-reads', []):
        (q, n), pairs = read_parts(node, 2)
        if (q.text in heads or q.text in ('main', 'show')) and output_of(heads, q.text, n.text) is None and not from_show_outside(q.text, node, facts):
            yield Finding('E-PORT-03', node.line, f'die Island {q.text} hat keinen Ausgang {n.text}')
    for node in facts.notes.get('control-reads', []):
        (c,), pairs = read_parts(node, 1)
        if output_of(heads, 'show', c.text) is None and not from_show_outside('show', node, facts):
            yield Finding('E-PORT-03', node.line, f'show hat kein Control {c.text}')


def from_show_outside(island, node, facts):
    """A name after show that a module outside the program may bring: the model stops there (box library-modules)."""
    if island == 'show' and from_outside(node, facts):
        leave_open(facts, 'library-modules', f'ein Control oder Trigger in Zeile {node.line}, den ein Modul außerhalb des Programms bringen kann')
        return True
    return False
```
