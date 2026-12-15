---
type: rule
id: ISLAND-09
title: "Der Kopf einer Island"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: E-FORM-03
implementation: "der Scanner von `defisland` in [[60-islands]] legt mit `head_fault` ([[ISLAND-14]]) einen falsch geschriebenen Kopf zu den Formen, die [[FORM-01]] mit `E-FORM-03` meldet"
---
# ISLAND-09 Der Kopf einer Island

> Der Kopf einer Island ist ihr Name und danach Paare aus einem Schlüsselwort und seinem Wert in beliebiger Folge; jedes Schlüsselwort steht höchstens einmal, und `:tick` muss dabei sein.

Aus F1 ([[ADR-0056]]), Satz N1. `kern.md` 2 Nr. 8 zeigt die Form an einem Beispiel: "`(defisland name :tick 120 :in [(n Typ :from quelle)] :out [(n Typ)] körper)`". Nach dem Kopf kommt der Körper. Die Folge der Paare trägt keine Bedeutung: Weil jedes Schlüsselwort nur einmal steht, ist ein Kopf in jeder Folge eindeutig. Welche Schlüsselwörter es gibt, sagen [[ISLAND-10]] bis [[ISLAND-13]] und [[PORT-01]]; was gegen diesen Satz verstößt, meldet der Prüfer nach [[ISLAND-14]].

Hier steht `:out` vor `:tick`. Die Island `a` sendet in jedem ihrer Ticks 1; `main` liest es ([[PORT-03]]) und hat vor der ersten Nachricht den Startwert 0 ([[PORT-06]]):

```fuga clean value=0,1,1
(defisland a :out [(n Int :init 0)] :tick 120
  (send 1 -> n))
(port a n)
```

In der Folge, in der alle Köpfe in Korpus, Probe und Szenarien stehen, ist es dieselbe Island:

```fuga clean value=0,1,1
(defisland a :tick 120 :out [(n Int :init 0)]
  (send 1 -> n))
(port a n)
```

Der Körper ist eine Folge nach [[LET-05]] (F1 Folge 4): Vor dem letzten Ausdruck steht, was den Typ `Unit` hat. Zwei `send` hintereinander sind gültig, und `main` liest das zweite ([[PORT-12]]); eine Zahl davor meldet der Prüfer mit `E-TYP-08` ([[LET-12]]):

```fuga clean value=0,2,2
(defisland a :tick 120 :out [(n Int :init 0)]
  (send 1 -> n)
  (send 2 -> n))
(port a n)
```

```fuga finding=E-TYP-08@2
(defisland a :tick 120 :out [(n Int :init 0)]
  1
  (send 1 -> n))
```

Steht vorn kein Name, fehlt einem Schlüsselwort sein Wert oder fehlt nach dem Kopf der Körper, ist es keine Island, und der Prüfer meldet `E-FORM-03` ([[FORM-01]]):

```fuga finding=E-FORM-03@1
(defisland 5 :tick 120 1)
```

```fuga finding=E-FORM-03@1
(defisland a :tick)
```

```fuga finding=E-FORM-03@1
(defisland a :tick 120)
```

Auch so ist `a` eine Island des Programms. Wer von ihr liest, liest nicht von einer Quelle außerhalb, und das Modell hält dort nicht am Kasten `sources` ([[61-ports]]):

```fuga finding=E-FORM-03@1
(defisland a)
(port a n)
```

## Modell

Ein Kopf ist gültig geschrieben, wenn nach dem Namen Paare stehen und danach der Körper mit mindestens einem Ausdruck, wie bei jeder Form mit Körper. Ob jedes Schlüsselwort höchstens einmal steht und `:tick` dabei ist, prüft `words_fault`; was sonst am Kopf falsch sein kann, [[ISLAND-14]].

```python
@dataclass(frozen=True)
class Head:
    """A defisland as it is written: its name, its pairs in their order and its body."""
    name: object
    pairs: tuple          # (keyword, value)
    body: tuple

    def get(self, word):
        return next((value for key, value in self.pairs if key.text == word), None)


def island_head(node):
    """The head and the body of a defisland; None where it is not a name, then pairs, then a body."""
    rest = list(node.items[1:])
    if not rest or not is_name(rest[0]):
        return None
    name, rest, pairs = rest[0], rest[1:], []
    while rest and is_keyword(rest[0]):
        if len(rest) == 1:
            return None
        pairs.append((rest[0], rest[1]))
        rest = rest[2:]
    if not rest:
        return None
    return Head(name, tuple(pairs), tuple(rest))


def words_fault(head):
    """A keyword that stands twice, or :tick missing."""
    words = [key.text for key, value in head.pairs]
    twice = next((w for w in words if words.count(w) > 1), None)
    if twice:
        return f'{twice} steht zweimal im Kopf der Island {head.name.text}'
    if ':tick' not in words:
        return f'der Kopf der Island {head.name.text} hat kein :tick'
    return None
```
