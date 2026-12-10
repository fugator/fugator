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

![[NR-30]]

## Was der Prüfer an einem `let` aufschreibt

Für jedes `let` hält der Prüfer fest, welche Namen es bindet und wie viele davon dort, wo er gerade liest, schon ihren Wert haben. Die Regeln dieses Kapitels lesen daraus.

```python
@dataclass
class Frame:
    bindings: list
    ready: int = 0        # how many of the bindings already have their value


@scanner('let')
def scan_let(node, scope, owner, facts):
    parts = let_parts(node)
    if parts is None:
        facts.malformed.append((node.line, 'let ist nicht als (let [name ausdruck …] körper) geschrieben'))
        return
    names, exprs, body = parts
    if any(is_blank(n) for n in names):
        leave_open(facts, 'NR-30', f'_ an der Stelle eines Namens im let in Zeile {node.line}')
        return
    frame = Frame([Binding(n.text, n.line, node.path, i) for i, n in enumerate(names)])
    facts.bindings.extend(frame.bindings)
    facts.note('lets', frame)
    inner = scope + (frame,)
    for binding, e in zip(frame.bindings, exprs):
        scan(e, inner, binding, facts)
        frame.ready += 1
    for e in body:
        scan(e, inner, owner, facts)
```

## Sichtbarkeit

![[LET-02]]

![[LET-06]]

![[LET-03]]

![[LET-07]]

![[LET-04]]

## Kreise

![[CYCLE-01]]

![[CYCLE-02]]

## Wert

![[LET-05]]

> [!missing] effects
> Das Modell kennt keine Wirkung und keinen Typ `Unit`. Ein Körper mit mehr als einem Ausdruck ist deshalb nicht bestimmt.

```fuga clean open=effects
(let [a 2] a a)
```

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert (`{}` steht für einen Ausdruck):

```small
x
y
(let [x {}] {})
(let [x {} y {}] {})
```
