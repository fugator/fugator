---
type: chapter
title: "Namen und let"
status: draft
date: 2026-12-04
needs:
  - "[[00-foundations]]"
  - "[[10-reading]]"
  - "[[20-expressions]]"
---
# Namen und `let`

## Schreibweise

![[LET-01]]

![[LET-13]]

![[LET-14]]

![[LET-09]]

![[LET-16]]

![[LET-15]]

![[NR-30]]

![[NR-42]]

## Was der Prüfer an einem `let` aufschreibt

Für jedes `let` hält der Prüfer fest, welche Namen es bindet und bis zu welcher Position sie dort, wo er gerade liest, schon ihren Wert haben. Die Regeln dieses Kapitels lesen daraus. An `_` bindet das `let` nichts ([[LET-09]]); den Ausdruck dort liest der Prüfer wie jeden anderen, aber er gehört zu keiner Bindung. Den Körper merkt er sich, wie den jeder Form mit einem Körper, für [[LET-12]].

```python
@dataclass
class Frame:
    bindings: list
    ready: int = 0        # the names before this position already have their value


@scanner('let')
def scan_let(node, scope, owner, facts):
    parts = let_parts(node)
    if parts is None:
        facts.malformed.append((node.line, 'let ist nicht als (let [name ausdruck …] körper) geschrieben'))
        return apart(node, (), scope, owner, facts)
    names, exprs, body = parts
    frame = Frame([bound_as(n, node.path, i) for i, n in enumerate(names) if not is_blank(n)])
    facts.bindings.extend(frame.bindings)
    facts.note('lets', frame)
    inner = scope + (frame,)
    for i, e in enumerate(exprs):
        scan(e, inner, next((b for b in frame.bindings if b.index == i), None), facts)    # at _ no binding owns it
        frame.ready = i + 1
    for e in body:
        scan(e, inner, owner, facts)


def bound_by_let(binding, facts):
    """Does a let bind this name? A method with the name let in an instance binds its parameters and is no let."""
    return any(b is binding for frame in facts.notes.get('lets', []) for b in frame.bindings)
```

## Sichtbarkeit

![[LET-02]]

![[LET-19]]

![[LET-06]]

![[LET-03]]

![[LET-07]]

![[LET-04]]

![[LET-08]]

![[LET-17]]

![[LET-18]]

![[NR-31]]

## Vergebene Namen

![[LET-10]]

![[LET-11]]

![[NR-38]]

## Kreise

Über einen Kreis, der durch den Aufruf eines `defop` läuft, urteilt [[DEFOP-05]] statt [[CYCLE-01]]. Dafür trägt das spätere Kapitel eine Funktion in `ELSEWHERE` ein; sie sagt, ob eine andere Regel über diesen Kreis urteilt.

```python
def names_given(binder):
    """The names a binder of a fn or a for-each gives, as they are written: itself, without the number of a
    module (chapter 70), none for _, and of a vector that takes a pair apart, which the reader has made one name (DATA-04),
    the names in it."""
    if binder.text[:1] == '[':
        return [n for n in binder.text[1:binder.text.index(']')].replace('(', '/').split(' ') if n != '_']
    return [] if is_blank(binder) else [as_code(binder).partition('{')[0]]


def names_twice(binders):
    """(name, line) of each name a binder gives that an earlier one of the same form gives too."""
    given = [names_given(b) for b in binders]
    return [(n.lstrip(';'), b.line) for i, b in enumerate(binders) for n in given[i] if any(n in earlier for earlier in given[:i])]


ELSEWHERE = []    # functions(group, facts) -> True where a later rule judges this circle (chapter 52)
```

![[CYCLE-01]]

![[CYCLE-03]]

![[CYCLE-04]]

![[CYCLE-02]]

![[CYCLE-05]]

## Wert

![[LET-05]]

![[LET-12]]

Was eine Wirkung ist und in welcher Folge die Wirkungen eines Körpers geschehen, sagt das Kapitel [[62-effects]].

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert (`{}` steht für einen Ausdruck):

```small
x
y
(let [x {}] {})
(let [x {} y {}] {})
```

`do` steht nach [[ADR-0061]] nur in Programmen bis 5 Knoten:

```small 5
(do {} {})
```
