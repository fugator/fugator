---
type: rule
id: LAG-22
title: "Eine feste Bildrate"
status: decided
decisions:
  - "[[ADR-0181]]"
diagnostic: E-GERAET-02
---
# LAG-22 Eine feste Bildrate

> Eine positive Zahl hinter `:rate` an diesem `Output` legt den Bildtakt fest: so viele Bilder in der Sekunde, auf jedem Bildschirm und auch ohne einen.

Satz B2 ([[ADR-0181]]). „Dieser“ ist der, dessen Bilder `main` sonst zählt ([[LAG-21]]). Auf einem Schirm mit 144 Bildern rechnet `main` hier 60-mal, und ohne Schirm, wie in `run`, 30-mal:

```fuga clean value=0,1,2
(Venue Foyer (Output wand :display 1 :rate 60))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int (* 60.0 (seconds now)))
;; @ 0 wand :shows 144
```

```fuga clean value=0,1,2
(Venue Foyer (Output wand :display 1 :rate 30))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(round-int (* 30.0 (seconds now)))
```

Das geht weiter als [[ISLAND-23]] („ohne Bildschirm mit festem Takt 60“): Sonst rechnete `run` eine Show mit `:rate 30` anders als die Wand.

Steht dort etwas anderes als eine positive Zahl, oder steht `:rate` an einem anderen `Output`, wo es nichts bewirkt, ist es `E-GERAET-02`, wie jeder falsche Wert an einem Ausgang ([[DEVICE-22]]):

```fuga finding=E-GERAET-02@1
(Venue Foyer (Output wand :display 1 :rate 0))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
```

```fuga finding=E-GERAET-02@2,E-GERAET-02@3
(Venue Foyer
  (Output wand :display 1 :rate :display)
  (Output boden :display 2 :rate 30))
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
(output boden (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
```

Neben einem Loch ist noch offen, welcher `Output` der erste wird ([[FIND-17]]):

```fuga unfinished=4
(Venue Foyer
  (Output wand :display 1)
  (Output boden :display 2 :rate 30))
_
(output wand (generate (pixels 1 1) (fn [p] (rgb 0.0 0.0 0.0))))
```

## Modell

```python
def rate_written(target, trees):
    """What stands behind :rate at this output; None where nothing does."""
    sink = island_heads(trees).sinks.get(target)
    return option(read_parts(sink.node, 1)[1], ':rate') if sink is not None and sink.node is not None else None


def is_rate(written):
    return is_number(written) and number_of(written) > 0


@rule('LAG-22')
def rate_of_the_first(facts):
    first, open_yet = first_output(facts.top), any(is_blank(n) for tree in facts.top for n in inside(tree))
    for node in facts.notes.get('venues', []):
        written = rate_written(node.items[1].text, facts.top) if node.items[0].text == 'Output' else None
        if written is None or is_blank(written):
            continue
        if not is_rate(written):
            yield Finding('E-GERAET-02', node.line, f'hinter :rate steht eine Zahl über 0, nicht {text_of(written)}')
        elif node.items[1].text != first and not open_yet:
            yield Finding('E-GERAET-02', node.line, f':rate gibt den Bildtakt nur am ersten Output, an den main schreibt, nicht an {node.items[1].text}')
```
