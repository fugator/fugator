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

Ob ein Name, der gilt, ohne dass das Programm ihn bindet ([[20-expressions]]), ein äußerer Name im Sinn von [[LET-06]] ist, fragt [[NR-31]]. Die Antwort ändert ein Urteil nur, wo ein solcher Name steht, bevor ein `let` denselben Namen bindet, und weiter außen noch keine Bindung desselben Namens sichtbar ist; bei einem `prev` darf weiter außen gar keine stehen. Dort liest der Prüfer das Programm ein zweites Mal, als bände ein `let` um das ganze Programm jeden solchen Namen. Die erste Lesart ist die von Antwort 3 der Frage, die zweite die von Antwort 1. Ein Befund gilt, wenn beide Lesarten ihn gleich haben ([[90-program]]), und die Frage bleibt offen:

```python
def built_in_around(facts):
    """NR-31: where a name that holds without a binding stands before its binding in a let, read it also as bound around the program."""
    held = BUILT_IN | LIBRARY | set(OPERATORS)
    before = [use for use in facts.uses if use.how == 'forward' and use.name in held]
    for use in before:
        leave_open(facts, 'NR-31', f'{use.name} in Zeile {use.line} gilt ohne Bindung, und die Bindung desselben Namens ist dort noch nicht sichtbar')
    if not before:
        return None
    return (Frame([Binding(name, None, None, i) for i, name in enumerate(sorted(held))], len(held)),)


READINGS.append(built_in_around)
```

Unter einem Kopf, den das Modell nicht kennt, liest der Prüfer in der zweiten Lesart nichts ([[ADR-0010]]). Einen Fehler darunter meldet er dann nicht, auch wenn er unter jeder Antwort gälte, etwa `E-NAME-02` in `(let [a (count (let [b 1 b 2] b)) count 5] a)`.

![[NR-31]]

## Kreise

Über einen Kreis, der durch den Aufruf eines `defop` läuft, urteilt [[DEFOP-05]] statt [[CYCLE-01]]. Dafür trägt das spätere Kapitel eine Funktion in `ELSEWHERE` ein; sie sagt, ob eine andere Regel über diesen Kreis urteilt.

```python
ELSEWHERE = []    # functions(group, facts) -> True where a later rule judges this circle (chapter 52)
```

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
