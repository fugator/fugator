---
type: rule
id: INCR-18
title: "Klein ist abgeleitet"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 15"
---
# INCR-18 Klein ist abgeleitet

> "Klein" ist eine abgeleitete Eigenschaft.

Der letzte Satz von kern 7 Nr. 15, ohne die Klammer mit dem Verweis auf 9.4 am Ende, wie bei [[PREV-01]] ([[ADR-0085]], Z1). Niemand schreibt „klein“ an einen Ausdruck; das Modell leitet es aus dem Text ab. Ein Aufruf eines eigenen Operators ist nicht klein, wenn dessen Körper etwas rechnet, das nicht klein ist, und steht dann je Aufruf im Bericht, mit dem, was in seinem Körper nicht klein ist (P2, P9). Seine Argumente sind seine Eingänge ([[INCR-09]]):

```fuga clean value=3,3,6,6
(defop summe [(k Int)] -> Int
  (fold 0 (range k) (fn [a i] (+ a i))))
(let [n (+ (prev n 0) 1)]
  (summe (if (< n 3) 3 4)))
```

```pycon
>>> report('''(defop summe [(k Int)] -> Int
...   (fold 0 (range k) (fn [a i] (+ a i))))
... (let [n (+ (prev n 0) 1)]
...   (summe (if (< n 3) 3 4)))''')
L S L S  (fold 0 (range k) (fn [a i] (+ a i)))  (im Aufruf (summe (if (< n 3) 3 4)))
L S L S  (range k)  (im Aufruf (summe (if (< n 3) 3 4)))
L S L S  (summe (if (< n 3) 3 4))
```

Ein Operator, dessen Körper klein ist, steht nicht im Bericht:

```pycon
>>> report('(defop doppelt [(k Int)] -> Int (* k 2))\n(let [n (+ (prev n 0) 1)] (doppelt n))')
```

Ob im Körper eines `for-each` etwas je Element stehen bleibt, braucht [[COLL-56]] schon beim Prüfen: wenn im Körper ein Ausdruck steht, der nicht klein ist, auch im Körper eines Operators, den er aufruft. Ob ein Operator der Bibliothek klein ist, weiß das Modell nicht; dort hält es an (Kasten `library`), wie bei `new-id` unter [[EACH-29]]. Eine Liste als Literal im Körper bleibt je Element stehen, und `:key` gibt keinen Hinweis; die eckigen Klammern eines `let` binden Namen und sind keine Liste:

```fuga clean value=[[1|1]|[2|2]]
(for-each [x [1 2] :key x] [x x])
```

```fuga finding=W-HINWEIS-01@1 value=[2|3]
(for-each [x [1 2] :key x] (let [y (+ x 1)] y))
```

## Modell

```python
def recursive(defop, facts):
    """Does the defop call itself, also through others?"""
    return any(lies_in(u.path, p) for p in reach(defop.path, facts) for u, d in operator_names(facts) if d is defop)


def not_small(node, facts):
    """Is this expression not small: a list literal, a form that runs over a collection, or a call of a defop that is
    recursive or computes something in its body that is not small?"""
    if any(v is node for v in facts.notes.get('vectors', [])):
        return True
    if not is_call(node):
        return False
    if node.items[0].text in LOOPS:
        return True
    if node.items[0].text not in FORMS and node.items[0].text not in OPERATORS and not any(u.path == node.items[0].path for u in facts.uses):
        not_modelled('library', f'ob {node.items[0].text} in Zeile {node.line} klein ist')
    return any(recursive(d, facts) or any(not_small(n, facts) for b in defop_parts(d)[3] for n in nodes_in(b))
               for u, d in operator_names(facts) if u.path == node.items[0].path)


def stands_in(node, facts):
    """Does something stand per element in the body of this for-each?"""
    return any(not_small(n, facts) for b in each_parts(node)[2] for n in nodes_in(b))


STANDING.append(stands_in)
```
