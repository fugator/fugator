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

Ein Blatt ist ein Stück Text ohne Leerraum und Klammern; nur ein String ([[READ-05]]) darf beides enthalten, denn er reicht von Anführungszeichen zu Anführungszeichen. Welcher Leerraum Blätter trennt, sagen [[READ-16]] und [[READ-17]]. Ein Knoten ist eine Klammer mit ihrem Inhalt. Beide kennen ihre Zeile und ihren Ort.

Der Ort ist der Weg von der Wurzel: die Nummern der Kinder, durch die man zum Knoten kommt. Innerhalb einer Fassung des Programms ist das die Identität eines Kontexts. Wie Kontexte über Fassungen hinweg zugeordnet werden, regelt der Swap (E16) und steht nicht hier.

Ein Text kann ein Programm aus mehreren Modulen schreiben; wie der Leser daraus die Bäume eines Programms macht, sagt [[70-modules]] (`PROGRAMS`). Danach schreibt er manches um, bevor der Prüfer es liest: jedes `cond` ([[36-cond]]), den bloßen Namen eines Operators der Bibliothek ([[73-library]]) und jeden Aufruf eines eigenen Rechenzeichens ([[84-own-signs]]).

```python
@dataclass(frozen=True)
class Atom:
    text: str
    line: int
    path: tuple = ()


class Prefixed(Atom):
    """A name that stood behind the prefix of a module (MOD-21): what a form binds does not hide it (chapter 70)."""


class OfLibrary(Prefixed):
    """One of a module of the library: a defop or a method of the program does not hide it either."""


@dataclass(frozen=True)
class Beside(Atom):
    """A word that no text writes: what the reader puts behind it in a form, no text shows (chapter 95)."""
    step: str = ''            # how a call site goes there (chapter 75)


@dataclass(frozen=True)
class Seq:
    open: str           # '(' or '[' or '{'
    items: tuple
    line: int
    path: tuple = ()


CLOSING = {'(': ')', '[': ']', '{': '}'}
PROGRAMS = []             # functions(text, trees) -> the trees of the program that the text writes (chapters 36, 70 and 84)
WHOLE = []                # functions(trees) -> the program with what the reader writes out last; it depends on the whole program, so that a line of the script is read so only beside it (chapter 84)
AS_WRITTEN = []           # functions(node) -> the name that stood where the reader wrote this node, None where they do not know it (chapter 73)
ANEW = []                 # functions(trees, out, now) told that the reader wrote a program anew: its trees before and after, and for the place of each part before its place now (chapter 70)


class ReadError(Exception):
    def __init__(self, line, text):
        super().__init__(text)
        self.line = line


def placed(node, path):
    """The same tree; every node knows its way from the root."""
    if isinstance(node, Beside):
        return Beside(node.text, node.line, path, node.step)
    if isinstance(node, Atom):
        return type(node)(node.text, node.line, path)
    return Seq(node.open, tuple(placed(item, path + (i,)) for i, item in enumerate(node.items)), node.line, path)


def moves(node, path):
    """(the place of each part of the tree before, its place now) where the tree now stands at this place."""
    yield node.path, path
    for i, item in enumerate(getattr(node, 'items', ())):
        yield from moves(item, path + (i,))


def written_anew(trees, written):
    """The program with these trees in place of its own, each part at its new place, one that stands there twice at the first."""
    now = {}
    for k, tree in enumerate(written):
        for before, after in moves(tree, (k,)):
            now.setdefault(before, after)
    out = type(trees)(placed(tree, (k,)) for k, tree in enumerate(written))
    for note in ANEW:
        note(trees, out, now)
    return out


def text_of(node, written=lambda atom: atom.text):
    if isinstance(node, Atom):
        return written(node)
    for name in (named(node) for named in AS_WRITTEN):
        if name is not None:
            return written(name)
    return node.open + ' '.join(text_of(item, written) for item in as_the_text(node)) + CLOSING[node.open]


def ways_beside(path, trees):
    """How much of this way leads to what stands beside a form, for each time it goes there, from outside in."""
    node, out = trees[path[0]], []
    for i, k in enumerate(path[1:], 1):
        if k and isinstance(node.items[k - 1], Beside):
            out.append(i + 1)
        node = node.items[k]
    return out


def as_the_text(node):
    """What stands in a form without what the reader put there behind it (Beside)."""
    return node.items[:next((k for k, item in enumerate(node.items) if isinstance(item, Beside)), len(node.items))]


def as_code(node):
    """The text of a tree, to compare it with another as code: a name behind a prefix is not the same without one (MOD-21),
    so a ; stands before it, which no name of a program holds."""
    return text_of(node, lambda atom: ';' * isinstance(atom, Prefixed) + atom.text)
```

![[READ-01]]

![[READ-04]]

![[READ-02]]

![[READ-16]]

![[READ-17]]

![[READ-19]]

![[READ-24]]

![[READ-25]]

## Blätter

![[READ-03]]

![[READ-05]]

![[READ-10]]

![[READ-12]]

![[READ-18]]

![[READ-06]]

![[READ-07]]

![[READ-08]]

![[READ-13]]

![[READ-14]]

![[READ-22]]

![[READ-15]]

![[READ-26]]

![[READ-09]]

![[READ-11]]

![[NR-14]]

![[NR-29]]

![[NR-43]]

![[READ-20]]

![[READ-21]]

![[READ-23]]

![[NR-51]]

![[NR-53]]

![[NR-63]]

> [!missing] unicode
> Welche Zeichen Unicode als Ziffer führt ([[READ-13]], [[READ-15]], [[READ-22]]), weiß das Modell nur aus den Tabellen seines Python, und die kennen nur eine Fassung von Unicode. Beginnt ein Blatt, auch nach einem Minus oder einem anderen Minuszeichen ([[READ-22]]), mit einem Zeichen jenseits von ASCII, das dieses Python nicht drucken kann, kann es ein Zeichen sein, das erst eine neuere Fassung als Ziffer führt; dort ist das Programm nicht bestimmt. Ohne die Tabellen unterscheidet das Modell ein solches Zeichen nicht von Steuer-, Format- und privaten Zeichen, die Unicode nie als Ziffer führt, und hält auch an ihnen an. Dasselbe gilt für die Operatoren, die Unicode nach einem Zeichen eines Texts fragen ([[TEXT-31]], [[TEXT-29]]).
