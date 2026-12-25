---
type: rule
id: STATE-09
title: "`became?`"
status: decided
decisions:
  - "[[ADR-0113]]"
---
# STATE-09 `became?`

> `(became? x F)` ist `(rising (is x F))`.

Satz N9 zu P4 ([[ADR-0113]]); `is` steht in [[LIB-56]].

```fuga clean value=false,false,true,false
(defenum Farbe (Nass) (Trocken))
(let [t (+ (prev t 0) 1)]
  (became? (if (< t 3) (Nass) (Trocken)) Trocken))
```

Ob sich die Nutzlast ändert, während der Fall bleibt, sieht es nicht:

```fuga clean value=false,false,true,false
(defenum Modus (Aus) (Zeige Int))
(let [t (+ (prev t 0) 1)]
  (became? (if (< t 3) (Aus) (Zeige t)) Zeige))
```

Auch an einer `Option`:

```fuga clean value=false,false,true,false
(let [t (+ (prev t 0) 1)]
  (became? (if (< t 3) (Some 1) (None)) None))
```

Was die Umschreibung einsetzt, meint immer den Operator der Bibliothek ([[REWRITE-01]]):

```fuga clean value=false,false,true
(defenum Farbe (Nass) (Trocken))
(defop rising [(c Bool)] -> Bool true)
(let [t (+ (prev t 0) 1)]
  (became? (if (< t 3) (Nass) (Trocken)) Trocken))
```

Ein Fall, den das Enum nicht hat, ist der Fehler, den `is` gibt ([[MATCH-02]]):

```fuga finding=E-MUSTER-02@3
(defenum Farbe (Nass) (Trocken))
(defenum Andere (Rot))
(became? (Nass) Rot)
```

Über einem Loch hat `became?` keinen Wert ([[HOLE-01]]):

```fuga clean value=_ unfinished=1
(became? (first _) None)
```

## Modell

`became?` liest seinen Wert wie `is` und vergleicht wie `rising`; seine Zelle liegt am Ort der Form.

```python
def is_inside(node):
    """The (is x F) in (became? x F), at the place of the whole."""
    return Seq('(', (Atom('is', node.line, node.path),) + node.items[1:], node.line, node.path)


@scanner('became?')
def scan_became(node, scope, owner, facts):
    whole = is_inside(node)
    if is_rewritten(whole, facts) is None:
        facts.malformed.append((node.line, 'became? ist nicht als (became? wert Fall) geschrieben'))      # STATE-10
        return apart(node, value_alone(node), scope, owner, facts)
    facts.note('state-calls', (node, 'became? hält, ob der Fall galt'))
    facts.note('became', (node, whole))
    SCANNERS['is'](whole, scope, owner, facts)


@typer('became?')
def type_became(node, t):
    whole = next((w for n, w in t.facts.notes.get('became', []) if n is node), None)
    return ANY if whole is None else TYPERS['is'](whole, t)


OWN_NEEDS.append('became?')


@form('became?')
def eval_became(node, env, run):
    return activated(step_rising, node, run, FORMS['is'](is_inside(node), env, run))
```
