---
type: rule
id: PORT-18
title: "Ein Ausgang, den es nicht gibt"
status: decided
decisions:
  - "[[ADR-0056]]"
  - "[[ADR-0090]]"
  - "[[ADR-0113]]"
diagnostic: E-PORT-03
---
# PORT-18 Ein Ausgang, den es nicht gibt

> Liest ein Programm mit `port` einen Ausgang einer Island, den es nicht gibt, ist es `E-PORT-03`.

Aus Z11 ([[ADR-0056]]), mit `brainstorming/nd-abschluss.md` Zeile 379: „Liest ein Programm etwas, das es nicht gibt, ist das ein Fehler beim Übersetzen, und der Swap wird abgelehnt.“ `show` ist eine Island ([[PORT-24]]); ihre Ausgänge sind die Controls und Trigger des Programms, und `(control c)` liest wie `(port show c)` ([[PORT-26]]). Ein Control, das das Programm nicht deklariert, ist darum `E-PORT-03`, mit `port` wie mit `control` (Z1 in [[ADR-0090]]). Einen Ausgang eines Geräts, den es nicht gibt, meldet [[SRC-02]]. Ist der erste Name weder eine Island des Programms noch `show`, ein Gerät oder ein Trigger, hält das Modell am Kasten `sources`: Er kann ein Gerät einer anderen Art oder eine Deklaration nennen. Eine Island eines anderen Moduls des Programms ist eine Island des Programms ([[MOD-14]]); kann der Name aus einem Modul der Bibliothek kommen ([[LIB-01]]), hält das Modell ebenso am Kasten `sources`. Ein Modul, das weder im Programm steht noch zur Bibliothek gehört, ist `E-MODUL-01` ([[MOD-46]]), und einen Namen hinter `show`, den es bringen kann, auch ein Control, meldet der Prüfer nicht ([[MOD-52]]).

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

Ein `use` eines Moduls der Bibliothek bringt ohne `:as` keinen Namen ([[MOD-06]]), also auch kein Control:

```fuga finding=E-PORT-03@2
(use core show)
(control hell :init 0.0)
```

Ein Modul, das weder im Programm steht noch zur Bibliothek gehört, ist `E-MODUL-01` ([[MOD-46]]); ein Control, das es bringen könnte, meldet der Prüfer nicht ([[MOD-52]]):

```fuga finding=E-MODUL-01@1
(use farben)
(control hell :init 0.0)
```

Steht im selben Aufruf ein anderer Name, den das Modul nicht sieht ([[MOD-13]]), ist das ein zweiter Fehler; hier sieht `haupt` den Operator `mitte` nicht, und ein Control `hell` gibt es nicht:

```fuga finding=E-NAME-07@3,E-PORT-03@3
(module haupt)
(use pult :only [eins])
(control hell :init mitte)
;; ---
(module pult)
(defop eins [] -> Int 1)
(defop mitte [] -> Float 0.5)
```

## Modell

```python
@rule('PORT-18')
def no_such_output(facts):
    heads = island_heads(facts.top)
    for node in facts.notes.get('port-reads', []):
        (q, n), pairs = read_parts(node, 2)
        if (q.text in heads or q.text in ('main', 'show')) and output_of(heads, q.text, n.text) is None and not from_show_outside(q.text, node, n.text, facts):
            yield Finding('E-PORT-03', node.line, f'die Island {q.text} hat keinen Ausgang {n.text}')
    for node in facts.notes.get('control-reads', []):
        (c,), pairs = read_parts(node, 1)
        if output_of(heads, 'show', c.text) is None and not from_show_outside('show', node, c.text, facts):
            yield Finding('E-PORT-03', node.line, f'show hat kein Control {c.text}')


def from_show_outside(island, node, name, facts):
    """A name after show that a module outside the program and the library may bring: no finding (MOD-52); the use
    of that module is E-MODUL-01 already (MOD-46). Nor has a name with a prefix that is E-NAME-07 a second one."""
    return island == 'show' and from_outside(node, name, facts)
```
