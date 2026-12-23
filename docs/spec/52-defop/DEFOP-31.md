---
type: rule
id: DEFOP-31
title: "Was `|>` ausschreibt"
status: decided
source: "kern 1.2 (K2)"
decisions:
  - "[[ADR-0063]]"
---
# DEFOP-31 Was `|>` ausschreibt

> `(|> a (f b))` ist `(f a b)`; `(|> xs (for-each [x] k))` ist `(for-each [x xs] k)`, der eingesetzte Wert wird die Sammlung des ersten Binders, der keine hat.

Z1.26 ([[ADR-0063]]), der zweite Satz von K2. Eine Kette mit mehr Gliedern setzt Glied für Glied ein: `(|> 1 (+ 2) (* 3))` ist `(* (+ 1 2) 3)`, und der Wert ist 9:

```fuga clean value=9
(|> 1 (+ 2) (* 3))
```

Im `for-each` wird der Wert die Sammlung des ersten Binders, der keine hat; der Wert ist `[2|4|6]`:

```fuga clean value=[2|4|6]
(|> (list 1 2 3) (for-each [x] (* x 2)))
```

Hat der erste Binder eine Sammlung, bekommt der nächste ohne eine den Wert; mit `:index` bleibt die Angabe, wo sie steht. Hier läuft `y` über `[10 20]` und `x` über `[1 2]`, und der Wert ist `[11|22]`:

```fuga clean value=[11|22]
(|> [10 20] (for-each [x [1 2] y] (+ x y)))
```

```fuga clean value=[0|1]
(|> [5 6] (for-each [x :index i] i))
```

Hat jeder Binder eine Sammlung, hat der Wert keinen Platz, und `|>` ist anders geschrieben, als der Satz es zeigt (`E-FORM-03`, [[FORM-01]]):

```fuga finding=E-FORM-03@1
(|> [1 2] (for-each [x [3 4]] x))
```

Ebenso, wo der `for-each` keinen Vektor der Binder hat:

```fuga finding=E-FORM-03@1
(|> [1] (for-each x x))
```

Ein Glied ist ein Aufruf; ein bloßer Name oder ein Wert ist keiner, und eine Kette braucht ein Glied:

```fuga finding=E-FORM-03@2
(let [f (fn [x] x)]
  (|> 1 f))
```

```fuga finding=E-FORM-03@1
(|> 1)
```

Ein Aufruf eines Namens, den das Modell nicht kennt, ist ein Glied wie jeder andere: Die Kette schreibt `(glatt 1 2)` aus, und dort hält das Modell an (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(|> 1 (glatt 2))
```

Fehlt dem `for-each` der Körper, schreibt die Kette `(for-each [x [1]])` aus; falsch geschrieben ist dieser `for-each`, und der Fehler steht in seiner Zeile 2:

```fuga finding=E-FORM-03@2
(|> [1]
  (for-each [x]))
```

Die Kette rechnet, was sie ausschreibt, auch den Zustand: Hier zählt `prev` in jedem Tick um eins weiter, und die Werte sind 1, 2, 3:

```fuga clean value=1,2,3 ticks=3
(let [n (|> (prev n 0) (+ 1))]
  n)
```

Ebenso über einen Swap: Der `for-each`, den die Kette ausschreibt, findet seine Elemente wieder wie jeder andere ([[SWAP-07]]), und die Zähler laufen weiter:

```fuga clean value=[1|2],[2|4],[3|6],[4|8]
(|> [1 2] (for-each [x] (let [c (+ (prev c 0) x)] c)))
;; === swap 2
(|> [1 2] (for-each [x] (let [c (+ (prev c 0) x)] c)))
```

Wie jeder Kopf einer Umschreibung verdeckt eine Bindung `|>` ([[LET-11]]); dann ist es der Aufruf ihres Werts, und der Wert ist 3:

```fuga clean value=3
(let [|> (fn [a b] (+ a b))]
  (|> 1 2))
```

## Modell

```python
KERN_FORMS = CORE_FORMS + ('frame', 'try', 'when', 'hold-when', 'every', 'xfade', 'derive', '|>', 'bypass')    # kern 1.1 and 1.2 (LET-11), BYPASS-07
INSERTING = {}            # head of a form that may stand in a chain -> function(e, value, is_form): the form with the value of the chain in its place, or None (DEFOP-32, BYPASS-04)


def piped(node, is_form):
    """(|> a (f b) (g c)) written out: (g (f a b) c), the value in the first place of each call; None where the chain
    holds no call, a form that may not stand in it (DEFOP-32), or one with no place for the value."""
    if len(node.items) < 3:
        return None
    value = node.items[1]
    for e in node.items[2:]:
        value = value and inserted(e, value, is_form)
    return value


def inserted(e, value, is_form):
    """This member of a chain with the value of the chain in its place; None where it has none."""
    if not (is_call(e) and is_name(e.items[0])):
        return None
    if is_form(e):
        insert = INSERTING.get(e.items[0].text)
        return insert and insert(e, value, is_form)
    return Seq('(', (e.items[0], value) + e.items[1:], e.line, e.path)


def into_binder(e, value, is_form):
    """In a for-each, the value is the collection of the first binder that has none."""
    vector = free_binder(e.items[1], value) if len(e.items) > 1 else None
    return vector and Seq('(', (e.items[0], vector) + e.items[2:], e.line, e.path)


INSERTING['for-each'] = into_binder


def free_binder(vector, value):
    """The binders of a for-each with the value as the collection of the first that has none; None where none is free."""
    if not (isinstance(vector, Seq) and vector.open == '['):
        return None
    items, k = vector.items, 0
    while k < len(items):
        following = items[k + 1:]
        if is_keyword(items[k]) or following and not is_keyword(following[0]):
            k += 2
        else:
            return Seq('[', items[:k + 1] + (value,) + items[k + 1:], vector.line, vector.path)
    return None


def forms_at(scope, owner, heads=KERN_FORMS):
    """Which calls the scanner reads as a form here, one with a head of these: function(call) -> bool."""
    return lambda e: e.items[0].text in heads and (e.items[0].text in CORE_FORMS or resolve(e.items[0], scope, owner).binding is None)


@scanner('|>')
def scan_pipe(node, scope, owner, facts):
    whole = piped(node, forms_at(scope, owner))
    if whole is None:
        facts.malformed.append((node.line, '|> ist nicht als (|> wert (f a …) …) aus Aufrufen und for-each geschrieben'))
        return
    facts.note('pipes', (node, whole))                   # the checker reads the same calls (54-types)
    scan(whole, scope, owner, facts)


@form('|>')
def eval_pipe(node, env, run):
    return evaluate(piped(node, lambda e: e.items[0].text in KERN_FORMS and e.items[0].text not in env.places), env, run)    # no program binds a core form (LET-10)
```
