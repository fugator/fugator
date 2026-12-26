---
type: rule
id: DATA-04
title: "Ein Paar zerlegen"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-04 Ein Paar zerlegen

> Im Binder eines `for-each`, im Vektor eines `let` und an der Stelle eines Parameters eines `fn` darf statt eines Namens ein Vektor aus zwei Teilen stehen, jeder ein Name oder `_`; der Wert dort ist dann ein Paar, und die Namen sind sein erster und sein zweiter Teil.

Satz N26, die Antwort C auf Karte 2 ([[ADR-0112]], Wortlaut aus Nachtrag 2): Der Vektor steht, wo sonst ein Name steht, und nennt die beiden Teile des Paars.

```fuga clean value=[2|3]
(for-each [[k v] [(pair "a" 2) (pair "b" 3)]] v)
```

```fuga clean value=1
(let [[k v] (pair "a" 1)] v)
```

```fuga clean value=1
(let [[_ v] (pair "a" 1)] v)
```

```fuga clean value=3
(fold 0 (entries {"a" 1 "b" 2}) (fn [s [k v]] (+ s v)))
```

```fuga clean value=1
(let [f (fn [[a b]] a)] (f (pair 1 2)))
```

```pycon
>>> show_value(run_program(read('(sort-by [(pair "bar" 2) (pair "hof" 1)] (fn [[z s]] s))'), 1)[0])
'[(pair "hof" 1)|(pair "bar" 2)]'
```

Auch der Schlüssel eines `for-each` kennt die beiden Namen, und neben dem Vektor stehen andere Binder:

```fuga clean value=[2|4],[4|7]
(for-each [[k v] [(pair "a" 2) (pair "b" 3)] :index i :key k]
  (let [n (+ (prev n i) v)] n))
```

Was kein Paar ist, zerlegt der Vektor nicht, auch keinen `Vec2`:

```fuga finding=E-TYP-09@1
(let [[a b] 1] a)
```

```fuga finding=E-TYP-09@1
(let [[x y] (vec2 1.0 2.0)] x)
```

```fuga finding=E-TYP-09@1
(for-each [[a b] [1 2]] a)
```

Ein `defop` zerlegt nicht: Seine Parameter tragen einen Typ, und der Satz nennt ihn nicht.

```fuga finding=E-FORM-03@1
(defop f [[a b]] -> Int a)
1
```

Fehlt der Körper, ist es der Fehler der Form, die ihn haben müsste:

```pycon
>>> gather(read('(let [f (fn [[a b]])] 1)')).malformed
[(1, 'fn ist nicht als (fn [name …] körper) geschrieben')]
>>> gather(read('(for-each [[a b] [(pair 1 2)]])')).malformed
[(1, 'for-each ist nicht als (for-each [name sammlung … :index name :key ausdruck :wrap true] körper) geschrieben')]
```

Das Modell liest den Vektor als einen Namen für das ganze Paar, den kein Programm schreiben kann, und dahinter die beiden Namen als seine Felder: `(let [[k v] e] …)` ist `(let [p e k p.first v p.second] …)`, und im Körper eines `fn` oder eines `for-each` steht vorn das `let` der beiden Felder.

```pycon
>>> [text_of(tree) for tree in read('(let [[k _] e] k)')]
['(let [[k _] e k [k _].first] k)']
>>> [text_of(tree) for tree in read('(fn [s [k v]] v)')]
['(fn [s [k v]] (let [k [k v].first v [k v].second] v))']
```

Wie eine solche Bindung heißt, wo der Name zählt, sagt [[DATA-45]]: in ihrer Stelle bei `random` ([[RAND-02]]) und in einem Swap ([[SWAP-08]]).

## Modell

```python
def takes_apart(binder):
    """A vector of two parts, each a name or _, in place of a name (DATA-04)."""
    return isinstance(binder, Seq) and binder.open == '[' and len(binder.items) == 2 and all(is_name(p) or is_blank(p) for p in binder.items)


def one_names(binders):
    """For each binder that takes a pair apart one name for the whole pair, None for any other: the vector as it is
    written, which no name of a program is; a second vector alike in the same form gets a mark. A / in it would be a
    prefix (MOD-20), so it is a ( there (names_given)."""
    texts = [text_of(b).replace('/', '(') if takes_apart(b) else None for b in binders]
    return [None if x is None else Atom(x + '#' * texts[:i].count(x), b.line) for i, (b, x) in enumerate(zip(binders, texts))]


def parts_bound(binder, one):
    """The names in the vector and what each is: a field of the pair; _ binds nothing."""
    return [x for name, part in zip(binder.items, PAIR_FIELDS) if not is_blank(name) for x in (name, Atom(f'{one.text}.{part}', name.line))]


def let_apart(items):
    """(let [[a b] e …] …): the pair, and behind it its parts."""
    vector, ones = [], one_names(items[1].items[0::2])
    for k, item in enumerate(items[1].items):
        one = ones[k // 2]
        vector.append(item if one is None or k % 2 else one)
        if one is not None and k % 2:
            vector += parts_bound(items[1].items[k - 1], one)
    return [items[0], replace(items[1], items=tuple(vector)), *items[2:]]


def under_let(binders, ones, body):
    """The body under a let of the parts of each pair that these binders take apart, the first outermost."""
    for binder, one in reversed(list(zip(binders, ones))):
        bound_ = parts_bound(binder, one) if one is not None else []
        if bound_:
            body = [Seq('(', (Atom('let', binder.line), Seq('[', tuple(bound_), binder.line), *body), binder.line)]
    return body


def fn_apart(items):
    params = items[1].items
    ones = one_names(params)
    return [items[0], replace(items[1], items=tuple(p if one is None else one for p, one in zip(params, ones))),
            *under_let(params, ones, items[2:])]


def each_apart(items):
    """(for-each [[a b] xs …] …): the pair is the binder; its parts are bound in the body and in the expression of :key.
    In a chain a binder stands without its collection where a keyword follows it or nothing (free_binder in DEFOP-31)."""
    given, at = items[1].items, [0]
    while at[-1] < len(given):
        k = at[-1]
        at.append(k + 1 if not is_keyword(given[k]) and any(is_keyword(x) for x in given[k + 1:k + 2]) else k + 2)
    binders = [given[k] for k in at[:-1]]
    vector, ones = [], one_names(binders)
    for k, end, binder, one in zip(at, at[1:], binders, ones):
        rest = given[k + 1:end]
        vector += [binder if one is None else one, *(under_let(binders, ones, rest) if rest and text_of(binder) == ':key' else rest)]
    return [items[0], replace(items[1], items=tuple(vector)), *under_let(binders, ones, items[2:])]


APART = {'let': let_apart, 'fn': fn_apart, 'for-each': each_apart}


def read_apart(tree):
    if isinstance(tree, Atom):
        return tree
    items = [read_apart(item) for item in tree.items]
    if is_call(tree) and tree.items[0].text in APART and len(items) > 2 and isinstance(items[1], Seq) and items[1].open == '[':
        items = APART[tree.items[0].text](items)
    return replace(tree, items=tuple(items))


def pairs_apart(text, trees):
    """The trees in which a pair taken apart is one name and its fields."""
    return tuple(placed(read_apart(tree), tree.path) for tree in trees)


PROGRAMS.insert(0, pairs_apart)                          # before chapter 70 gives the names of the modules and the places
BINDERS.append(lambda name, t, left: Con('Pair', (t.var(name.line, left=left), t.var(name.line, left=left))) if name.text[:1] == '[' else None)
```
