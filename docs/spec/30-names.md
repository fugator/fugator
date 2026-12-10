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
    if binds_form(node, names, facts):
        return                                           # NR-38, below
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

![[LET-08]]

![[NR-31]]

![[NR-38]]

Bindet ein `let` oder ein `fn` einen Namen, der wie eine Form heißt, hält der Prüfer an und liest darin nichts weiter. Als Namen von Formen zählen die Formen aus kern 1.1 mit `catch` und `frame`, die Köpfe der Umschreibungen aus kern 1.2 und `try` aus dem Nachtrag zu kern 1.1:

```python
FORM_NAMES = ('module', 'use', 'defop', 'defrecord', 'defenum', 'definterface', 'instance', 'defisland',
              'fn', 'let', 'if', 'match', 'for-each', 'prev', 'reset-when', 'every-when', 'catch', 'frame',
              'when', 'hold-when', 'every', 'xfade', 'derive', '|>', 'try')


def binds_form(node, names, facts):
    """Where the model stops: a let or fn that binds the name of a form (NR-38)."""
    bound = [n for n in names if n.text in FORM_NAMES]
    for n in bound:
        leave_open(facts, 'NR-38', f'{node.items[0].text} in Zeile {node.line} bindet {n.text}, den Namen einer Form')
    return len(bound) > 0
```

## Kreise

Über einen Kreis, der durch den Aufruf eines `defop` läuft, urteilt [[DEFOP-05]] statt [[CYCLE-01]]. Dafür trägt das spätere Kapitel eine Funktion in `ELSEWHERE` ein; sie sagt, ob eine andere Regel über diesen Kreis urteilt.

```python
ELSEWHERE = []    # functions(group, facts) -> True where a later rule judges this circle (chapter 52)
```

![[CYCLE-01]]

![[CYCLE-02]]

## Wert

![[LET-05]]

![[LET-12]]

> [!missing] effects
> Das Modell kennt keine Wirkung und keinen Typ `Unit`. Ein Körper mit mehr als einem Ausdruck ist deshalb nicht bestimmt; was für ihn gilt, sagen [[LET-12]] und das Kapitel [[62-effects]].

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
