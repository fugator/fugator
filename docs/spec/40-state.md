---
type: chapter
title: "Zustand"
status: draft
date: 2026-12-04
needs:
  - "[[00-foundations]]"
  - "[[10-reading]]"
  - "[[20-expressions]]"
  - "[[30-names]]"
---
# Zustand: `prev`

## Die Form

![[PREV-01]]

Eine Ausnahme macht [[PREV-13]] in [[61-ports]]: Ein `prev` über Events ist `E-ZUSTAND-01`, denn Events leben einen Tick.

## Umschreibungen

![[REWRITE-01]]

![[REWRITE-02]]

`(prev x start :reset c)`, `hold-when` und `|>` schreibt der Leser aus, bevor ein Prüfer den Text sieht: An ihrer Stelle steht dann der Baum, für den sie stehen, und jede Regel sieht nur ihn. Er tut es, sobald die Namen der Module feststehen (`written_out` in [[70-modules]]), und lässt stehen, was eine Bindung verdeckt. Eine Kette schreibt er schon vorher aus, wenn er die Namen der Module liest (`modules_read`): Was ein Wort nennt, hängt an seiner Stelle im Aufruf, etwa `p/hell` in `(|> p/hell (control))`.

```python
REWRITES = {}             # head -> function(node, a letter for each hold-when and each try with :hold that stands around, and one more) giving the tree a rewriting stands for; None where it is written otherwise
```

![[PREV-15]]

![[PREV-16]]

![[REWRITE-03]]

![[REWRITE-04]]

## Die Zelle

![[PREV-02]]

![[PREV-03]]

![[PREV-04]]

![[PREV-14]]

![[PREV-05]]

## Der Startwert

![[PREV-06]]

![[PREV-09]]

![[PREV-10]]

![[PREV-11]]

![[PREV-07]]

![[PREV-08]]

![[PREV-12]]

![[PREV-17]]

![[NR-11]]

Liegt ein Startwert in einem anderen und hat der innere eigenen Zustand, liegt dieser Zustand in beiden; ebenso bei einem `fn` in einem `fn` ([[50-fn]]). Dann bekommt jede Stelle ihren Befund ([[PURE-09]], [[ADR-0069]]). Wo es mehr als eine ist, nennt jeder Befund seine Stelle: die wievielte sie ist und die Zeile der Form, zu der sie gehört, des `fn` oder des `prev`, dessen Startwert sie ist. Die Regeln über Startwert und `fn` melden dafür hier:

```python
def per_place(facts, places, line, code, text):
    """The finding at this line once for each place it lies in (PURE-09, ADR-0069); where there is more than one,
    each finding names its place."""
    for k, place in enumerate(places, 1):
        yield Finding(code, line, text if len(places) == 1 else f'{text}; Stelle {k} von {len(places)}, an der Form in Zeile {place.line}')
```

## Zustand in Formen späterer Kapitel

Zustand hat nicht nur `prev`: Auch ein Operator der Bibliothek mit Zustand trägt Zellen, und eine Form späterer Kapitel kann einen Zweig haben, in dem `(entered?)` steht, ohne dass der Text es hinschreibt. Wo eine solche Stelle im Programm steht, sagt das Kapitel der Form; die Regeln über `fn`, Startwert, `:key`, `:init` und den Zustand eines Operators fragen hier nach ihnen, denn sie stehen in früheren Kapiteln ([[63-transitions]], [[44-every-when]]).

```python
CELLS = []                # functions(facts) -> [(node, what)]: where a form of a later chapter has state that no prev, every-when or (entered?) of the text shows (chapters 44, 63)


def library_cells(facts):
    """Each place where a form of a later chapter has state: (node, what it is)."""
    return [entry for cells in CELLS for entry in cells(facts)]


WAYS = []                 # functions(node, k, facts) -> where the lack of a value in part k of a form of a later chapter leads (way_on in chapter 88); None for any other form (chapter 91)
SEEN_LATE = [':blend']    # the keywords of a call behind which only the run may show one that fails it (DRAW-96; may_lack in chapter 88); chapter 96 adds its own
STAYS = []                 # functions(facts) -> [Stays]: what stays as it was, or does not happen, where a value lacks (chapters 88, 91)


@dataclass(frozen=True)
class Stays:
    path: tuple               # the expression that gives it its value, or the form it belongs to
    name: str
    kind: str                 # 'cell', 'effect' or 'events'
    of_form: bool = False     # does it stay where any part of the form lacks, not only where its value does?
```

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert (`{}` steht für einen Ausdruck):

```small
(prev x {})
(prev y {})
(prev {} {})
```
