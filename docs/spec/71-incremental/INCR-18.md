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

Eine Funktion rechnet dort, wo sie aufgerufen wird ([[INCR-20]]). Ruft der Körper eine Funktion, die ein `let` außerhalb bindet, steht, was in ihrem Körper nicht klein ist, je Element; ebenso, wenn das `let` den Namen eines Operators bindet:

```fuga clean value=[0|1]
(let [f (fn [k] (fold 0 (range k) (fn [a i] (+ a i))))]
  (for-each [x [1 2] :key x] (f x)))
```

```fuga finding=W-HINWEIS-01@2 value=[2|3]
(let [f (fn [k] (+ k 1))]
  (for-each [x [1 2] :key x] (f x)))
```

```fuga clean value=[0|1]
(defop summe [(k Int)] -> Int
  (fold 0 (range k) (fn [a i] (+ a i))))
(let [g summe]
  (for-each [x [1 2] :key x] (g x)))
```

Was im Körper eines `fn` steht, rechnet erst dort, wo er aufgerufen wird; ruft ihn im Element niemand auf, steht dort nichts:

```fuga finding=W-HINWEIS-01@1 value=[1|2]
(for-each [x [1 2] :key x] (let [f (fn [k] (count [k]))] x))
```

In den Durchläufen eines `fold` bleibt nichts stehen ([[INCR-21]]); ein `for-each` darin hat nichts, das je Element steht, auch im Körper eines Operators, den nur solche Durchläufe aufrufen:

```fuga finding=W-HINWEIS-01@1 value=4,4,4,4
(fold 0 [1 2] (fn [a y] (+ a (count (for-each [x [1 2] :key x] [x y])))))
```

```fuga finding=W-HINWEIS-01@1 value=4,4,4,4
(defop paare [(k Int)] -> Int (count (for-each [x [1 2] :key x] [x k])))
(fold 0 [1 2] (fn [a y] (+ a (paare y))))
```

Ruft `main` den Operator auf, steht die Liste je Element, auch wenn er sich selbst aufruft: Der Aufruf von außen ist nicht rekursiv.

```fuga clean value=2,2,2,2
(defop paare [(k Int)] -> Int (count (for-each [x [1 2] :key x] [x k])))
(paare 3)
```

```fuga clean value=4,4,4,4
(defop r [(k Int)] -> Int (if (< k 1) 0 (+ (count (for-each [x [1 2] :key x] [x k])) (r (- k 1)))))
(r 2)
```

Klein ist je Ausprägung (kern 9.4): Welche Funktion ein Parameter nennt, weiß erst der Aufruf. Ruft der Körper einen Parameter auf, auch im Körper eines Operators, den er aufruft, hält das Modell an (Kasten `small-instances` in [[71-incremental]]):

```fuga clean open=small-instances
(defop je [(f (Fn [Int] Int))] -> Int
  (count (for-each [x [1 2] :key x] (f x))))
(je (fn [k] (fold 0 (range k) (fn [a i] (+ a i)))))
```

```fuga clean open=small-instances
(defop mit [(f (Fn [Int] Int)) (k Int)] -> Int
  (f k))
(let [f (fn [k] (fold 0 (range k) (fn [a i] (+ a i))))]
  (for-each [x [1 2] :key x] (mit f x)))
```

Ebenso, wo der `for-each` im Körper eines `fn` steht, der nicht Argument einer Form über eine Sammlung ist, oder eines Operators, dessen Name auch anders als am Kopf eines Aufrufs steht: Ob dort etwas stehen bleibt, weiß erst die Ausprägung, die ihn aufruft.

```fuga clean open=small-instances
(let [f (fn [k] (count (for-each [x [1 2] :key x] [x k])))]
  (f 1))
```

```fuga clean open=small-instances
(defop mit [(f (Fn [Int] Int))] -> Int (f 1))
(mit (fn [k] (count (for-each [x [1 2] :key x] [x k]))))
```

```fuga clean open=small-instances
(defop schritt [(a Int) (k Int)] -> Int (+ a (count (for-each [x [1 2] :key x] [x k]))))
(fold 0 [1 2] schritt)
```

## Modell

Was ein Ausdruck rechnet, reicht nicht in den Körper eines `fn`; der rechnet, wo er aufgerufen wird ([[INCR-20]]). Ob im Körper eines `for-each` etwas je Element stehen bleibt, fragt zuerst, ob dort etwas rechnet, das nicht klein ist, dann, ob dort, wo der `for-each` läuft, etwas stehen bleiben kann ([[INCR-21]]).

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
    head = node.items[0]
    if head.text in LOOPS:
        return True
    if head.text not in FORMS and head.text not in OPERATORS and not any(u.path == head.path for u in facts.uses):
        not_modelled('library', f'ob {head.text} in Zeile {node.line} klein ist')
    return any(recursive(d, facts) or any(computes_not_small(computing(b), facts) for b in defop_parts(d)[3])
               for u, d in operator_names(facts) if u.path == head.path)


def computing(node):
    """The node and what computes where it computes, but not the body of a fn, which computes where it is called."""
    yield node
    if not (is_call(node) and node.items[0].text == 'fn'):
        for kid in getattr(node, 'items', ()):
            yield from computing(kid)


def body_called(use, facts, seen):
    """The body that a call computes where it stands (INCR-20), by the name at its head: of a defop, or of the fn that
    a let binds to the name, also through a name that a let binds to another. Which function a parameter or another
    value names, only an instance knows (kern 9.4)."""
    defop = next((d for u, d in operator_names(facts) if u is use), None)
    if defop is not None:
        return defop_parts(defop)[3]
    form = node_at(facts.top, use.binding.place)
    if is_call(form) and form.items[0].text == 'let' and use.binding.place not in seen:
        value = let_parts(form)[1][use.binding.index]
        if is_call(value) and value.items[0].text == 'fn' and fn_parts(value):
            return fn_parts(value)[1]
        named = next((u for u in facts.uses if u.path == value.path and u.binding is not None), None)
        if named is not None:
            return body_called(named, facts, seen + (use.binding.place,))
    not_modelled('small-instances', f'welche Funktion {use.name} in Zeile {use.line} nennt')


def computes_not_small(nodes, facts, seen=()):
    """Does something that is not small compute where these nodes compute, also in the bodies they call?"""
    for n in nodes:
        if not_small(n, facts):
            return True
        use = next((u for u in facts.uses if is_call(n) and u.path == n.items[0].path and u.binding is not None), None)
        if use is not None and id(use.binding) not in seen and any(
                computes_not_small(computing(b), facts, seen + (id(use.binding),)) for b in body_called(use, facts, ())):
            return True
    return False


def stands_where(path, facts, seen=()):
    """Can something stand where the part at this path computes? Not in the runs of a fn that a form over a collection
    gets (INCR-21); in the body of a defop, where one of its calls can. Where another fn runs, or a defop whose name a
    call does not stand at the head of, only an instance knows (kern 9.4)."""
    for i in reversed(range(1, len(path))):
        around = node_at(facts.top, path[:i])
        if is_call(around) and around.items[0].text == 'fn':
            outer = node_at(facts.top, path[:i - 1]) if i > 1 else None
            if is_call(outer) and outer.items[0].text in OPERATIONS:
                return False
            not_modelled('small-instances', f'wo die Funktion in Zeile {around.line} läuft')
        if is_call(around) and around.items[0].text == 'defop':
            calls = [u for u, d in operator_names(facts) if d is around]
            if any(u.path[-1] != 0 or not is_call(node_at(facts.top, u.path[:-1])) for u in calls):
                not_modelled('small-instances', f'wo der Operator {around.items[1].text} läuft')
            return around.path not in seen and any(stands_where(u.path, facts, seen + (around.path,)) for u in calls)
    return True


def stands_in(node, facts):
    """Does something stand per element in the body of this for-each?"""
    return any(computes_not_small(computing(b), facts) for b in each_parts(node)[2]) and stands_where(node.path, facts)


STANDING.append(stands_in)
```
