---
type: rule
id: LET-12
title: "Vor dem letzten Ausdruck nur Unit"
status: proposed
decisions:
  - "[[ADR-0041]]"
diagnostic: E-TYP-08
---
# LET-12 Vor dem letzten Ausdruck nur `Unit`

> Hat ein Ausdruck vor dem letzten eines Körpers nicht den Typ `Unit`, ist das ein Fehler.

Aus F1, Antwort A ([[ADR-0041]]), als Satz N1. [[LET-05]] sagt von den Ausdrücken vor dem letzten, sie "sind Wirkungen und haben den Typ `Unit`"; dieser Satz macht den Typ zu einer Regel, die der Prüfer durchsetzt. Es kommt auf den Typ an und nicht darauf, ob ein Ausdruck eine Wirkung ist: Ein Aufruf, der eine Wirkung ist und kein `Unit` liefert, ist dort ein Fehler (das letzte Beispiel unten), und `(nothing)` hat den Typ `Unit` und darf dort stehen ([[EFFECT-03]]). Wer etwas rechnet und wegwirft, bekommt einen Fehler. Das gilt für jeden Körper, auch für die Ausdrücke von `main` ([[TICK-06]]). Der Prüfer meldet den Fehler mit `E-TYP-08`; den Code gab der Bau, wie [[ADR-0041]] unter „Offen“ sagt.

Das erste `a` ist ein `Int` vor dem letzten Ausdruck, ein Fehler in Zeile 2:

```fuga finding=E-TYP-08@2
(let [a 2]
  a
  a)
```

Ohne das erste `a` hat der Körper einen Ausdruck, und der Wert ist 2:

```fuga clean value=2,2,2
(let [a 2]
  a)
```

`(nothing)` hat den Typ `Unit` ([[EFFECT-03]]) und darf vor dem letzten Ausdruck stehen; der Wert ist 2:

```fuga clean value=2,2
(let [a 2]
  (nothing)
  a)
```

`(send a -> p)` hat den Typ `Unit` ([[EFFECT-19]]) und darf deshalb vor dem letzten Ausdruck stehen. Den Typ von `send` nennt kein Satz, aber entschiedener Text setzt ihn voraus: Nach der Karte zu F2 geht `(when neu (for-each [x xs] (send x -> p)))`, und das geht nur, wenn `(send x -> p)` den Typ `Unit` hat ([[EFFECT-05]]). Nach dem Satz sendet das Programm in jedem Tick 2 an `p`, und sein Wert ist 2. Ob `main` einen Port `p` hat, den niemand deklariert, ist offen, und dort hält das Modell an (Kasten `main-ports` in [[62-effects]]):

```fuga clean open=main-ports
(let [a 2]
  (send a -> p)
  a)
```

Ein Aufruf von `melde` ist eine Wirkung, weil `melde` ein `emit` enthält ([[EFFECT-01]]), liefert aber ein `Int`. Nach dem Satz ist er vor dem letzten Ausdruck ein Fehler in Zeile 5, obwohl er eine Wirkung ist. Den Fehler meldet der Prüfer; zugleich hält er an `Warn` an, das er nicht kennt, am `emit` und an `system` (Kästen `emit-hint` und `builtin-targets` in [[62-effects]]). Das Beispiel steht deshalb als Python-Sitzung mit der Regel unten:

```pycon
>>> facts = gather(read('(defop melde [(x Int)] -> Int\n  (emit (Warn "melde"))\n  x)\n(let [a 2]\n  (melde 1)\n  a)'))
>>> [(f.code, f.line) for f in unit_before_last(facts)]
[('E-TYP-08', 5)]
>>> [q.split(':')[0] for q in facts.undetermined]
['library', 'emit-hint', 'builtin-targets']
```

## Modell

Typen kennt das Modell noch nicht. Der Prüfer sieht einem Ausdruck deshalb nur an, ob er sicher den Typ `Unit` hat, sicher einen anderen, oder ob er es nicht sagen kann: Eine Zahl und ein Wahrheitswert, ein String, ein Keyword, ein Vektor und eine Map haben sicher einen anderen Typ, ebenso der Aufruf eines der Operatoren aus [[20-expressions]]; ein Name, den ein `let` bindet, hat den Typ seines Ausdrucks, ein `let` den seines letzten. Was spätere Kapitel kennen, tragen sie in `UNIT_KINDS` ein ([[62-effects]]). Die Körper sind die Ausdrücke von `main` ([[TICK-06]]) und, was die Formen mit einem Körper sich merken. Wo er es nicht sagen kann, ist das Programm nicht bestimmt (Kasten `signatures` in [[20-expressions]]).

```python
UNIT_KINDS = []    # functions(node, facts, seen) -> 'unit', 'other' or 'unknown' for forms of later chapters, None for others (chapter 62)


def node_at(facts, path):
    """The node at this place of the program."""
    node = facts.top[path[0]]
    for k in path[1:]:
        node = node.items[k]
    return node


def binding_at(atom, facts):
    """The binding the name at this place means; None where the checker knows none."""
    return next((use.binding for use in facts.uses if use.path == atom.path), None)


def bound_by_let(binding, facts):
    """The expression a let binds the name to; None where no let binds it."""
    form = None if binding is None else node_at(facts, binding.place)
    if form is None or text_of(form.items[0]) != 'let':
        return None
    return let_parts(form)[1][binding.index]


def unit_kind(node, facts, seen=()):
    """Has the expression surely the type Unit ('unit'), surely another type ('other'), or can the checker not tell ('unknown')?"""
    if node.path in seen:
        return 'unknown'                                 # a circle, which CYCLE-01 judges
    seen = seen + (node.path,)
    if is_number(node) or is_bool(node) or is_string(node) or is_keyword(node) or (isinstance(node, Seq) and node.open != '('):
        return 'other'
    if is_name(node) and bound_by_let(binding_at(node, facts), facts) is not None:
        return unit_kind(bound_by_let(binding_at(node, facts), facts), facts, seen)
    if is_call(node) and node.items[0].text == 'let' and let_parts(node) is not None:
        return unit_kind(let_parts(node)[2][-1], facts, seen)
    if is_call(node) and node.items[0].text in OPERATORS and binding_at(node.items[0], facts) is None:
        return 'other'
    for kind in UNIT_KINDS:
        found = kind(node, facts, seen)
        if found is not None:
            return found
    return 'unknown'


@rule('LET-12')
def unit_before_last(facts):
    unclear = []
    for body in [expressions(facts.top)] + facts.notes.get('bodies', []):
        for e in body[:-1]:
            kind = unit_kind(e, facts)
            if kind == 'other':
                yield Finding('E-TYP-08', e.line, f'{text_of(e)} steht vor dem letzten Ausdruck eines Körpers und hat nicht den Typ Unit')
            elif kind == 'unknown':
                unclear.append(e)
    if unclear:
        not_modelled('signatures', f'ob {text_of(unclear[0])} in Zeile {unclear[0].line} den Typ Unit hat')
```

Ein `let` hat den Typ seines letzten Ausdrucks. Vor dem letzten Ausdruck eines Körpers ist dieses `let` deshalb ein Fehler in Zeile 2:

```fuga finding=E-TYP-08@2
(let [a 1]
  (let [b 2] b)
  a)
```

Auch in einem inneren `let` hat ein Name den Typ seines Ausdrucks: `b` ist ein `Int` vor dem letzten Ausdruck, ein Fehler in Zeile 3. Dass `a` an `(nothing)` gebunden ist, ändert daran nichts:

```fuga finding=E-TYP-08@3
(let [a (nothing)]
  (let [b 2]
    b
    a))
```

Der Aufruf eines Operators aus [[20-expressions]] hat einen anderen Typ als `Unit`, auch wenn ein Argument ein Name ist, den ein `let` bindet; ein Fehler in Zeile 2:

```fuga finding=E-TYP-08@2
(let [a 1]
  (+ a 1)
  a)
```

Endet es mit `(nothing)`, hat es den Typ `Unit` und darf dort stehen; der Wert ist 1:

```fuga clean value=1,1
(let [a 1]
  (let [] (nothing))
  a)
```

Steht ein Name in einem Kreis ohne `prev`, sagt der Prüfer seinen Typ nicht, und die Regel hält an; den Kreis selbst meldet [[CYCLE-01]]:

```pycon
>>> list(unit_before_last(gather(read('(let [a b\n      b a]\n  a\n  1)'))))
Traceback (most recent call last):
    ...
NotModelled: signatures: ob a in Zeile 3 den Typ Unit hat
```

Wo ein Aufruf eine Funktion aufruft, deren Typ der Prüfer nicht sieht, ist das Programm nicht bestimmt:

```fuga clean open=signatures
(let [f (fn [g] (g) 1)]
  (f (fn [] 2)))
```
