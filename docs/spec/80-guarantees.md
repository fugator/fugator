---
type: chapter
title: "Zusagen und Annahmen"
status: draft
date: 2026-12-04
needs:
  - "[[00-foundations]]"
  - "[[10-reading]]"
  - "[[20-expressions]]"
  - "[[60-islands]]"
---
# Zusagen und Annahmen

Eine Zusage ist ein Satz über alle Programme oder alle Abläufe. Sie kann scheitern, obwohl jede Regel für sich stimmt. Hier steht zu jeder der Satz und eine Funktion, die an einem einzelnen Fall sagt, ob er hält. Die Fälle legen die Treiber unter `model/drivers/` vor: alle kleinen, oder zufällige.

Eine Annahme ist ein Satz über das, was außerhalb der Regeln liegt: fremder Code, Rechner, GPU. Aus den Regeln lässt sie sich nicht zeigen; jemand löst sie ein, und sie wird gemessen. Jede Zusage nennt die Annahmen, auf denen sie ruht.

## Annahmen

![[AN-01]]

![[AN-02]]

## Zusagen

![[ZS-10]]

![[ZS-19]]

## Zusagen über ganze Programme

Manche Zusagen vergleichen zwei Programme: eines, das ein Ausdruck `p` ist, und eines, in dem eine Form um `p` steht, die nach ihren Regeln nichts ändert oder alles um einen Tick verschiebt. Solche Zusagen sprechen über ganze Programme (`'program'`). Ihre Funktion bekommt `p` und eine Funktion, die ein Programm beurteilt, in dem ein anderer Ausdruck an der Stelle von `p` steht; eine Definition vor `p` bleibt davor stehen. Ein Urteil ist `('error', Codes)` mit den Codes aller Befunde, `('determined', (Codes, Werte))` mit den Codes der Befunde und den Werten der ersten Ticks, oder `('open', Halt)`, wo das Modell anhält. Der Treiber `small.py` legt diesen Zusagen jedes kleine Programm vor, das einen Fehler oder Werte bekommt.

"Dieselben Werte und Fehler" heißt: Hat eines der beiden Programme einen Fehler, hat das andere einen mit denselben Codes, gleich wie oft jeder vorkommt; sonst gibt es in jedem Tick denselben Wert, auf das Bit wie bei [[ZS-10]]. Befunde, die keine Fehler sind, zählen nicht. Hält das Modell an einem der beiden an, gibt es nichts zu vergleichen, und der Fall hält. Ob ein Name in `p` vorkommt, sagt ein Blatt von `p`, das so heißt.

```python
def same(seen, got):
    """Whether two verdicts give the same values and errors; where one of them stops, there is nothing to compare."""
    if 'open' in (seen[0], got[0]):
        return True
    if 'error' in (seen[0], got[0]):
        return seen[0] == got[0] and set(seen[1]) == set(got[1])
    return repr(seen[1][1]) == repr(got[1][1])


def occurs(name, text):
    """Whether a leaf of the program is this name."""
    def leaves(node):
        return (node.text,) if isinstance(node, Atom) else tuple(t for item in node.items for t in leaves(item))
    return any(name in leaves(tree) for tree in read(text))
```

![[ZS-20]]

![[ZS-21]]

![[ZS-22]]

![[ZS-23]]

![[ZS-24]]
