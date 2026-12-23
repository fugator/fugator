---
type: chapter
title: "Sammlungen und Schleifen"
status: draft
date: 2026-12-11
needs:
  - "[[48-for-each]]"
  - "[[54-types]]"
  - "[[50-fn]]"
  - "[[52-defop]]"
---
# Sammlungen und Schleifen

Das Kapitel bringt die Regeln des Pakets Sammlungen ([[ADR-0052]]) zu den eingebauten Operatoren über Sammlungen (kern 5.1 und 5.3): wie Listen, Folgen und Pools entstehen, was `append`, `filter`, `fold`, die `iterate`-Formen und die Aggregate rechnen, und was der Prüfer an einem `for-each` sieht, wofür er wissen muss, was für eine Sammlung dort steht. Wie ein `for-each` läuft, steht in [[48-for-each]]; wie die Werte im Modell aussehen, dort unter „Sammlungen als Werte“.

## Aufrufe

Die eingebauten Operatoren über Sammlungen gehören zur Bibliothek ([[COLL-01]]); das Modell kennt sie, wie es die eingebauten Operatoren aus [[20-expressions]] kennt. Ein Aufruf hat seine Argumente, dann seine Angaben paarweise, jede ein Keyword mit ihrem Wert. Die Tabelle nennt für jeden Operator die Zahl seiner Argumente, seine Angaben und an welchen Stellen ein Delegate steht. Ein Delegate ist ein Argument, das der Operator aufruft: ein `fn`, ein Name, an den ein `let` einen `fn` bindet, oder der Name eines `defop`. Der Prüfer meldet die Delegates, damit für sie gilt, was [[FN-05]] für Delegates sagt; für `:init` an einem Pool ebenso, und `:init` schreibt er dazu eigens auf ([[PURE-12]]).

`(list Int)` ist eine leere Liste aus `Int`, so wie [[PREV-08]] einen leeren Startwert mit seinem Typ schreibt; am Kopf eines Pools steht ebenso ein Typ. Dort steht ein Typ, wie ihn [[54-types]] liest. Bindet ein `let` den Namen eines Typs, meint er dort den Wert der Bindung, nicht den Typ ([[LET-08]]); am Kopf eines Pools steht dann kein Typ, und das ist `E-TYP-03` ([[TYPE-09]]):

```fuga finding=E-TYP-03@2
(let [Int 3]
  (count (pool Int :capacity 2 :domain :cpu)))
```

```python
OPERATIONS = {            # head: (number of arguments, None for any; the options it takes; positions of the delegates
                          # that get the value so far as their first parameter, chapter 66)
    'list': (None, (), ()),
    'range': (1, (), ()),
    'bounded': (2, (), ()),
    'pool': (1, (':capacity', ':init', ':domain', ':overflow'), ()),
    'append': (2, (), ()),
    'filter': (2, (), ()),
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
    """The arguments of a call up to its first keyword, then its options by name; None where that does not work out.
    An operation with any number of arguments has no named parameters, so there every keyword is a value (DEFOP-26)."""
    rest = list(node.items[1:])
    if node.items[0].text in OPERATIONS and OPERATIONS[node.items[0].text][0] is None:
        return rest, {}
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


def written_as_type(node, scope, owner, facts):
    """An argument of list or pool written as a type: a name with a capital letter first that nothing but a type
    definition binds, or a type such as (List Int) or (Curve Vec2) (COLL-05, N20). A name a let binds means its value (LET-08)."""
    if is_call(node):
        return node.items[0].text in TYPE_HEADS or node.items[0].text in WITH_ONE_TYPE
    if not (is_name(node) and node.text[:1].isupper()):
        return False
    b = resolve(node, scope, owner).binding
    return b is None or node_at(facts, b.place).items[0].text == 'defrecord'


def scan_operation(node, scope, owner, facts):
    head = node.items[0].text
    parts = call_parts(node)
    args, options = parts or ([a for a in node.items[1:] if not is_keyword(a)], {})    # None is E-AUFRUF-01 (take)
    if parts is not None:
        facts.note('operations', node)
    facts.notes.setdefault('delegates', []).extend(args[i].path for i in OPERATIONS[head][2] if i < len(args))
    if ':init' in options:
        facts.note('delegates', options[':init'].path)
        facts.note('inits', options[':init'])
    if head in ('list', 'pool') and args and (head == 'pool' or len(args) == 1) and written_as_type(args[0], scope, owner, facts):
        facts.note('types-written', args[0].path)
        args = args[1:]
    for a in args + [v for v in options.values() if not is_keyword(v)]:
        scan(a, scope, owner, facts)


for head in OPERATIONS:
    SCANNERS[head] = scan_operation
ALWAYS.update({'count': INT, 'any': BOOL, 'all': BOOL, 'range': list_type(INT)})    # what a call gives whatever its arguments are


def scan_vector(node, scope, owner, facts):
    facts.note('vectors', node)
    for item in node.items:
        scan(item, scope, owner, facts)


def call(f, args, run, node):
    """Call a delegate: a fn or a defop takes the arguments like a call of its name."""
    return f(list(args), run, node)


def elements(collection, node):
    """The values of a collection in its order: of a pool those of its filled places."""
    return [v for i, v in members(collection, node)]
```

Einen Wert auf der GPU und `p` im Delegate von `generate` sieht der Prüfer an der Stelle eines Delegates nicht (Kasten `raster-signatures` in [[67-rasters]]), und das Modell hält beim Rechnen an:

```fuga clean open=raster-signatures
(fold 0 [1 2] (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0))
```

```fuga clean open=raster-signatures
(generate (vox 2 1 1) (fn [p] (iterate 0 3 p)))
```

Die Typen der Operationen nimmt der Prüfer aus den Sätzen, die sie nennen ([[ADR-0063]], T4): ein Element hat einen Typ in einer Liste ([[COLL-05]]), `range` und `bounded` nehmen ein `Int` ([[COLL-10]], [[COLL-12]]), ein Pool trägt den Typ an seinem Kopf und Werte fester Größe, ohne Sammlung und ohne Funktion, auch nicht im Feld eines Records oder im Payload eines Enums ([[COLL-14]], [[COLL-15]]); Texel-Typen sind Zahlen und Enums ohne Payload ([[RASTER-31]]), und an einem anderen Typ als Zahlen, `Bool`, `Id`, `Unit`, Enums ohne Payload und Records daraus hält das Modell dort an (Kasten `texel-types`); `append` hängt eine Sammlung desselben Elementtyps an ([[COLL-22]], [[COLL-27]]), ein Delegate ist eine Funktion mit den Typen, die sein Operator ihm gibt, und `sum`, `mean`, `min-of` und `max-of` gehen über Zahlen, `any` und `all` über `Bool` ([[COLL-50]]). Passt ein Aufruf nicht zur Tabelle, ist es `E-AUFRUF-01` ([[DEFOP-34]]), außer wo [[COLL-42]], [[COLL-46]] und [[COLL-48]] einen anderen Code nennen.

```python
def element_type(collection, node, t):
    """The element type of a collection, once its type is known (N23)."""
    return element_of(collection, node, t, t.var(node.line, left=WAITS))


def same_collection(collection, node, t):
    """What an operation gives that has the type of its collection; any type where that is none (TYPE-30)."""
    out = t.var(node.line, left=WAITS)
    t.soon(lambda: t.becomes(collection if collection_kind_of(collection, t) else ANY, out, node),
           lambda: collection_kind_of(collection, t) is not None)
    return out


def argument(node, k):
    """The k-th argument of a call, from 0."""
    return node.items[k + 1]


def expect_option(want, options, word, node, t):
    """The value of an option of a call, where it names it, has this type."""
    if word in options:
        t.expect(want, options[word], call_parts(node)[1][word], word)


def expect_steps(options, node, t):
    """:max is an Int; a value on the GPU there GPU-27 names."""
    if ':max' in options:
        t.expect(INT, texel_view(options[':max'], t), call_parts(node)[1][':max'], ':max')


WORDED = (':domain', ':overflow')      # options that take a word (COLL-14), which has no type


def take(node, t, words=()):
    """Type the arguments and the options of a call of an operation, checked against its table: what does not fit is
    E-AUFRUF-01 (DEFOP-34), except where COLL-42, COLL-46 and COLL-49 name another code. None where it does not fit; then
    each argument is looked at for itself (FIND-16)."""
    head = node.items[0].text
    parts = call_parts(node)
    count, known, _ = OPERATIONS[head]
    args, options = parts or ((), {})
    more = head in AGGREGATES and len(args) == count + 1  # perhaps a delegate (delegate_by_type)
    wrong = ('mit einer Angabe ohne Wert oder zweimal' if parts is None else
             next((f'braucht {word}' for word in words if word not in options), None) or
             ('passt nicht zu seinen Parametern' if any(w not in known for w in options)
              or count is not None and len(args) != count and not more else None))
    if wrong is not None:
        t.miscalled(node, f'{head} {wrong}')
    if wrong is not None or more:
        each_alone([a for a in node.items[1:] if not is_keyword(a) and not written_type_arg(a, t)], t)
        if more and not with_delegate(node):             # with a fn or a name bound to one COLL-46 has said it
            delegate_by_type(t.types[args[-1].path], node, t)
        return None
    return [None if written_type_arg(a, t) else type_of(a, t) for a in args], {w: type_of(v, t) for w, v in options.items() if w not in WORDED or not is_keyword(v)}


def delegate_by_type(got, node, t):
    """An aggregate with one argument after its collection: is it a function, a name bound to one or a function
    parameter, it is a delegate, E-SAMMLUNG-07 (COLL-47); else E-AUFRUF-01 (DEFOP-34). A number is none, Int or Float."""
    def check():
        if getattr(seen(got, t), 'name', None) == 'Fn':
            t.report('E-SAMMLUNG-07', node.line, f'{node.items[0].text} nimmt genau eine Sammlung und keinen Delegate; for-each davor')
        else:
            t.miscalled(node, f'{node.items[0].text} passt nicht zu seinen Parametern')
    t.soon(check, lambda: not isinstance(seen(got, t), Var) or seen(got, t).number)


def written_type_arg(node, t):
    """Is this argument of list or pool written as a type (COLL-05, N20)? Then scan did not read it."""
    return any(p == node.path for p in t.facts.notes.get('types-written', []))


@typer(*OPERATIONS)
def type_operation(node, t):
    """The types of the operations over collections (T4): the table of ADR-0052 with the types of kern 5."""
    head = node.items[0].text
    if head == 'list' and len(node.items) == 2 and written_type_arg(node.items[1], t):
        return list_type(type_from(node.items[1], t))                  # an empty list of this type (N20)
    if head == 'pool':
        return type_pool(node, t)
    got = take(node, t)
    if got is None:
        return ALWAYS.get(head, ANY)                                  # TYPE-30
    args, options = got
    if head == 'list':
        return items_type(args, node, t)
    args = [ANY if a is None else a for a in args]                    # what is missing is E-AUFRUF-01 (take)
    if head == 'range':
        t.expect(INT, texel_view(args[0], t), argument(node, 0), 'range')    # a value on the GPU there GPU-27 names
        expect_steps(options, node, t)
        return list_type(INT)
    if head == 'bounded':
        t.expect(INT, texel_view(args[1], t), argument(node, 1), 'die Grenze von bounded')
        t.expect(list_type(t.var(node.line)), args[0], argument(node, 0), 'bounded')
        return same_collection(args[0], node, t)
    if head == 'append':
        return type_append(args, node, t)
    if head in ('filter', 'fold'):
        k = 0 if head == 'filter' else 1
        e = element_type(args[k], argument(node, k), t)
        if head == 'filter':
            t.expect(fn_type([e], BOOL), args[1], argument(node, 1), 'der Delegate von filter')
            return same_collection(args[0], node, t)
        t.expect(fn_type([args[0], e], args[0]), args[2], argument(node, 2), 'der Delegate von fold')
        return args[0]
    if head in ('iterate', 'iterate-all'):
        t.expect(INT, texel_view(args[1], t), argument(node, 1), f'die Schrittzahl von {head}')
        t.expect(fn_type([args[0], INT], args[0]), args[2], argument(node, 2), f'der Delegate von {head}')
        expect_steps(options, node, t)
        return list_type(args[0]) if head == 'iterate-all' else args[0]
    if head == 'iterate-until':
        t.expect(fn_type([args[0], INT], args[0]), args[1], argument(node, 1), 'der Schritt von iterate-until')
        t.expect(fn_type([args[0]], one_or_raster(node.line, BOOL, near=False)), args[2], argument(node, 2), 'die Bedingung von iterate-until')
        expect_steps(options, node, t)
        return args[0]
    e = aggregated_type(args[0], argument(node, 0), t)         # the aggregates
    if head == 'count':
        return aggregate_type(INT, args[0], node, t)
    if head in ('any', 'all'):
        t.expect(BOOL, e, argument(node, 0), head)
        return aggregate_type(BOOL, args[0], node, t)
    fits = t.expect(t.var(node.line, number=True), e, argument(node, 0), head)
    expect_option(e, options, ':else', node, t)
    return aggregate_type(e if fits else ANY, args[0], node, t)       # TYPE-30


def aggregated_type(collection, node, t):
    """The type of what an aggregate goes over: of a raster that of its texels (RASTER-54), else of its elements."""
    out = t.var(node.line, left=WAITS)

    def check():
        if shape(collection) in ('Texture', 'Volume'):
            t.becomes(seen(collection, t).args[0], out, node)
        else:
            element_of(collection, node, t, out)
    t.soon(check, lambda: collection_kind_of(collection, t) is not None)
    return out


def aggregate_type(result, collection, node, t):
    """What an aggregate gives: over a raster or a pool on the GPU a value on the GPU (RASTER-84, GPU-61)."""
    out = t.var(node.line, left=WAITS)
    out.texel, out.near = result, True

    def check():
        whole = seen(collection, t)
        on_gpu = shape(whole) in ('Texture', 'Volume') or getattr(whole, 'name', '') == 'Pool' and pool_on_gpu(argument(node, 0), t)
        t.becomes(Con('GpuValue', (result,)) if on_gpu else result, out, node)
    t.soon(check, lambda: collection_kind_of(collection, t) is not None)
    return out


def items_type(args, node, t):
    """A list written out: its elements have one type (COLL-05), and a function is no element (FN-27)."""
    items = node.items[1:] if node.open == '(' else node.items
    e = t.var(node.line, left=None if items else 'empty')
    for a, item in zip(args, items):
        if t.expect(e, a, item, 'ein Element der Liste'):
            no_function(a, item, t, 'E-FUNKTION-02', e)
    return list_type(e)


TYPERS['['] = lambda node, t: items_type([type_of(item, t) for item in node.items], node, t)


def type_append(args, node, t):
    """append: a collection to a list or a pool, both of one element type (COLL-22, COLL-24, COLL-27)."""
    xs, ys = args
    e = element_type(xs, argument(node, 0), t)
    t.expect(e, element_type(ys, argument(node, 1), t), argument(node, 1), 'die Elemente von append')
    return same_collection(xs, node, t)


def type_pool(node, t):
    """pool: its type first, :capacity an Int, :init a function of the place (COLL-14); it carries values of a fixed size (COLL-15)."""
    got, e = take(node, t, (':capacity',)), ANY
    if len(node.items) > 1 and written_type_arg(node.items[1], t):
        e = type_from(node.items[1], t)
        fixed_size(e, node.items[1], pool_on_gpu(node, t), t)
    elif got is not None:
        t.report('E-TYP-03', node.items[1].line, 'am Kopf des Pools steht kein Typ')
    if got is None:
        return Con('Pool', (e,))                          # E-AUFRUF-01 (take), which says nothing against its type (TYPE-30)
    options = got[1]
    expect_option(INT, options, ':capacity', node, t)
    expect_option(fn_type([INT], e), options, ':init', node, t)
    for option, words in ((':domain', (':cpu', ':gpu')), (':overflow', (':ring',))):             # T4: which keywords, the library says
        given = call_parts(node)[1].get(option)
        if given is not None and text_of(given) not in words:
            leave_open(t.facts, 'library', f'{option} {text_of(given)} in Zeile {node.line}')
    return Con('Pool', (e,))
```

Ein `pool` ohne Typ und ohne `:capacity` passt nicht zu seinen Parametern (E-AUFRUF-01, [[DEFOP-34]]); weil er auch kein `:domain :cpu` trägt, hält das Modell daneben bei `gpu-pools` an. Der Prüfer der Typen allein zeigt den Fund:

```pycon
>>> [(f.code, f.line) for f in typed_findings(gather(read('(pool)')), 'E-AUFRUF-01')]
[('E-AUFRUF-01', 1)]
```

Hinter `:domain` und `:overflow` steht ein Schlüsselwort; steht dort ein anderer Ausdruck, prüft der Prüfer ihn wie jeden:

```pycon
>>> [(f.code, f.line) for f in typed_findings(gather(read('(pool Int :capacity 2 :domain (+ 1 true))')), 'E-TYP-09')]
[('E-TYP-09', 1)]
```

Ebenso ohne `:capacity`; der Typ am Kopf wird trotzdem gelesen, und eine Liste hat keine feste Größe ([[COLL-15]]):

```pycon
>>> [(f.code, f.line) for f in typed_findings(gather(read('(pool (List Int))')), 'E-TYP-09')]
[('E-TYP-09', 1)]
```

Am Kopf von `list` oder `pool` ist nur ein Name mit großem Anfangsbuchstaben ein Typ, und an `list` nur als einziges Argument; sonst ist er ein Wert:

```fuga clean open=library
(count (list y))
```

```fuga clean open=library
(count (list Int 1))
```

Ein Argument zu viel passt nicht zu den Parametern; was es enthält, liest der Prüfer trotzdem:

```pycon
>>> facts = gather(read('(count (pool Int y :capacity 2 :domain :cpu))'))
>>> [(f.code, f.line) for f in typed_findings(facts, 'E-AUFRUF-01')], facts.undetermined
([('E-AUFRUF-01', 1)], ['library: Name y in Zeile 1'])
```

Nach `E-AUFRUF-01` legt ein Argument oder eine Angabe zu viel keinen Typ mehr fest ([[FIND-13]]), und kein Argument prüft der Prüfer gegen seinen Parameter ([[FIND-16]]):

```fuga finding=E-AUFRUF-01@1
(range 3 [])
```

Ebenso ein Aufruf, an dem noch alles fehlt; an `iterate-until` fehlt daneben `:max` ([[COLL-42]]):

```fuga finding=E-AUFRUF-01@1
(fold )
```

```fuga finding=E-AUFRUF-01@1
(iterate-all )
```

```fuga finding=E-AUFRUF-01@1,E-SCHLEIFE-01@1
(iterate-until )
```

```fuga finding=E-AUFRUF-01@1
(range 3 :foo [])
```

```fuga finding=E-AUFRUF-01@1
(range 2.5 [])
```

`bounded` gibt eine Sammlung von der Art seiner ersten, `iterate` den Wert und `iterate-all` die Liste der Werte; `:max` ist ein `Int`, und `:else` hat den Typ der Elemente:

```fuga finding=E-TYP-06@1
(not (bounded [true] 1))
```

```fuga clean value=8.5
(+ 0.5 (iterate 1.0 3 (fn [x i] (* x 2.0))))
```

```fuga clean value=15.5
(+ 0.5 (sum (iterate-all 1.0 3 (fn [x i] (* x 2.0)))))
```

```fuga finding=E-TYP-09@1
(iterate 1 3 (fn [x i] x) :max 2.5)
```

```fuga finding=E-TYP-09@1
(mean [1.0 2.0] :else true)
```

Ein Keyword ist an diesen Angaben ein Wert wie jeder andere ([[TYPE-19]]), ebenso an `:capacity` und `:init`; ein Wort nehmen nur `:domain` und `:overflow`:

```fuga finding=E-TYP-09@1
(iterate 1 3 (fn [s i] 2) :max :m)
```

```fuga finding=E-TYP-09@1
(mean [1.0 2.0] :else :m)
```

```fuga finding=E-TYP-09@1
(count (pool Int :capacity 3 :domain :cpu :init :m))
```

![[COLL-01]]

## Über Sammlungen wird nicht geliftet

![[COLL-03]]

![[COLL-04]]

![[COLL-61]]

## Listen und Folgen

![[COLL-05]]

![[COLL-60]]

![[COLL-06]]

![[COLL-07]]

![[COLL-08]]

![[COLL-09]]

![[COLL-10]]

![[COLL-11]]

![[COLL-12]]

![[NR-61]]

![[COLL-63]]

## Was der Text über eine Sammlung zeigt

Für einige Regeln muss der Prüfer wissen, was für eine Sammlung an einer Stelle steht und wie lang sie ist, bevor das Programm läuft. Er sieht es nur, wo der Text es zeigt: an einer Liste in eckigen Klammern oder aus `list` oder `iterate-all`, an `range` und `bounded`, die eine `Seq` liefern ([[COLL-06]]), an einem Pool, an einem Namen, den ein `let` an so etwas bindet, und an `for-each`, `filter`, `append`, `prev`, `if` und `let`, die die Art weitergeben ([[EACH-03]], [[COLL-08]], [[COLL-09]]). Ein `for-each` gibt die Art seiner ersten Sammlung nur weiter, wo der Prüfer sieht, dass sein Körper nicht den Typ `Unit` hat ([[LET-12]]); sonst ist er keine Sammlung, oder der Prüfer weiß es nicht ([[EFFECT-05]]). Ein `if` kann zwei Arten haben, eine je Zweig; eine Art hat die Sammlung dort nur, wenn beide Zweige dieselbe zeigen. Wo der Text es nicht zeigt, etwa an einem Parameter, nimmt der Prüfer den Typ der Sammlung ([[54-types]]): Ein Pool hat den Typ `Pool`, eine Liste und eine `Seq` haben beide den Typ einer Liste ([[COLL-06]]). Am Typ `Pool` ist es ein Pool; am Typ einer Liste ist es eine Liste, wenn sie aus einem Feld kommt, wo eine `Seq` gespeichert wird ([[COLL-08]]), oder wenn das Programm nirgends mit `range` oder `bounded` eine `Seq` bildet. Sonst sagt der Text nicht, was der Compiler dort ableitet, und das Modell hält an ([[NR-89]]). Am Ziel eines `append` hält es dort nur an, wenn das Programm irgendwo mit `range` oder `bounded` eine `Seq` bildet; sonst rechnet es mit dem Wert, der ankommt ([[COLL-22]], [[COLL-65]]). Eine Länge kennt der Prüfer nur, wo der Text sie hinschreibt: an einer Liste und an `range` mit einer Zahl.

Zeigen beide Zweige eines `if` eine Liste, ist das Ziel eines `append` eine Liste, auch wo das Programm anderswo mit `range` eine `Seq` bildet:

```fuga clean value=2
(let [n (count (range 2))]
  (count (append (if true [1] [2]) [n])))
```

An einem Namen folgt der Prüfer nur einem `let`. Heißt eine Methode in einer Instanz `let`, binden ihre Parameter nichts an einen Ausdruck; das Interface kennt hier nur die Bibliothek:

```fuga clean open=library
(instance Lerp Ton (let [a b w] (< w )))
```

```python
def bound_expression(node, facts):
    """The expression a let binds to the name at this node; None where a let does not bind it."""
    for use in facts.uses:
        if use.path == node.path and use.binding is not None:
            if bound_by_let(use.binding, facts):
                return let_parts(node_at(facts, use.binding.place))[1][use.binding.index]
    return None


def built_in(node, facts):
    """The operation a call calls, where no binding hides its name; None for anything else, also for a form that is not
    written as it must be and where the checker does not look (unchecked)."""
    if is_call(node) and not bound_here(node.items[0], facts) and not unchecked(node, facts, node.items[0].text in SCANNERS):
        return node.items[0].text
    return None


def kinds_of(node, facts, seen=()):
    """The kinds a collection here may have, 'list', 'seq', 'pool' or 'gpu-pool', as far as the text shows them; None where it
    does not, and nothing at a form that is like a hole (FIND-12)."""
    if node.path in seen:
        return {None}
    if unchecked(node, facts):
        return set()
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
        if resolved(typing(facts).types.get(each_parts(node)[2][-1].path, ANY)) in (UNIT_TYPE, ANY):
            return {None}                                # a collection only where its body is not Unit (EACH-03, EFFECT-05)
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


def pool_domain(node, t):
    """Does the pool here lie on the GPU: as the text shows it, else as every pool the program makes does; where these
    lie apart, the model stops (box pool-domains)."""
    kind = collection_kind(node, t.facts)
    domains = {k for n in t.facts.notes.get('operations', []) if n.items[0].text == 'pool' for k in kinds_of(n, t.facts)}
    if kind is None and len(domains) > 1:
        leave_open(t.facts, 'pool-domains', f'der Pool in Zeile {node.line} kann auf der CPU oder der GPU liegen')
    return (kind or next(iter(domains), None)) == 'gpu-pool'


POOL_KINDS.append(pool_domain)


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
    return 0 if len(items) == 1 and items[0].path in facts.notes.get('types-written', []) else len(items)


def kinds_in(node, facts):
    """The kinds of the collections of a for-each, as far as the text shows them."""
    return [collection_kind(c, facts) for name, c in each_parts(node)[0]]


def known(node, kinds, facts):
    """The kinds, where the text shows each; where it does not, the type of the collection, as far as it tells them apart."""
    return [kind_by_type(c, node, facts) if k is None else k for (name, c), k in zip(each_parts(node)[0], kinds)]


def kind_by_type(collection, node, facts):
    """A pool on the CPU or on the GPU where the type says Pool and every pool the program makes lies there; a list where the type says List and
    the program forms no Seq (COLL-06: a Seq has the type of a list) or the collection is read from a field, where a Seq
    is stored (COLL-08); otherwise the model stops. None where the
    collection has no type of a collection: there the checker has reported an error, or the model stopped earlier."""
    typ = resolved(typing(facts).types.get(collection.path, ANY))
    if not isinstance(typ, Con):
        return None
    operations = facts.notes.get('operations', [])
    if typ.name == 'Pool':
        domains = {kind for n in operations if n.items[0].text == 'pool' for kind in kinds_of(n, facts)}
        if len(domains) != 1:
            not_modelled('pool-domains', f'die Sammlung des for-each in Zeile {node.line} kann ein Pool auf der CPU oder der GPU sein')
        return domains.pop()
    if typ.name == 'List':
        if not is_field_path(collection) and any(n.items[0].text in ('range', 'bounded') for n in operations):
            open_question('NR-89', f'die Sammlung des for-each in Zeile {node.line} kann eine Seq sein')
        return 'list'
    return None
```

An einem `do` zeigt der Text keine Sammlung, der Typ aber einen Pool. Liegt jeder Pool des Programms auf der CPU, ist es dieser, und ein `:key` über ihm ist ein Fehler ([[COLL-19]]):

```fuga finding=E-SAMMLUNG-03@1
(for-each [p (do (append (pool Int :capacity 2 :domain :cpu) [1 2])) :key p] (prev p 0))
```

Liegt ein Pool des Programms auf der GPU, kann es auch dieser sein, und das Modell hält an (Kasten `pool-domains`):

```fuga clean open=pool-domains
(let [q (pool Int :capacity 2)]
  (for-each [p (do (append (pool Int :capacity 2 :domain :cpu) [1 2])) :key p] (prev p 0)))
```

Benutzt niemand den `fn`, legt nichts den Typ seines Parameters fest ([[FN-08]]); der Prüfer sieht dort keine Sammlung und meldet zum `:key` nichts. Den Zustand im Körper eines `fn` meldet [[FN-02]]:

```fuga finding=E-REIN-01@1
(let [f (fn [xs] (for-each [x xs :key x] (prev x 0)))]
  1)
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

An einem Parameter zeigt erst der Typ, was für eine Sammlung es ist ([[NR-89]]), ebenso am Aufruf eines Namens, den ein `let` bindet, auch wenn er `range` heißt ([[LET-08]]). Wie lang sie ist, zeigt der Text dort nicht, und das Modell hält an ([[NR-54]]):

```fuga clean open=NR-54
(defop f [(xs (List Int))] -> (List Int) (for-each [x xs] (prev x 0)))
(f [1 2])
```

```fuga clean open=NR-54
(let [range (fn [n] [1 2 3])]
  (for-each [i (range 2)] (prev i 0)))
```

Ein `if`, dessen Zweige einen Pool und eine Liste geben, ist `E-TYP-09`: Die Zweige bekommen ihren Typ mit dem Ausdruck ([[TYPE-04]]). Ob die Länge beim Übersetzen feststeht, sieht der Prüfer auch hier nicht, und [[COLL-57]] hält zugleich an [[NR-54]] an:

```fuga finding=E-TYP-09@2 open=NR-54
(let [t (+ (prev t -1) 1)]
  (for-each [x (if (< t 1) (append (pool Int :capacity 2 :domain :cpu) [5]) [5 6])] (prev x 0)))
```

Ein `for-each`, dessen Körper den Typ `Unit` hat, hat ihn selbst ([[EFFECT-05]]) und ist keine Sammlung. Ein `for-each` über ihn läuft über keine Sammlung, und was dann gilt, sagen die Typen ([[EACH-05]]); hier sähe der Prüfer sonst einen `:key` über einer `Seq`:

```fuga finding=E-TYP-07@1
(for-each [y (for-each [x (range 3)] (nothing)) :key y]
  (prev y 0))
```

Am Element einer `range` sieht er, dass es nicht den Typ `Unit` hat, und meldet es vor dem letzten Ausdruck eines Körpers ([[LET-12]]):

```fuga finding=E-TYP-08@1
(for-each [i (range 2)] i (nothing))
```

Den Typ eines `prev` gibt sein Startwert ([[PREV-07]]); hier ist der innere `for-each` eine `Seq`, und der `:key` darüber ist `E-SAMMLUNG-06` ([[COLL-13]]):

```fuga finding=E-SAMMLUNG-06@1
(for-each [y (for-each [x (range 2)] (prev x 0)) :key y]
  (prev y 0))
```

![[COLL-13]]

![[NR-89]]

## Pools

![[COLL-14]]

![[COLL-15]]

![[COLL-73]]

![[COLL-17]]

![[COLL-18]]

![[COLL-19]]

![[COLL-20]]

![[COLL-21]]

![[NR-62]]

![[COLL-64]]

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

![[COLL-65]]

![[COLL-23]]

![[COLL-24]]

![[COLL-25]]

![[COLL-26]]

![[COLL-27]]

## Operatoren mit Delegate

![[COLL-28]]

![[COLL-29]]

![[COLL-30]]

![[COLL-32]]

![[COLL-33]]

![[COLL-34]]

![[COLL-35]]

![[COLL-36]]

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

![[COLL-49]]

![[COLL-50]]

![[COLL-51]]

![[COLL-52]]

![[COLL-53]]

![[COLL-59]]

![[NR-55]]

![[COLL-62]]

Mit welchen Elementen ein Aggregat rechnet, sagen die Typen ([[COLL-50]], [[ADR-0063]] T4): `sum`, `mean`, `min-of` und `max-of` gehen über Zahlen, `any` und `all` über `Bool`, `count` über alles, und `:else` hat den Typ der Elemente. Der Prüfer meldet einen anderen Typ mit `E-TYP-09` ([[TYPE-04]]), auch wenn es an einem einzigen Element oder an einer leeren Sammlung nichts zu rechnen gäbe:

```fuga finding=E-TYP-09@1
(sum [true])
```

```fuga finding=E-TYP-09@1
(all (list Int))
```

Eine Zahl ohne Punkt an der Stelle von `:else` ist ein `Float`, wo die Elemente es sind ([[NUM-08]]):

```fuga clean value=1.5
(mean [1.0 2.0] :else 0)
```

```fuga clean value=1
(count [true])
```

## Was der Prüfer an einem `for-each` sieht

![[COLL-54]]

![[NR-54]]

Was im Körper eines `for-each` Zustand hat, sagt [[ADR-0042]] Z1: eine Zelle, also ein `prev` im Körper auf einen Namen, den der `for-each` oder sein Körper bindet, ein `every-when`, `(entered?)` in einem eigenen Zweig und ein Operator mit Zustand. Ein `prev` über einem Ausdruck ohne Namen ist eine Zelle am Ort des `prev` ([[PREV-02]]), also im Körper; ein `prev` auf einen Namen von außerhalb liest dessen Zelle, wie im `fn` ([[FN-02]]). Ob ein Operator Zustand hat und ob er an der Stelle seines Aufrufs liest, leitet der Prüfer ab ([[DEFOP-19]], [[DEFOP-17]]); ein Aufruf eines Operators, der dort liest, zählt wie `(entered?)` an der Stelle des Aufrufs. Liest `(entered?)` das Bit des Elements selbst, direkt oder über einen solchen Aufruf, hat der Körper Zustand ([[EACH-39]]); ein Operator, der so liest, hat Zustand ([[DEFOP-19]]). Die Stellen sammelt [[48-for-each]] (`state_in`).

```python
STANDING = []             # functions(node, facts): does something stand per element in the body of this for-each? (chapter 71)


def has_state(node, facts):
    """Does a cell arise in the body of this for-each?"""
    return any(state_in(node, facts))
```

Ein Operator, der an der Stelle seines Aufrufs liest, zählt wie `(entered?)` dort. In einem eigenen Zweig des Körpers ist sein Bit Zustand, und `:key` hat etwas, das je Element stehen bleibt ([[COLL-56]]):

```fuga clean value=[true|false],[false|false]
(defop frisch [] -> Bool (entered?))
(for-each [x [1 2] :key x]
  (if (< x 2) (frisch) false))
```

Direkt im Körper liest er das Bit des Elements, und auch das ist Zustand im Körper ([[EACH-39]]), ebenso ein Operator, der Zustand über das Bit eines Elements hat:

```fuga clean value=[true|true],[false|false]
(defop frisch [] -> Bool (entered?))
(for-each [x [1 2] :key x] (frisch))
```

```fuga clean value=[2|2]
(defop neu [] -> (List Bool) (for-each [y [1 2]] (entered?)))
(for-each [x [1 2] :key x] (count (neu)))
```

![[COLL-56]]

![[COLL-57]]

![[NR-57]]

![[COLL-58]]

## Was das Modell noch nicht enthält

> [!missing] pool-domains
> Ob ein Pool auf der CPU oder auf der GPU liegt, sagt `:domain` an der Stelle, an der er entsteht (kern 5.1, W7); sein Typ sagt es nicht ([[54-types]]). Wo der Text an einer Stelle keinen Pool zeigt, der Typ aber einen, und das Programm Pools auf beiden Seiten macht oder keinen, hält das Modell an, wo die Regeln es wissen müssen.

> [!missing] texel-types
> Ein Pool trägt im GPU-Pool Texel-Typen und Records daraus, im CPU-Pool auch `Id` ([[COLL-15]]). Texel-Typen sind nach [[RASTER-31]] von fester Größe aus Zahlen und Enums ohne Payload. Das Modell kennt im Element eines Pools nur Zahlen, `Bool`, `Id`, `Unit`, das wie jeder Typ in einem anderen stehen darf ([[EFFECT-04]]), Enums ohne Payload und Records daraus; an jedem anderen Typ dort, etwa einem `String`, einem Enum mit Payload oder einem Record mit einem `String`, hält es an. Im Pool auf der GPU ist ein Texel eine Zahl oder ein `Bool` ([[RASTER-09]]); dort hält es auch an `Id` als Element, dessen Feld [[GPU-33]] nennt, und an `Unit`, als Element und in einem Feld. Was fehlt, ist der Code: Ob ein solcher Typ dort ein Fehler ist und welcher, sagt kein Text.

```fuga clean open=texel-types
(count (pool String :capacity 2 :domain :cpu))
```

```fuga clean open=texel-types
(defrecord Name (text String))
(count (pool Name :capacity 2 :domain :cpu))
```

```fuga clean open=texel-types
(defenum Wert (Zahl Float) (Leer))
(count (pool Wert :capacity 2 :domain :cpu))
```

Auch auf der GPU: Ein Enum mit Payload hält das Modell an, auch wenn ein Teil des Payloads `Id` ist; [[GPU-33]] nennt nur das Feld eines Records:

```fuga clean open=texel-types
(defenum Marke (Mit Id) (Ohne))
(let [q (pool Marke :capacity 2)] 1)
```

Ist das, was an der Stelle des Typs steht, keiner, ist es `E-TYP-03`, auch für einen Pool auf der GPU:

```fuga finding=E-TYP-03@1
(let [q (pool 3 :capacity 2)] 1)
```

Ein Enum ohne Payload und ein Record aus Zahlen, `Bool` und `Id` stehen im Pool:

```fuga clean value=0
(defenum Stufe (Leise) (Laut))
(count (pool Stufe :capacity 2 :domain :cpu))
```

```fuga clean value=0
(defrecord Teil (alter Float) (id Id) (an Bool))
(count (pool Teil :capacity 2 :domain :cpu))
```

## Kleine Programme

```small
(list {} {})
```

Die übrigen Formen dieses Kapitels stehen nach [[ADR-0061]] nur in Programmen bis 5 Knoten. Was eine Form verlangt, steht fest im Muster und zählt keinen Knoten: der Delegate als `fn` mit so vielen Parametern, wie der Operator ihm gibt; `:max` an `iterate-until`; `:else` an `mean`, `min-of` und `max-of` ([[COLL-48]]); `:capacity` und `:domain :cpu` am Pool, dessen Typ `Int` ist, denn ein Pool ohne `:domain :cpu` liegt auf der GPU ([[GPU-03]]).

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
