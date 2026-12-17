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

Aus Z11 ([[ADR-0056]]), mit `brainstorming/nd-abschluss.md` Zeile 379: „Liest ein Programm etwas, das es nicht gibt, ist das ein Fehler beim Übersetzen, und der Swap wird abgelehnt.“ Ist der erste Name keine Island des Programms, hält das Modell am Kasten `sources`: Er kann ein Gerät oder eine Deklaration nennen. Eine Island eines anderen Moduls des Programms ist eine Island des Programms ([[MOD-14]]); kann der Name aus einem Modul der Bibliothek kommen ([[LIB-01]]), hält das Modell ebenso am Kasten `sources`, und ein Modul, das weder im Programm steht noch zur Bibliothek gehört, ist `E-MODUL-01` ([[MOD-46]]).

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

## Modell

```python
@rule('PORT-18')
def no_such_output(facts):
    heads = island_heads(facts.top)
    for node in facts.notes.get('port-reads', []):
        (q, n), pairs = read_parts(node, 2)
        if (q.text in heads and q.text != 'show' or q.text == 'main') and output_of(heads, q.text, n.text) is None:
            yield Finding('E-PORT-03', node.line, f'die Island {q.text} hat keinen Ausgang {n.text}')
```
