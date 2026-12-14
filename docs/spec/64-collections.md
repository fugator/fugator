---
type: chapter
title: "Sammlungen und Schleifen"
status: draft
date: 2026-12-11
needs:
  - "[[48-for-each]]"
  - "[[50-fn]]"
  - "[[52-defop]]"
---
# Sammlungen und Schleifen

Das Kapitel bringt die Regeln des Pakets Sammlungen ([[ADR-0052]]) zu den eingebauten Operatoren über Sammlungen (kern 5.1 und 5.3): wie Listen, Folgen und Pools entstehen, was `append`, `filter`, `fold`, die `iterate`-Formen und die Aggregate rechnen, und was der Prüfer an einem `for-each` sieht, wofür er wissen muss, was für eine Sammlung dort steht. Wie ein `for-each` läuft, steht in [[48-for-each]]; wie die Werte im Modell aussehen, dort unter „Sammlungen als Werte“.

## Aufrufe

Die eingebauten Operatoren über Sammlungen gehören zur Bibliothek ([[COLL-01]]); das Modell kennt sie, wie es die eingebauten Operatoren aus [[20-expressions]] kennt. Ein Aufruf hat seine Argumente, dann seine Angaben paarweise, jede ein Keyword mit ihrem Wert. Die Tabelle nennt für jeden Operator die Zahl seiner Argumente, seine Angaben und an welchen Stellen ein Delegate steht. Ein Delegate ist ein Argument, das der Operator aufruft: ein `fn`, ein Name, an den ein `let` einen `fn` bindet, oder der Name eines `defop`. Der Prüfer meldet die Delegates, damit für sie gilt, was [[FN-05]] für Delegates sagt; für `:init` an einem Pool ebenso, und `:init` schreibt er dazu eigens auf ([[PURE-12]]).

`(list Int)` ist eine leere Liste aus `Int`, so wie [[PREV-08]] einen leeren Startwert mit seinem Typ schreibt; am Kopf eines Pools steht ebenso ein Typ. Das Modell kennt die Typen `Int`, `Float`, `Bool` und `Unit` ([[DEFOP-02]]); eine Liste und einen Pool vom Typ `Unit` hält es nicht ([[48-for-each]]). Bindet ein `let` einen dieser Namen, meint er dort den Wert der Bindung, nicht den Typ ([[LET-08]]); was dann am Kopf eines Pools steht, sagen die Signaturen, und das Modell hält an:

```fuga clean open=signatures
(let [Int 3]
  (count (pool Int :capacity 2 :domain :cpu)))
```

```python
OPERATIONS = {            # head: (number of arguments, None for any; the options it takes; positions of its delegates)
    'list': (None, (), ()),
    'range': (1, (), ()),
    'bounded': (2, (), ()),
    'pool': (1, (':capacity', ':init', ':domain', ':overflow'), ()),
    'append': (2, (), ()),
    'filter': (2, (), (1,)),
    'fold': (3, (), (2,)),
    'iterate': (3, (':max',), (2,)),
    'iterate-until': (3, (':max',), (1, 2)),
    'iterate-all': (3, (':max',), (2,)),
    'sum': (1, (), ()),
    'count': (1, (), ()),
    'any': (1, (), ()),
    'all': (1, (), ()),
    'mean': (1, (':else',), ()),
    'min-of': (1, (':else',), ()),
    'max-of': (1, (':else',), ()),
}
AGGREGATES = ('sum', 'count', 'any', 'all', 'mean', 'min-of', 'max-of')


def call_parts(node):
    """The arguments of a call up to its first keyword, then its options by name; None where that does not work out."""
    rest = list(node.items[1:])
    args = []
    while rest and not is_keyword(rest[0]):
        args.append(rest.pop(0))
    words = rest[0::2]
    if len(rest) % 2 or not all(is_keyword(w) for w in words) or len({w.text for w in words}) != len(words):
        return None
    return args, {w.text: v for w, v in zip(words, rest[1::2])}


def bound_here(atom, facts):
    """Does a binding in sight give the name at this place its meaning?"""
    return any(u.path == atom.path and u.binding is not None for u in facts.uses)


def type_named(node, facts):
    """A type the model knows (DEFOP-02) where nothing binds the name."""
    return is_name(node) and node.text in KINDS and not bound_here(node, facts)


def scan_operation(node, scope, owner, facts):
    head = node.items[0].text
    parts = call_parts(node)
    if parts is None:
        leave_open(facts, 'signatures', f'{head} in Zeile {node.line} mit einer Angabe ohne Wert oder zweimal')
        return
    args, options = parts
    facts.note('operations', node)
    facts.notes.setdefault('delegates', []).extend(args[i].path for i in OPERATIONS[head][2] if i < len(args))
    if ':init' in options:
        facts.note('delegates', options[':init'].path)
        facts.note('inits', options[':init'])
    if with_delegate(node):
        facts.note('delegates', args[1].path)            # the error is E-SAMMLUNG-07, not a function value
    for a in args + [v for v in options.values() if not is_keyword(v)]:
        scan(a, scope, owner, facts)
    if head == 'pool' and not (args and type_named(args[0], facts)):
        leave_open(facts, 'signatures', f'der Typ des Pools in Zeile {node.line}')
    if head == 'pool' and not (':domain' in options and options[':domain'].text == ':cpu'):
        leave_open(facts, 'gpu-pools', f'Pool ohne :domain :cpu in Zeile {node.line}')


for head in OPERATIONS:
    SCANNERS[head] = scan_operation


def scan_vector(node, scope, owner, facts):
    facts.note('vectors', node)
    for item in node.items:
        scan(item, scope, owner, facts)


def call(f, args, run, node):
    """Call a delegate: a fn or a defop takes the arguments like a call of its name."""
    if not callable(f):
        not_modelled('signatures', f'{show_value(f)} in Zeile {node.line} ist keine Funktion')
    return f(list(args), run, node)


def elements(collection, node):
    """The values of a collection in its order: of a pool those of its filled places."""
    return [v for i, v in members(collection, node)]
```

![[COLL-01]]

## Über Sammlungen wird nicht geliftet

![[COLL-02]]

![[COLL-03]]

![[COLL-04]]

## Listen und Folgen

![[COLL-05]]

![[COLL-06]]

![[COLL-07]]

![[COLL-08]]

![[COLL-09]]

![[COLL-10]]

![[COLL-11]]

![[COLL-12]]

![[NR-61]]

## Was der Text über eine Sammlung zeigt

Für einige Regeln muss der Prüfer wissen, was für eine Sammlung an einer Stelle steht und wie lang sie ist, bevor das Programm läuft. Er sieht es nur, wo der Text es zeigt: an einer Liste in eckigen Klammern oder aus `list` oder `iterate-all`, an `range` und `bounded`, die eine `Seq` liefern ([[COLL-06]]), an einem Pool, an einem Namen, den ein `let` an so etwas bindet, und an `for-each`, `filter`, `append`, `prev`, `if` und `let`, die die Art weitergeben ([[EACH-03]], [[COLL-08]], [[COLL-09]]). Ein `for-each` gibt die Art seiner ersten Sammlung nur weiter, wo der Prüfer sieht, dass sein Körper nicht den Typ `Unit` hat ([[LET-12]]); sonst ist er keine Sammlung, oder der Prüfer weiß es nicht ([[EFFECT-05]]). Den Typ eines Namens, den ein `for-each` an die Elemente seiner Sammlung bindet, sieht er an einer `range`, deren Elemente ganze Zahlen sind ([[COLL-10]]), und an einer Liste in eckigen Klammern, wenn alle ihre Elemente denselben zeigen. Ein `if` kann zwei Arten haben, eine je Zweig; eine Art hat die Sammlung dort nur, wenn beide Zweige dieselbe zeigen. Wo erst die Typen zeigen, was für eine Sammlung es ist, etwa an einem Parameter, hält das Modell an (Kasten `signatures` in [[20-expressions]]). Am Ziel eines `append` hält es dort nur an, wenn das Programm irgendwo mit `range` oder `bounded` eine `Seq` bildet, und nennt [[NR-71]]; sonst rechnet es mit dem Wert, der ankommt ([[COLL-22]]). Eine Länge kennt der Prüfer nur, wo der Text sie hinschreibt: an einer Liste und an `range` mit einer Zahl.

```python
def bound_expression(node, facts):
    """The expression a let binds to the name at this node; None where a let does not bind it."""
    for use in facts.uses:
        if use.path == node.path and use.binding is not None:
            owner = node_at(facts, use.binding.place)
            if is_call(owner) and owner.items[0].text == 'let':
                return let_parts(owner)[1][use.binding.index]
    return None


def built_in(node, facts):
    """The operation a call calls, where no binding hides its name; None for anything else."""
    if is_call(node) and not bound_here(node.items[0], facts):
        return node.items[0].text
    return None


def kinds_of(node, facts, seen=()):
    """The kinds a collection here may have, 'list', 'seq', 'pool' or 'gpu-pool', as far as the text shows them; None where it does not."""
    if node.path in seen:
        return {None}
    seen += (node.path,)
    if isinstance(node, Seq) and node.open == '[':
        return {'list'}
    if is_name(node):
        e = bound_expression(node, facts)
        return {None} if e is None else kinds_of(e, facts, seen)
    head = built_in(node, facts)
    if head is None:
        return {None}
    args = node.items[1:]
    if head in ('list', 'iterate-all'):
        return {'list'}
    if head in ('range', 'bounded'):
        return {'seq'}
    if head == 'pool':
        parts = call_parts(node)
        return {'pool' if parts and ':domain' in parts[1] and text_of(parts[1][':domain']) == ':cpu' else 'gpu-pool'}
    if head == 'for-each' and each_parts(node) is not None:
        if unit_kind(each_parts(node)[2][-1], facts) != 'other':
            return {None}                                # a collection only where its body surely is not Unit (EACH-03, EFFECT-05)
        return kinds_of(each_parts(node)[0][0][1], facts, seen)
    if head in ('filter', 'append') and args:
        return {None if head == 'append' and k == 'seq' else k for k in kinds_of(args[0], facts, seen)}
    if head == 'prev' and len(args) == 2:
        return {'list' if k == 'seq' else k for k in kinds_of(args[1], facts, seen)}
    if head == 'if':
        return set().union(*(kinds_of(b, facts, seen) for b in args[1:]))
    if head == 'let':
        parts = let_parts(node)
        return {None} if parts is None else kinds_of(parts[2][-1], facts, seen)
    return {None}


def collection_kind(node, facts):
    """The one kind a collection here has, where the text shows it; None where it does not."""
    kinds = kinds_of(node, facts)
    return kinds.pop() if len(kinds) == 1 else None


def unit_kind_of_element(node, facts, seen):
    """A name a for-each binds to the elements of a range is an Int (COLL-10); to the elements of a list in brackets, it has the type they have."""
    binding = binding_at(node, facts) if is_name(node) else None
    form = None if binding is None else node_at(facts, binding.place)
    if form is None or form.items[0].text != 'for-each' or binding.index >= len(each_parts(form)[0]):
        return None
    collection = each_parts(form)[0][binding.index][1]
    if built_in(collection, facts) == 'range':
        return 'other'
    kinds = {unit_kind(e, facts, seen) for e in collection.items} if isinstance(collection, Seq) and collection.open == '[' else set()
    return kinds.pop() if len(kinds) == 1 else None


UNIT_KINDS.append(unit_kind_of_element)


def fixed_length(node, facts, seen=()):
    """The length of a collection where the text writes it down; None where it does not."""
    if node.path in seen:
        return None
    seen += (node.path,)
    if isinstance(node, Seq) and node.open == '[':
        return written_length(node.items, facts)
    if is_name(node):
        e = bound_expression(node, facts)
        return None if e is None else fixed_length(e, facts, seen)
    head = built_in(node, facts)
    if head is None:
        return None
    args = node.items[1:]
    if head == 'list':
        return written_length(args, facts)
    if head == 'range' and len(args) == 1 and is_number(args[0]) and '.' not in args[0].text:
        return max(integer(args[0].text), 0)
    return None


def written_length(items, facts):
    """How many elements a list has that is written out: (list Int) and [Int] have none."""
    return 0 if len(items) == 1 and type_named(items[0], facts) else len(items)


def kinds_in(node, facts):
    """The kinds of the collections of a for-each, as far as the text shows them."""
    return [collection_kind(c, facts) for name, c in each_parts(node)[0]]


def known(node, kinds):
    """The kinds, where the text shows each; where it does not, the types decide, and the model stops."""
    if None in kinds:
        not_modelled('signatures', f'die Art einer Sammlung des for-each in Zeile {node.line}')
    return kinds
```

Ein Name, der vor seiner Bindung steht, und ein Name, der sich ohne `prev` selbst liest, sind Fehler ([[LET-03]], [[CYCLE-01]]); dort zeigt der Text keine Sammlung, und der Prüfer folgt dem Namen nur einmal:

```fuga finding=E-NAME-01@1
(let [n (for-each [x ys] x)
      ys [1 2]]
  n)
```

```fuga finding=E-KAUSAL-01@1
(let [xs xs] (for-each [x xs] x))
```

Ein `let` im Körper eines `for-each` zeigt, was es bindet, wie jedes andere:

```fuga clean value=[[0|0]|[0|0]],[[5|6]|[5|6]]
(for-each [i (range 2)]
  (let [xs [5 6]]
    (for-each [x xs] (prev x 0))))
```

An einem Parameter zeigen erst die Typen, was für eine Sammlung es ist, ebenso an einem `if`, dessen Zweige verschiedene Arten zeigen, und am Aufruf eines Namens, den ein `let` bindet, auch wenn er `range` heißt ([[LET-08]]):

```fuga clean open=signatures
(defop f [(xs (List Int))] -> (List Int) (for-each [x xs] (prev x 0)))
(f [1 2])
```

```fuga clean open=signatures
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (< t 1) (append (pool Int :capacity 2 :domain :cpu) [5]) [5 6])] (prev x 0)))
```

```fuga clean open=signatures
(let [range (fn [n] [1 2 3])]
  (for-each [i (range 2)] (prev i 0)))
```

Ein `for-each`, dessen Körper den Typ `Unit` hat, hat ihn selbst ([[EFFECT-05]]) und ist keine Sammlung. Ein `for-each` über ihn läuft über keine Sammlung, und was dann gilt, sagen die Typen ([[EACH-05]]); hier sähe der Prüfer sonst einen `:key` über einer `Seq`:

```fuga clean open=signatures
(for-each [y (for-each [x (range 3)] (nothing)) :key y]
  (prev y 0))
```

Am Element einer `range` sieht er, dass es nicht den Typ `Unit` hat, und meldet es vor dem letzten Ausdruck eines Körpers ([[LET-12]]):

```fuga finding=E-TYP-08@1
(for-each [i (range 2)] i (nothing))
```

Wo er den Typ des letzten Ausdrucks nicht kennt, etwa an einem `prev` ([[NR-45]]), sieht er dort auch keine Sammlung, und das Modell hält an, auch wo der Typ unter jeder Antwort derselbe ist. Hier ist der innere `for-each` eine `Seq`, und der `:key` darüber wäre `E-SAMMLUNG-06` ([[COLL-13]]):

```fuga clean open=signatures
(for-each [y (for-each [x (range 2)] (prev x 0)) :key y]
  (prev y 0))
```

![[COLL-13]]

## Pools

![[COLL-14]]

![[COLL-15]]

![[COLL-16]]

![[COLL-17]]

![[COLL-18]]

![[COLL-19]]

![[COLL-20]]

![[COLL-21]]

![[NR-62]]

`:init` ist der Startwert jedes Platzes (kern 4.2 Nr. 2) und bekommt deshalb zu E-REIN-01 aus [[FN-02]], [[FN-12]] und [[FN-13]] auch E-REIN-05 ([[PURE-12]]). Ein `:init` ist eine Stelle: Liegen in ihm `fn` ineinander, zählt für E-REIN-05 nur der äußerste, denn er umfasst die anderen; jeder `fn` bekommt sein E-REIN-01 ([[ADR-0069]]). Liegt ein `:init` in einem anderen, bekommt jeder sein E-REIN-05, mit derselben Meldung, wie [[COLL-58]] es für zwei `:key` ineinander tut:

```python
from dataclasses import replace


@rule('PURE-12')
def state_in_init(facts):
    for i in facts.notes.get('inits', []):
        inside = [(f, owner) for f, owner in facts.notes.get('fns', []) if lies_in(f.path, i.path)]
        outer = [(f, owner) for f, owner in inside if not any(g is not f and lies_in(f.path, g.path) for g, _ in inside)]
        only = replace(facts, notes={**facts.notes, 'fns': outer})
        for f in [*state_in_fn(only), *reading_call_in_branch_of_fn(only), *stateful_call_in_fn(only)]:
            yield Finding('E-REIN-05', f.line, ':init ist der Startwert jedes Platzes und hat keinen eigenen Zustand')
```

## `append`

![[COLL-22]]

![[NR-71]]

![[COLL-23]]

![[COLL-24]]

![[COLL-25]]

![[COLL-26]]

![[COLL-27]]

## Operatoren mit Delegate

![[COLL-28]]

![[COLL-29]]

![[COLL-30]]

![[COLL-31]]

![[COLL-32]]

![[COLL-33]]

![[COLL-34]]

![[COLL-35]]

![[COLL-36]]

![[COLL-37]]

![[COLL-38]]

![[COLL-39]]

![[COLL-40]]

![[COLL-41]]

![[COLL-42]]

![[COLL-43]]

![[COLL-44]]

![[COLL-45]]

## Aggregate

![[COLL-46]]

![[COLL-47]]

![[COLL-48]]

![[COLL-49]]

![[COLL-50]]

![[COLL-51]]

![[COLL-52]]

![[COLL-53]]

![[COLL-59]]

![[NR-55]]

Mit welchen Elementen ein Aggregat rechnet, sagen die Typen, die das Modell nicht prüft. Es rechnet `sum`, `mean`, `min-of` und `max-of` nur über Zahlen, `any` und `all` nur über `Bool` und `count` über alles, und `:else` nur mit einem Wert der Art der Elemente ([[COLL-49]]). Wo die Elemente oder `:else` nicht dazu passen oder es die Art der Elemente nicht sieht, wie an einer leeren Liste, die ein `for-each` liefert, hält es an, auch wenn es an einem einzigen Element oder an einer leeren Sammlung nichts zu rechnen hätte:

```python
TAKES = {'sum': (int, float), 'mean': (int, float), 'min-of': (int, float), 'max-of': (int, float), 'any': (bool,), 'all': (bool,)}


def fitting(node, kind, otherwise):
    """Elements of a kind the aggregate computes with, and :else of the same kind; elsewhere the types decide."""
    head = node.items[0].text
    if head in TAKES and (kind not in TAKES[head] or otherwise is not None and type(otherwise) is not kind):
        not_modelled('signatures', f'{head} in Zeile {node.line} über Elemente oder mit einem :else, mit denen das Modell es nicht rechnet')
```

```fuga clean open=signatures
(sum [true])
```

```fuga clean open=signatures
(all (list Int))
```

```fuga clean open=signatures
(mean [1.0 2.0] :else 0)
```

```fuga clean value=1
(count [true])
```

## Was der Prüfer an einem `for-each` sieht

![[COLL-54]]

![[NR-54]]

Was im Körper eines `for-each` Zustand hat, sagt [[ADR-0042]] Z1: eine Zelle, also ein `prev` im Körper auf einen Namen, den der `for-each` oder sein Körper bindet, ein `every-when`, `(entered?)` in einem eigenen Zweig und ein Operator mit Zustand. Ein `prev` über einem Ausdruck ohne Namen ist eine Zelle am Ort des `prev` ([[PREV-02]]), also im Körper; ein `prev` auf einen Namen von außerhalb liest dessen Zelle, wie im `fn` ([[FN-02]]). Ob ein Operator Zustand hat und ob er an der Stelle seines Aufrufs liest, leitet der Prüfer ab ([[DEFOP-19]], [[DEFOP-17]]); ein Aufruf eines Operators, der dort liest, zählt wie `(entered?)` an der Stelle des Aufrufs. Ob `(entered?)`, das das Bit des Elements selbst liest, Zustand im Körper ist, ist offen ([[NR-57]]), ebenso, ob ein Operator Zustand hat, der ihn nur so hätte.

```python
def own_cell(p, node):
    """A prev over an expression without a name, or on a name bound in this node, makes a cell of its own, as in a fn (FN-02)."""
    return p.target is None or (p.target.binding is not None and lies_in(p.target.binding.place, node.path))


def has_state(node, facts):
    """Does a cell arise in the body of this for-each? Where the model does not know, it stops."""
    body = each_parts(node)[2]
    for p in facts.notes.get('prevs', []):
        if any(lies_in(p.place, b.path) for b in body) and own_cell(p, node):
            return True
    if any(lies_in(n.path, b.path) for n in facts.notes.get('every-whens', []) for b in body):
        return True
    calls = [entry for entry in derived(facts) if any(lies_in(entry[0].path, b.path) for b in body)]
    if any(cell is not None for call_, cell, read, element in calls):
        return True
    reading = facts.notes.get('entered', []) + [call_ for call_, cell, read, element in calls if read is not None]
    entered = [(b, e) for e in reading for b in body if lies_in(e.path, b.path)]
    if any(innermost_context(b, e) == 'branch' for b, e in entered):
        return True
    for b, e in entered:
        open_question('NR-57', f'({e.items[0].text}) in Zeile {e.line} liest das Element des for-each in Zeile {node.line}')
    for call_, cell, read, element in calls:
        if element is not None:
            open_question('NR-57', f'ob der Operator in Zeile {call_.line} im Körper des for-each in Zeile {node.line} Zustand hat: {element}')
    return False
```

Ein Operator, der an der Stelle seines Aufrufs liest, zählt wie `(entered?)` dort. In einem eigenen Zweig des Körpers ist sein Bit Zustand, und `:key` hat etwas, das je Element stehen bleibt ([[COLL-55]]):

```fuga clean value=[true|false],[false|false]
(defop frisch [] -> Bool (entered?))
(for-each [x [1 2] :key x]
  (if (< x 2) (frisch) false))
```

Direkt im Körper liest er das Bit des Elements, und das Modell hält an [[NR-57]] an, ebenso, wo ein Operator Zustand nur über das Bit eines Elements hätte:

```fuga clean open=NR-57
(defop frisch [] -> Bool (entered?))
(for-each [x [1 2] :key x] (frisch))
```

```fuga clean open=NR-57
(defop neu [] -> (List Bool) (for-each [y [1 2]] (entered?)))
(for-each [x [1 2] :key x] (count (neu)))
```

![[COLL-55]]

![[COLL-56]]

![[COLL-57]]

![[NR-57]]

![[COLL-58]]

## Was das Modell noch nicht enthält

> [!missing] gpu-pools
> Ein Pool liegt auf der GPU, außer er trägt `:domain :cpu` (kern 5.1, W7). Was auf der GPU gilt und was dort nicht geht, gehört zum Paket Raster und GPU (kern 6 und 9.2), ebenso Zustand über einer `Seq` auf der GPU. Das Modell kennt nur Pools mit `:domain :cpu`; an jedem anderen hält es an.

```fuga clean open=gpu-pools
(count (pool Float :capacity 8))
```

> [!missing] rasters
> Ein Raster ist keine Sammlung (kern 5.1, E9): Raster werden geliftet und nie durchlaufen, Sammlungen werden durchlaufen und nie geliftet (W4). Aggregate über Raster gehören zum Paket Raster und GPU. Das Modell kennt keine Raster; wo es darauf ankommt, ob ein Aggregat eine Sammlung bekommt, und der Text das nicht zeigt, hält es an.

```fuga clean open=rasters
(let [f (fn [xs] (mean xs (fn [x] x) :else 0))]
  (f [1 2]))
```

> [!missing] smallness
> „Klein“ ist eine abgeleitete Eigenschaft (kern 7 Nr. 15, kern 9.4): Für kleine Rechnungen ist nichts zugesagt, und was nicht klein ist, bleibt stehen, solange sich keiner seiner Eingänge ändert (kern 7 Nr. 14). Daran hängt, ob im Körper eines `for-each` etwas je Element stehen bleibt und `:key` ohne Zustand im Körper deshalb keinen Hinweis gibt ([[COLL-56]]). Das Modell leitet „klein“ nicht ab; es hält an, wo `:key` ohne Zustand im Körper steht, wie Z4 von [[ADR-0052]] es sagt.

```fuga clean open=smallness
(for-each [x [1 2] :key x] (+ x 1))
```

## Kleine Programme

```small
(list {} {})
```

Die übrigen Formen dieses Kapitels stehen nach [[ADR-0061]] nur in Programmen bis 5 Knoten. Was eine Form verlangt, steht fest im Muster und zählt keinen Knoten: der Delegate als `fn` mit so vielen Parametern, wie der Operator ihm gibt; `:max` an `iterate-until`; `:else` an `mean`, `min-of` und `max-of` ([[COLL-48]]); `:capacity` und `:domain :cpu` am Pool, dessen Typ `Int` ist, denn an jedem Pool ohne `:domain :cpu` hält das Modell am Kasten `gpu-pools` an.

```small 5
(range {})
(bounded {} {})
(pool Int :capacity {} :domain :cpu)
(append {} {})
(filter {} (fn [x] {}))
(fold {} {} (fn [x y] {}))
(iterate {} {} (fn [x y] {}))
(iterate-until {} (fn [x y] {}) (fn [x] {}) :max {})
(iterate-all {} {} (fn [x y] {}))
(sum {})
(count {})
(any {})
(all {})
(mean {} :else {})
(min-of {} :else {})
(max-of {} :else {})
```
