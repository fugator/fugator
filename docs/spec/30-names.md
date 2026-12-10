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

![[LET-04]]

Ob ein Name, der gilt, ohne dass das Programm ihn bindet ([[20-expressions]]), ein äußerer Name im Sinn von [[LET-06]] ist, fragt [[NR-31]]. Steht ein solcher Name, wo ein `let` denselben Namen bindet, die Bindung aber noch nicht sichtbar ist, weiß der Prüfer nicht, welche Bindung der Name meint, und keine Regel kann seine Aufzeichnungen beurteilen. Er hält dort für das ganze Programm an:

```python
def built_in_before_binding(facts):
    """Where the model stops: a name that holds without a binding, while a binding of the same name is not yet visible."""
    for use in facts.uses:
        if use.how == 'forward' and (use.name in BUILT_IN or use.name in OPERATORS):
            open_question('NR-31', f'{use.name} in Zeile {use.line} gilt ohne Bindung, und die Bindung desselben Namens ist dort noch nicht sichtbar')


AFTER_WALK.append(built_in_before_binding)
```

![[NR-31]]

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
