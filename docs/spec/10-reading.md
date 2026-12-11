---
type: chapter
title: "Lesen"
status: draft
date: 2026-12-04
needs:
  - "[[00-foundations]]"
---
# Lesen

Aus dem Text wird ein Baum. Mehr tut dieses Kapitel nicht: Es kennt keine Form und keinen Namen.

## Der Baum

Ein Blatt ist ein Stück Text ohne Leerraum und Klammern; nur ein String ([[READ-05]]) darf beides enthalten, denn er reicht von Anführungszeichen zu Anführungszeichen. Ein Knoten ist eine Klammer mit ihrem Inhalt. Beide kennen ihre Zeile und ihren Ort.

Der Ort ist der Weg von der Wurzel: die Nummern der Kinder, durch die man zum Knoten kommt. Innerhalb einer Fassung des Programms ist das die Identität eines Kontexts. Wie Kontexte über Fassungen hinweg zugeordnet werden, regelt der Swap (E16) und steht nicht hier.

```python
@dataclass(frozen=True)
class Atom:
    text: str
    line: int
    path: tuple = ()


@dataclass(frozen=True)
class Seq:
    open: str           # '(' or '[' or '{'
    items: tuple
    line: int
    path: tuple = ()


CLOSING = {'(': ')', '[': ']', '{': '}'}


class ReadError(Exception):
    def __init__(self, line, text):
        super().__init__(text)
        self.line = line


def placed(node, path):
    """The same tree; every node knows its way from the root."""
    if isinstance(node, Atom):
        return Atom(node.text, node.line, path)
    return Seq(node.open, tuple(placed(item, path + (i,)) for i, item in enumerate(node.items)), node.line, path)


def text_of(node):
    if isinstance(node, Atom):
        return node.text
    return node.open + ' '.join(text_of(item) for item in node.items) + CLOSING[node.open]
```

![[READ-01]]

![[READ-04]]

![[READ-02]]

## Blätter

![[READ-03]]

![[READ-05]]

![[READ-10]]

![[READ-06]]

![[READ-07]]

![[READ-08]]

![[READ-09]]

![[READ-11]]

![[NR-14]]

![[NR-29]]

![[NR-43]]

![[NR-51]]
