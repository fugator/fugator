---
type: rule
id: EACH-03
title: "Das Ergebnis hat die Art der ersten Sammlung"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# EACH-03 Das Ergebnis hat die Art der ersten Sammlung

> Hat der Körper eines `for-each` nicht den Typ `Unit`, hat sein Ergebnis die Art seiner ersten Sammlung: über eine Liste eine Liste, über Events Events, jedes an der Position seines Elements in der Tick-Ordnung.

Satz N1 zu F1, Antwort A ([[ADR-0052]]): „Art der ersten Sammlung“. Über eine Liste ist das Ergebnis eine Liste, auch wenn daneben eine `Seq` läuft:

```fuga clean value=[0|6|14]
(for-each [x [5 6 7] i (range 3)] (* x i))
```

Über einen Pool ist es ein Pool mit derselben Belegung (kern 5.2 Nr. 4, [[COLL-16]]). Hier hat der Pool drei belegte Plätze mit 0, 10 und 20, und das Ergebnis trägt an denselben Plätzen `Bool`:

```fuga clean value=<true|true|false>
(for-each [p (pool Int :capacity 3 :domain :cpu :init (fn [i] (* i 10)))]
  (< p 15))
```

Über Events sind es wieder Events, an den Positionen der Elemente. Events kommen aus Ports ([[61-ports]]). Hier liest das Programm den Port des Geräts `stift`, keiner Island des Programms, und dort hält das Modell an (Kasten `sources` in [[61-ports]]):

```fuga clean open=sources
(let [pen (port stift pen)]
  (for-each [e pen] 1))
```

Hat der Körper den Typ `Unit`, hat der `for-each` den Typ `Unit` ([[EFFECT-05]]); darum grenzt der Satz ihn aus.

Welche Werte ein Pool trägt, sagt [[COLL-15]]. Liefert der Körper über einem Pool eine Liste, hält das Modell an; Typen prüft es nicht (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
(for-each [p (append (pool Int :capacity 2 :domain :cpu) [1])] [p p])
```

## Modell

Über einen Pool trägt das Ergebnis die Werte des Körpers an den Plätzen der Elemente und behält Generationen und die Ordnung des Belegens. Das Modell kennt Pools aus `Int`, `Float` und `Bool` ([[COLL-15]]); liefert der Körper anderes, hält es an.

Hat der Körper den Typ `Unit`, ist der Wert des `for-each` `Unit` ([[EFFECT-05]]). Ob er ihn hat, zeigen die Werte des Körpers. Läuft der Körper nie, wie über einer leeren Sammlung, sieht das Modell nur an einer Zahl, einem Wahrheitswert oder einer Liste, die dasteht, am Aufruf eines der Operatoren aus [[20-expressions]] und an einem Element, dessen Art seine Sammlung zeigt, dass er den Typ nicht hat, und hält sonst an (Kasten `signatures` in [[20-expressions]]).

Hier steht im Körper ein Wahrheitswert, eine Liste und ein Element, dessen Art seine Sammlung zeigt:

```fuga clean value=[]
(for-each [x (list Int)] true)
```

```fuga clean value=[]
(for-each [x (list Int)] [x])
```

```fuga clean value=[]
(for-each [x (list Int)] x)
```

Die Art des Index zeigt keine Sammlung, und ein Name, den das Programm bindet, ist kein Operator, auch wenn er so heißt ([[LET-10]]); hier ist `+` eine Funktion, die nichts liefert, dort das Element:

```fuga clean open=signatures
(for-each [x (list Int) :index i] i)
```

```fuga clean open=signatures
(let [+ (fn [a b] (nothing))]
  (for-each [x (list Int)] (+ 1 2)))
```

```fuga clean open=signatures
(for-each [+ (list Int)] (+ 1 2))
```

```python
def result_of(node, first, rows, results, unit):
    """The result has the kind of the first collection: over events events, over a pool the same places are filled. Has the body the type Unit, the for-each has it too (EFFECT-05)."""
    if unit:
        return UNIT
    values = items(results, f'das Ergebnis des for-each in Zeile {node.line}')
    if isinstance(first, Events):
        return events_of(values.kind)(values)
    if not isinstance(first, Pool):
        return values
    if values.kind not in (int, float, bool, None):
        not_modelled('signatures', f'das Ergebnis des for-each in Zeile {node.line} über einen Pool')
    places = list(first.places)
    for row, value in zip(rows, results):
        places[row[0][0]] = value
    return pool_of(values.kind, first.gpu)(tuple(places), first.fills, first.filled, first.ring)


def unit_body(node, last, collections, results, env):
    """Has the body the type Unit? Where it ran, its values show it; where it never ran, the model sees only where it surely has not, and stops elsewhere."""
    if results:
        return all(r is UNIT for r in results)
    if not surely_not_unit(last, element_kinds(node, collections), env):
        not_modelled('signatures', f'ob der Körper des for-each in Zeile {node.line} den Typ Unit hat; er läuft nie')
    return False


def element_kinds(node, collections):
    """The names the for-each binds, each with the kind of its elements where its collection shows it, else None."""
    pairs, options, body = each_parts(node)
    kinds = {n.text: None for n in binders(pairs, options) if is_name(n)}
    kinds.update({name.text: getattr(c, 'kind', None) for (name, _), c in zip(pairs, collections) if is_name(name)})
    return kinds


def surely_not_unit(e, kinds, env):
    """Is the expression surely not of the type Unit, though it never runs? A number, a truth value or a list written out is not, nor a call of one of the operators of chapter 20, nor an element of a collection whose elements are of a known kind."""
    if is_number(e) or is_bool(e) or isinstance(e, Seq) and e.open == '[':
        return True
    if is_name(e):
        return kinds.get(e.text) is not None
    return is_call(e) and e.items[0].text in OPERATORS and e.items[0].text not in env.places and e.items[0].text not in kinds
```
