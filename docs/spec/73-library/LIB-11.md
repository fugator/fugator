---
type: rule
id: LIB-11
title: "`>`"
status: decided
decisions:
  - "[[ADR-0088]]"
---
# LIB-11 `>`

> `(> a b)` ist `(< b a)`.

Satz N11 zu P3 ([[ADR-0088]]). `>` nimmt zwei Werte eines Typs, an dem `<` rechnet, und mit [[NUM-17]] und [[NUM-18]] ist jeder Vergleich mit NaN falsch.

```fuga clean value=true
(> 2 1)
```

Die 1 ist eine `Float` ([[NUM-07]]):

```fuga clean value=true
(> 1 0.5)
```

```fuga finding=E-AUFRUF-01@1
(> 3 2 1)
```

An einem Typparameter fragt `>` nur nach `<`, `<=` und `>=` auch nach `=` ([[LIB-12]], [[LIB-13]], [[NR-95]]):

```pycon
>>> def offen(text):
...     facts = gather(read(text))
...     typing(facts)
...     return facts.undetermined
>>> offen('(defop f [(a t) (b t)] -> Bool (> a b))\n1')
['NR-95: < am Typparameter t in Zeile 1']
>>> offen('(defop f [(a t) (b t)] -> Bool (<= a b))\n1')
['NR-95: < am Typparameter t in Zeile 1', 'NR-95: = am Typparameter t in Zeile 1']
```

Funktionen haben kein `<` ([[FN-27]]):

```fuga finding=E-FUNKTION-04@1
(let [f (fn [x] (not x))] (> f f))
```

## Modell

```python
library_calls('>', '<=', '>=')
COMPARED = {}             # head -> what it is, from < and =


def type_compared(node, t):
    """>, <= and >= take two values of one type; > needs <, <= and >= need < and = (LIB-11 to LIB-13)."""
    head = node.items[0].text
    return library_typed(head, node, t, 2, 2, lambda args: compared_type(head, args, node, t))


def compared_type(head, args, node, t):
    a, b = args
    if t.expect(a, b, node.line, head):
        ordering(a, node, t)
        if head != '>':
            equality(a, node, t)
    return BOOL


@form('>')
@form('<=')
@form('>=')
def eval_compared(node, env, run):
    head = node.items[0].text
    a, b = library_values(head, node, env, run)
    return COMPARED[head](a, b)


def is_less(a, b):
    return apply_operator('<', [a, b])


def is_equal(a, b):
    return apply_operator('=', [a, b])


TYPERS['>'] = TYPERS['<='] = TYPERS['>='] = type_compared
COMPARED['>'] = lambda a, b: is_less(b, a)
```
