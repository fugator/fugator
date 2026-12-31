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
  - "[[61-ports]]"
  - "[[63-transitions]]"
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
SUMMED = {'Int': 0, 'Float': 0.0}      # name of a type that sum and mean take -> its sum over nothing (COLL-50, COLL-72); 73-library adds its own
INSIDE = {}               # class of a vector or a color -> function giving its components, for sum and mean (73-library)


def call_parts(node):
    """The arguments of a call up to its first keyword, then its options by name; None where that does not work out.
    An operation with any number of arguments has no named parameters, so there every keyword is a value (DEFOP-26)."""
    rest = list(node.items[1:])
    if node.items[0].text in OPERATIONS and OPERATIONS[node.items[0].text][0] is None:
        return rest, {}
    n = OPERATIONS[node.items[0].text][0] if node.items[0].text in OPERATIONS else 0      # there a keyword is a value (DEFOP-25)
    args, rest = rest[:n], rest[n:]
    while rest and not is_keyword(rest[0]):
        args.append(rest.pop(0))
    words = rest[0::2]
    if len(rest) % 2 or not all(is_keyword(w) for w in words) or len({w.text for w in words}) != len(words):
        return None
    return args, {w.text: v for w, v in zip(words, rest[1::2])}


def bound_here(atom, facts):
    """Does a binding in sight give the name at this place its meaning?"""
    return atom.path in bound_places(facts)


def bound_places(facts):
    """The places of the uses of a name that a binding in sight gives its meaning, collected once for as many uses as there are."""
    key = 'bound-places', len(facts.uses)
    if key not in facts.notes:
        facts.notes[key] = {u.path for u in facts.uses if u.binding is not None}
    return facts.notes[key]


def written_as_type(node, scope, owner, facts):
    """An argument of list or pool written as a type: a name with a capital letter first that nothing but a type
    definition binds, or a type such as (List Int) or (Curve Vec2) (COLL-05, N20). A name a let binds means its value (LET-08)."""
    if is_call(node):
        return node.items[0].text in (*TYPE_HEADS, *WITH_ONE_TYPE, *WITH_TWO_TYPES) and resolve(node.items[0], scope, owner).binding is None
    if not (is_name(node) and capital(node.text)):
        return False
    b = resolve(node, scope, owner).binding
    return b is None or node_at(facts, b.place).items[0].text == 'defrecord'


def scan_operation(node, scope, owner, facts):
    head = node.items[0].text
    parts = call_parts(node)
    args, options = parts or ([a for a in node.items[1:] if not is_keyword(a)], {})    # None is E-AUFRUF-01 (take)
    if parts is not None:
        facts.note('operations', node)
    delegates = (1,) if head == 'filter' else OPERATIONS[head][2]        # filter gives its delegate only the element
    facts.notes.setdefault('delegates', []).extend(args[i].path for i in delegates if i < len(args))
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

Ein Wert auf der GPU und `p` im Delegate von `generate` sind keine Funktionen:

```fuga finding=E-TYP-09@1
(fold 0 [1 2] (mean (generate (vox 2 1 1) (fn [p] 0.5)) :else 0.0))
```

```fuga finding=E-TYP-09@1
(generate (vox 2 1 1) (fn [p] (iterate 0 3 p)))
```

Die Typen der Operationen nimmt der Prüfer aus den Sätzen, die sie nennen ([[ADR-0063]], T4): ein Element hat einen Typ in einer Liste ([[COLL-05]]), `range` und `bounded` nehmen ein `Int` ([[COLL-10]], [[COLL-12]]), ein Pool trägt den Typ an seinem Kopf und Werte fester Größe, ohne Sammlung und ohne Funktion, auch nicht im Feld eines Records oder im Payload eines Enums ([[COLL-14]], [[COLL-15]]); welche Typen das auf der GPU und auf der CPU sind, sagen [[GPU-84]] und [[COLL-73]]; `append` hängt eine Sammlung desselben Elementtyps an ([[COLL-22]], [[COLL-27]]), ein Delegate ist eine Funktion mit den Typen, die sein Operator ihm gibt, und `sum`, `mean`, `min-of` und `max-of` gehen über Zahlen, `sum` und `mean` auch über Vektoren und Farben ([[COLL-71]]), `any` und `all` über `Bool` ([[COLL-50]]). Passt ein Aufruf nicht zur Tabelle, ist es `E-AUFRUF-01` ([[DEFOP-34]]), außer wo [[COLL-42]], [[COLL-46]] und [[COLL-48]] einen anderen Code nennen.

```python
def element_type(collection, node, t):
    """The element type of a collection, once its type is known (N23)."""
    return element_of(collection, node, t, t.var(node.line, left=WAITS))


def same_collection(collection, node, t, events=None):
    """What an operation gives that has the type of its collection; any type where that is none (TYPE-30). events: what it
    gives where the collection is events, if not events (COLL-74)."""
    out = t.var(node.line, left=WAITS)

    def check():
        kind = collection_kind_of(collection, t)
        t.becomes(events if events and kind == 'Events' else collection if kind else ANY, out, node)
    t.soon(check, lambda: collection_kind_of(collection, t) is not None)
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
        if more:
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
        e = t.var(node.line)
        t.expect(t.listed(e, node), args[0], argument(node, 0), 'bounded')
        return list_type(e)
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
        if head == 'iterate':
            return args[0]
        stage = t.var(node.line)
        unify(stage, args[0], t.trail)
        no_function(args[0], argument(node, 0), t, 'E-FUNKTION-02', stage)            # a function is no element of a list (FN-27)
        return list_type(stage)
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
    adds = head in ('sum', 'mean')                                    # COLL-71
    fits = t.expect(t.var(node.line, number=not adds, added=adds), e, argument(node, 0), head)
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
    t.soon(check, lambda: shape(collection) is not None)
    return out


def aggregate_type(result, collection, node, t):
    """What an aggregate gives: over a raster or a pool on the GPU a value on the GPU (RASTER-84, GPU-61)."""
    out = t.var(node.line, left=WAITS)
    out.texel, out.near = result, True
    t.facts.notes.setdefault('follows', []).append(([collection], out))      # what a hole here leaves open (TYPE-35)

    def check():
        whole = seen(collection, t)
        if whole == ANY:
            return t.becomes(ANY, out, node)              # nothing says whether it is a value here or one on the GPU
        on_gpu = shape(whole) in ('Texture', 'Volume') or getattr(whole, 'name', '') == 'Pool' and pool_on_gpu(argument(node, 0), t)
        if on_gpu is None:
            return t.holes.append(out)                    # it is one of the two, and a hole says which
        t.becomes(Con('GpuValue', (result,)) if on_gpu else result, out, node)
    t.soon(check, lambda: shape(collection) is not None)
    return out


def items_type(args, node, t):
    """A list written out: its elements have one type (COLL-05), and a function is no element (FN-27)."""
    items = node.items[1:] if node.open == '(' else node.items
    e = t.var(node.line, left=None if items else 'empty')
    for a, item in zip(args, items):
        if t.expect(e, a, item, 'ein Element der Liste'):
            no_function(a, item, t, 'E-FUNKTION-02', e, items)
    return list_type(e)


TYPERS['['] = lambda node, t: items_type([type_of(item, t) for item in node.items], node, t)


def type_append(args, node, t):
    """append: a collection to a list or a pool, both of one element type (COLL-22, COLL-24, COLL-27)."""
    xs, ys = args
    e = element_type(xs, argument(node, 0), t)
    t.expect(e, element_type(ys, argument(node, 1), t), argument(node, 1), 'die Elemente von append', whole=False)
    return same_collection(xs, node, t, events=list_type(e))


IN_TEXT['pool'] = {1: 'ein Typ'}


def type_pool(node, t):
    """pool: its type first, :capacity an Int, :init a function of the place (COLL-14); it carries values of a fixed size (COLL-15)."""
    got, e = take(node, t, (':capacity',)), ANY
    if len(node.items) > 1 and written_type_arg(node.items[1], t):
        e = type_from(node.items[1], t)
        fixed_size(e, node.items[1], pool_on_gpu(node, t), t)
    elif got is not None and not is_blank(node.items[1]) and not (is_name(node.items[1]) and like_a_hole(t.use_at[node.items[1].path], t)):
        t.report('E-TYP-03', node.items[1].line, 'am Kopf des Pools steht kein Typ')
    if got is None:
        return Con('Pool', (e,))                          # E-AUFRUF-01 (take), which says nothing against its type (TYPE-30)
    options = got[1]
    expect_option(INT, options, ':capacity', node, t)
    expect_option(fn_type([INT], e), options, ':init', node, t)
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

Ein kleiner Name am Kopf eines Pools ist deshalb kein Typ, auch wenn nichts ihn bindet, und das ist `E-TYP-03`. Was er sonst heißt, weiß das Modell nicht:

```fuga finding=E-TYP-03@1 open=library
(let [a (pool nt :capacity 2)]
  (count a))
```

```fuga finding=E-TYP-03@1 open=library unfinished=2
(let [a (pool nt :capacity 2)]
  (+ (count a) _))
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

Für einige Regeln muss der Prüfer wissen, was für eine Sammlung an einer Stelle steht und wie lang sie ist, bevor das Programm läuft. Er sieht es nur, wo der Text es zeigt: an einer Liste in eckigen Klammern oder aus `list` oder `iterate-all`, an `range` und `bounded`, die eine `Seq` liefern ([[COLL-06]]), an einem Pool, an einem Namen, den ein `let` an so etwas bindet, und an `for-each`, `filter`, `append`, `prev`, `if` und `let`, die die Art weitergeben ([[EACH-03]], [[COLL-08]], [[COLL-09]]). Ein `for-each` gibt die Art seiner ersten Sammlung nur weiter, wo der Prüfer sieht, dass sein Körper nicht den Typ `Unit` hat ([[LET-12]]); sonst ist er keine Sammlung, oder der Prüfer weiß es nicht ([[EFFECT-05]]). Ein `if` kann zwei Arten haben, eine je Zweig; eine Art hat die Sammlung dort nur, wenn beide Zweige dieselbe zeigen. Ein `prev` gibt die Art seines Startwerts; zeigt der Text, dass er einen Pool der anderen Seite schreibt, ist es ein Fehler ([[COLL-78]]), und wo der Text es nicht zeigt, hält das Modell in dem Tick an, der ihn in die Zelle schreibt ([[NR-247]]). Wo der Text es nicht zeigt, etwa an einem Parameter, nimmt der Prüfer den Typ der Sammlung ([[54-types]]): Ein Pool hat den Typ `Pool`, eine Liste und eine `Seq` haben beide den Typ einer Liste ([[COLL-06]]). Am Typ `Pool` ist es ein Pool, am Typ einer Liste eine Liste; ob dort eine `Seq` ankommt, leitet er aus dem Programm ab ([[COLL-69]], Abschnitt „Wo eine `Seq` ankommt“). Eine Länge kennt der Prüfer, wo der Text sie hinschreibt ([[COLL-66]]), und nach einem `for-each` darüber ([[COLL-67]]).

Zeigen beide Zweige eines `if` eine Liste, ist das Ziel eines `append` eine Liste, auch wo das Programm anderswo mit `range` eine `Seq` bildet:

```fuga clean value=2
(let [n (count (range 2))]
  (count (append (if true [1] [2]) [n])))
```

An einem Namen folgt der Prüfer nur einem `let`. Heißt eine Methode in einer Instanz `let`, binden ihre Parameter nichts an einen Ausdruck; `Lerp` hat keine solche Methode ([[IFACE-09]]), ihr Körper ist dennoch zu prüfen ([[IFACE-41]]), und den Typ `Ton` kennt hier nur die Bibliothek:

```fuga finding=E-AUFRUF-01@1,E-TYP-16@1 open=library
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


def computing(facts):
    """The places of the forms and of the calls. A branch or a pattern of a match, a parameter and a type are none, whatever
    name they begin with."""
    if 'computing' not in facts.notes:
        facts.notes['computing'] = {node.path for node in facts.notes.get('forms', []) + [node for node, head in facts.notes.get('calls', [])]}
    return facts.notes['computing']


def built_in(node, facts):
    """The operation a call calls, where no binding hides its name; None for anything else, also for a form that is not
    written as it must be and where the checker does not look (unchecked)."""
    if is_call(node) and not bound_here(node.items[0], facts) and not unchecked(node, facts, node.items[0].text in SCANNERS) \
            and (node.path in computing(facts) or node.path in facts.notes.get('apart', {})):
        return node.items[0].text
    return None


def nobody_knows(node, facts):
    """Is this a hole or a leaf that is wrong wherever a collection stands, a form that is like a hole (FIND-12), or a name
    that nothing binds?"""
    return of_a_hole(node) or isinstance(node, Atom) and not is_other_leaf(node) or unchecked(node, facts) or is_name(node) and any(u.path == node.path and u.binding is None for u in facts.uses)


POOLS = {'pool', 'gpu-pool', 'either-pool'}
SIDES = {'pool', 'gpu-pool'}


def kinds_of(node, facts, seen=()):
    """The kinds a collection here may have, 'list', 'seq', 'pool', 'gpu-pool' or, beside a hole behind :domain, 'either-pool', as
    far as the text shows them; None where it does not, and nothing where each may come (nobody_knows)."""
    if node.path in seen:
        return {None}
    if nobody_knows(node, facts):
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
        domain = text_of((call_parts(node) or ((), {}))[1].get(':domain', node))
        return {{'_': 'either-pool', ':cpu': 'pool'}.get(domain, 'gpu-pool')}
    if head == 'for-each' and each_parts(node) is not None:
        if not gives_collection(node, facts):
            return {None}
        return kinds_of(each_parts(node)[0][0][1], facts, seen)
    if head in ('filter', 'append') and args:
        return kinds_of(args[0], facts, seen) or ({'list'} if head == 'append' else set())      # to a Seq nothing is appended (COLL-65)
    if head == 'prev' and len(args) == 2:                # its cell lies where its start value does (COLL-78)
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


def pool_kinds(facts):
    """Where the pools lie that the program makes, by their kinds."""
    return {k for n in facts.notes.get('operations', []) if n.items[0].text == 'pool' for k in kinds_of(n, facts)}


def pool_sides(node, facts, seen=()):
    """The kinds a pool here may have, as far as the text shows where it comes from; with None where it does not, and nothing
    where nobody knows it. It goes further than kinds_of, which tells a pool from a list and goes through no do."""
    if node.path in seen or nobody_knows(node, facts):
        return set()
    head = built_in(node, facts)
    if head == 'pool':
        return kinds_of(node, facts)
    follow = lambda part: pool_sides(part, facts, (*seen, node.path))
    if head == 'prev':
        return follow(node.items[2])                      # its cell lies where its start value does (COLL-78)
    if is_name(node):
        parts = [bound_expression(node, facts)]
    elif head in ('let', *LAST):
        parts = node.items[-1:]
    elif head == 'match':
        parts = [branch.items[1] for branch in node.items[2:]]
    elif head == 'for-each':
        parts = [each_parts(node)[0][0][1]]
    elif head in ('if', 'filter', 'append'):
        parts = node.items[2:] if head == 'if' else node.items[1:2]
    else:
        return {None}
    return {None} if None in parts else set().union(*map(follow, parts))


def side_of(node, facts):
    """The kind of the pool here, 'pool' on the CPU, 'gpu-pool' or, beside a hole behind :domain, 'either-pool': as the text shows
    it, else as every pool the program makes does. None where these lie apart, and there the model stops (box pool-domains)."""
    sides = pool_sides(node, facts)
    if not sides or None in sides:
        sides = sides - {None} | pool_kinds(facts)
    if 'either-pool' in sides:
        return 'either-pool'
    if len(sides) > 1:
        leave_open(facts, 'pool-domains', f'der Pool in Zeile {node.line} kann auf der CPU oder der GPU liegen')
        return None
    return next(iter(sides), None)


def arriving_here(node, facts):
    """What may arrive here in a program with a hole: 'hole', what will stand in one, 'pool', one that the program makes, and
    None where nobody knows where a value comes from. It goes back from here to each expression that the value may come from,
    through names, calls and what a form gets."""
    if not (facts.notes.get('holes') or facts.notes.get('apart')):
        return set()
    bound, t, seen, todo, found = {u.path: u.binding for u in facts.uses}, typing(facts), set(), [node], set()
    while todo:
        n = todo.pop()
        if n.path in seen or n.path in t.types and final_type(n, t) in (INT, FLOAT, BOOL, STRING):
            continue
        seen.add(n.path)
        what = 'hole' if nobody_knows(n, facts) else 'pool' if built_in(n, facts) == 'pool' else None
        if what or built_in(n, facts) == 'port':         # a hole in main may become a send to it
            found.add(what)
            continue
        parts = comes_from(bound.get(n.path), facts) if isinstance(n, Atom) else handed_on(n, bound, facts)
        found |= {None} if parts is None else set()
        todo += parts or []
    return found


def from_a_hole(node, facts):
    """Can what will stand in a hole of the program arrive here? It says yes also wherever it does not know that."""
    return bool(arriving_here(node, facts) & {'hole', None})


def comes_from(b, facts):
    """The expressions that the value of this name may come from; None where nobody knows all of them."""
    if b is None:
        return []                                        # a literal, or a name the language gives
    binder, operators = node_at(facts, b.place), operators_written(facts)
    head, operator = binder.items[0].text if is_call(binder) else None, any(binder is f for f in operators)
    if names_definition(b, facts):
        return [] if head in ('defrecord', 'defenum') else None
    if head == 'fn':
        known = calls_of_fn(binder, facts) is not None
    else:                                                # what an island or a states binds, its cells and ports hold
        known = operator or head in ('let', 'for-each') or len(b.place) > 1 and text_of(node_at(facts, b.place[:-1]).items[0]) in ('match', 'xfade')
    defaults = [p.items[3] for word, p in param_parts(defop_parts(binder)[1])[1] if len(p.items) == 4] if head == 'defop' else []
    return known and [node_at(facts, q) for q in value_places(b, [()], facts)] + defaults or None


def handed_on(node, bound, facts):
    """The expressions in this one that may give its value, or bring what lies in it."""
    head, bodies = built_in(node, facts), forms_run(node, facts)
    if bodies:
        return [f.items[-1] for f in bodies]             # its parameters lead to the arguments
    if head in ('let', 'fn', *LAST):
        return node.items[-1:]
    if head == 'if':
        return node.items[2:]
    if head == 'match':                                  # what it matches comes through the names of a pattern
        return [branch.items[1] for branch in node.items[2:]]
    b = bound.get(node.items[0].path) if is_call(node) else None
    if is_call(node) and (is_blank(node.items[0]) or b is not None and not names_definition(b, facts)):
        return node.items[:1]                            # what it gives, says only the function, which nobody knows here
    pool = getattr(final_type(node, typing(facts)), 'name', '') == 'Pool'      # its elements say nothing about where it lies
    if head == 'for-each':
        return [each_parts(node)[0][0][1], node.items[-1]][:2 - pool]
    if head in ('filter', 'append') and pool:
        return node.items[1:2]
    return node.items                                    # the name of a form, or one that the language gives, brings nothing


def pool_kind(node, facts):
    """The kind of the pool here (side_of), also where only its type says that it is one; None for what is none, 'some-pool'
    where the text does not show the side and a hole may bring a pool of either here (FIND-17)."""
    if getattr(final_type(node, typing(facts)), 'name', '') == 'Pool':
        sides = pool_sides(node, facts)
        return 'some-pool' if not sides or None in sides and from_a_hole(node, facts) else side_of(node, facts)
    kind = collection_kind(node, facts)                    # beside an error the type may be missing
    return kind if kind in POOLS else None


def lies_on_the_gpu(node, t):
    """Does the pool here lie on the GPU? None where only a hole can bring it: then nobody knows (FIND-17)."""
    return None if arriving_here(node, t.facts) == {'hole'} else {'pool': False, 'gpu-pool': True}.get(side_of(node, t.facts))


POOL_KINDS.append(lies_on_the_gpu)


def on_one_side(original):
    """The type of a prev as before. A pool that it writes lies on the side of its start value (COLL-78); the model stops where
    the text shows both for that (NR-247)."""
    def typed(node, t):
        begins, writes = pool_sides(node.items[2], t.facts), pool_sides(node.items[1], t.facts, (node.path,)) & SIDES
        if len(begins) == 1 and begins < SIDES and writes - begins:
            t.report('E-TYP-05', node.line, 'der prev schreibt einen Pool auf der anderen Seite als sein Startwert: CPU und GPU; ein :domain am Startwert gleicht sie an')
        elif begins == SIDES and writes:
            leave_open(t.facts, 'NR-247', f'der Pool im prev in Zeile {node.line} wechselt zwischen CPU und GPU')
        return original(node, t)
    return typed


TYPERS['prev'] = on_one_side(TYPERS['prev'])


SIDE = 'side'


def looked_back(trees):
    """The cells that a prev looks back at, each with its line, in a program that makes pools on both sides."""
    facts = facts_of(trees)
    prevs = [p for p in facts.notes.get('prevs', []) if p.head == 'prev'] if SIDES <= pool_kinds(facts) else []
    return {(SIDE, *((b.place, b.name) if b else (p.place, None))): p.line for p in prevs for b in [p.target and p.target.binding]}


TYPED.append(looked_back)


def beginning(original):
    """The value of a prev as before; where it is the start value, the tick notes it."""
    def eval_prev(node, env, run):
        value, cell = original(node, env, run), cell_of(node, env)
        if cell not in run.cells:
            run.begun.append((node, cell, value))
        return value
    return eval_prev


FORMS['prev'] = beginning(FORMS['prev'])


def pools_in(value, at=()):
    """Where the pools in a value stand, each with whether it lies on the GPU."""
    if isinstance(value, Pool):
        return {at: value.gpu}
    parts = enumerate(value) if isinstance(value, tuple) else getattr(value, '__dict__', {}).items()
    return {place: gpu for k, part in parts for place, gpu in pools_in(part, at + (k, getattr(value, 'name', None))).items()}


def on_the_same_side(run):
    """The model stops where a tick puts a pool into a cell that lies on the other side than the one that stood there, in the
    value before or in the start value (NR-247)."""
    for cell, value in run.fresh.items():
        line = run.types.get((SIDE, written(cell[0]), cell[1]))
        pairs = [(start, read_from_cell(node, cell, value, run)) for node, c, start in run.begun if c == cell]
        if not pairs and cell in run.cells and not any(lies_in(cell[0], part) for part in run.anew):
            pairs = [(run.cells[cell], value)]
        for before, after in pairs if line else ():
            stood = pools_in(before)
            if any(stood.get(at, gpu) != gpu for at, gpu in pools_in(after).items()):
                open_question('NR-247', f'der Pool im prev in Zeile {line} wechselt zwischen CPU und GPU')


KEEPING.append(on_the_same_side)


def fixed_length(node, facts, seen=(), unknown=None, lone=math.inf):
    """The length of a collection where it is fixed at compile time (COLL-66, COLL-67); None where it is not (COLL-68).
    unknown: what counts as that of an expression nobody knows, for one of a fixed length may stand there (TYPE-35).
    lone: what counts as that of a list of one hole, which is 1, or 0 where a type comes into it (COLL-54)."""
    if node.path in seen:
        return None
    if nobody_knows(node, facts):
        return unknown
    seen += (node.path,)
    if isinstance(node, Seq) and node.open == '[':
        return written_length(node.items, facts, lone)
    if is_name(node):
        e = bound_expression(node, facts)
        return None if e is None else fixed_length(e, facts, seen, unknown, lone)
    head = built_in(node, facts)
    if head is None:
        return None
    args = node.items[1:]
    if head == 'list':
        return written_length(args, facts, lone)
    if head == 'range' and len(args) == 1 and is_blank(args[0]):
        return unknown
    if head == 'range' and len(args) == 1 and is_number(args[0]) and '.' not in args[0].text:
        return max(integer(args[0].text), 0)
    if head == 'for-each' and each_parts(node) is not None and gives_collection(node, facts):
        pairs, options, body = each_parts(node)
        lengths = [fixed_length(c, facts, seen, unknown, lone) for name, c in pairs]
        return None if None in lengths else lengths[0] if ':wrap' in options and all(lengths) else min(lengths)
    return None


def gives_collection(node, facts):
    """Is this for-each a collection? Not where its body is Unit (EACH-03, EFFECT-05)."""
    return resolved(typing(facts).types.get(each_parts(node)[2][-1].path, ANY)) != UNIT_TYPE


def written_length(items, facts, lone):
    """How many elements a list has that is written out: (list Int) and [Int] have none."""
    if len(items) != 1:
        return len(items)
    return lone if is_blank(items[0]) else 0 if items[0].path in facts.notes.get('types-written', []) else 1


def kinds_in(node, facts):
    """The kinds of the collections of a for-each, as far as the text shows them."""
    return [collection_kind(c, facts) for name, c in each_parts(node)[0]]


def known(node, kinds, facts):
    """The kinds, where the text shows each; where it does not, the type of the collection, as far as it tells them apart."""
    return [kind_by_type(c, node, facts) if k is None else k for (name, c), k in zip(each_parts(node)[0], kinds)]


def line_beside(node, are, wrong, facts):
    """The line where the collections of this for-each may not stand beside each other, each being what are says, or None
    where wrong says that they may: the line of the for-each, or where they may without a parameter whose type a call
    brought, that of the argument (TYPE-32)."""
    t, beside = typing(facts), []
    for c, what in sorted(((c, what) for (name, c), what in zip(each_parts(node)[0], are)), key=lambda one: t.brought(one[0]) is not None):
        beside.append(what)
        if wrong(beside):
            return node.line if t.brought(c) is None else t.origin(c).line
    return None


def kind_by_type(collection, node, facts):
    """A pool on the CPU or on the GPU where the type says Pool and every pool the program makes lies there; a list where
    the type says List: a Seq has that type too (COLL-06), and where one arrives, seq_ways says. None where the
    collection has no type of a collection: there the checker has reported an error, or the model stopped earlier."""
    typ = resolved(typing(facts).types.get(collection.path, ANY))
    if not isinstance(typ, Con):
        return None
    if typ.name == 'Pool':
        domains = pool_kinds(facts)
        if 'either-pool' in domains:
            return 'either-pool'
        if len(domains) != 1:
            not_modelled('pool-domains', f'die Sammlung des for-each in Zeile {node.line} kann ein Pool auf der CPU oder der GPU sein')
        return domains.pop()
    return 'list' if typ.name == 'List' else None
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

Ebenso an einem Aggregat, das ihn über einen Parameter bekommt:

```fuga clean open=pool-domains
(let [g (pool Int :capacity 2)
      c (pool Int :capacity 2 :domain :cpu)
      f (fn [ps] (sum ps))]
  (f g))
```

Steht hinter `:domain` noch ein Loch, kann es jeder von beiden sein, und der Prüfer meldet nichts ([[FIND-17]]):

```fuga clean value=_ unfinished=1
(for-each [p (do (append (pool Int :capacity 2 :domain _) [1 2]))] (entered?))
```

Bringt erst ein Loch den Pool, weiß auch niemand, wo er liegt. Über einem auf der GPU gibt `count` einen Wert der GPU ([[GPU-61]]), und der ist in `range` ein Fehler; über einem auf der CPU ist es ein `Int`:

```fuga clean value=_ unfinished=1
(let [qs _
      y (if true qs (pool Int :capacity 2))]
  (range (count qs)))
```

```fuga clean value=[0|1|2]
(let [qs (pool Int :capacity 3 :domain :cpu :init (fn [i] i))
      y (pool Int :capacity 2)]
  (range (count (if true qs qs))))
```

Umgekehrt nimmt `readback` nur einen Wert der GPU:

```fuga clean value=0 unfinished=1
(let [qs _
      y (if true qs (pool Int :capacity 2 :domain :cpu))]
  (readback (count qs) 0))
```

Der Prüfer folgt dem Loch auch durch ein `for-each`, dessen Körper nichts darüber sagt, und durch einen Parameter. Gibt ein anderer Aufruf dort einen Pool des Programms, ist der Fehler sicher ([[FIND-18]]):

```fuga clean value=_ unfinished=1
(let [qs _
      y (if true qs (pool Int :capacity 2))
      f (fn [ps] (range (count (for-each [p ps] (+ p (count [y]))))))]
  (f qs))
```

```fuga finding=E-LIFT-01@2 unfinished=1
(let [qs _
      f (fn [ps] (if (= 0 (count ps)) 1 2))]
  (+ (f qs) (f (pool Int :capacity 2))))
```

Was der Körper eines `for-each` über einem Pool rechnet, und was `append` anhängt, sagt nicht, wo das Ergebnis liegt:

```fuga clean value=_ unfinished=1
(let [qs _
      y (if true qs (pool Vec2 :capacity 2))
      f (fn [ps] (range (count (for-each [p ps] (+ p (sum y))))))]
  (f qs))
```

```fuga clean value=0 unfinished=1
(let [qs _
      y (if true qs (pool Vec2 :capacity 2 :domain :cpu))]
  (readback (count (append qs [(sum y)])) 0))
```

Aus einer Liste kommt der Pool, den der Körper in sie bringt:

```fuga clean value=_ unfinished=1
(let [qs _
      y (if true qs (pool Int :capacity 2))]
  (for-each [p (for-each [i [1]] qs)] (range (count p))))
```

Bringt er einen Pool des Programms in sie, ist der Fehler sicher, auch neben einem Loch ([[FIND-18]]):

```fuga finding=E-GPU-02@3 unfinished=1
(let [qs _
      y (pool Int :capacity 2)]
  (for-each [p (for-each [i [1]] y)] (range (count p))))
```

Ruft das Programm etwas auf, das erst in ein Loch kommt, weiß niemand, was der Aufruf gibt. Er bringt nicht den Pool, den er bekommt:

```fuga clean value=_ unfinished=1
(let [z (_ (pool Int :capacity 2))
      y (if true z (pool Int :capacity 2))]
  (range (count z)))
```

```fuga clean value=_ unfinished=1
(let [z _
      y (if true (z (pool Int :capacity 2)) (pool Int :capacity 2))]
  (range (count (z (pool Int :capacity 2)))))
```

Ebenso eine Form, die falsch geschrieben ist ([[FIND-12]]):

```fuga finding=E-FORM-02@1
(let [z (if (pool Int :capacity 2))
      y (if true z (pool Int :capacity 2))]
  (range (count z)))
```

Führt der Text zu dem Pool, weiß der Prüfer es auch dann, durch `for-each`, `filter`, `append`, `prev`, `if` und `let`:

```pycon
>>> zwei = """(let [a (pool Int :capacity 2 :domain :cpu)
...       b (pool Int :capacity 2)
...       c (append a [4])
...       t (prev t true)]
...   (for-each [x {} :key x] (prev x 0)))"""
>>> wege = ['(for-each [y a] (+ y 1))', '(filter a (fn [y] (< 1 y)))', '(append a [5])', '(prev c a)', '(if t a c)', '(let [d 1] a)']
>>> [[(f.code, f.line) for f in RULES['COLL-19'](gather(read(zwei.format(w))))] for w in wege]
[[('E-SAMMLUNG-03', 5)], [('E-SAMMLUNG-03', 5)], [('E-SAMMLUNG-03', 5)], [('E-SAMMLUNG-03', 5)], [('E-SAMMLUNG-03', 5)], [('E-SAMMLUNG-03', 5)]]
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

An einem Parameter zeigt erst der Typ, was für eine Sammlung es ist, ebenso am Aufruf eines Namens, den ein `let` bindet, auch wenn er `range` heißt ([[LET-08]]). Wie lang sie ist, zeigt der Text dort nicht ([[COLL-68]]):

```fuga finding=W-ZUSTAND-02@1 value=[0|0],[1|2]
(defop f [(xs (List Int))] -> (List Int) (for-each [x xs] (prev x 0)))
(f [1 2])
```

```fuga finding=W-ZUSTAND-02@2 value=[0|0|0],[1|2|3]
(let [range (fn [n] [1 2 3])]
  (for-each [i (range 2)] (prev i 0)))
```

Ein `if`, dessen Zweige einen Pool und eine Liste geben, ist `E-TYP-09`: Die Zweige bekommen ihren Typ mit dem Ausdruck ([[TYPE-04]]). Was für eine Sammlung es ist, weiß der Prüfer dann nicht, und zur Länge meldet er nichts:

```fuga finding=E-TYP-09@2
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

![[COLL-78]]

![[NR-247]]

![[COLL-64]]

`:init` ist der Startwert jedes Platzes (kern 4.2 Nr. 2) und bekommt deshalb zu E-REIN-01 aus [[FN-02]], [[FN-12]] und [[FN-13]] auch E-REIN-05 ([[PURE-12]]), gefunden wie im `:init` eines Lesers ([[PORT-31]]). Ein `:init` ist eine Stelle: Was in ihm Zustand hat, bekommt E-REIN-05 einmal, wie viele `fn` auch darum liegen; jeder `fn` bekommt sein E-REIN-01 ([[ADR-0069]]). Liegt ein `:init` in einem anderen, bekommt jeder sein E-REIN-05, mit derselben Meldung, wie [[COLL-58]] es für zwei `:key` ineinander tut:

```python
@rule('PURE-12')
def state_in_init(facts):
    return state_in_init_of(':init, der Startwert jedes Platzes,', facts.notes.get('inits', []), facts)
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

![[COLL-71]]

![[COLL-72]]

![[COLL-59]]

![[NR-55]]

![[COLL-62]]

![[COLL-77]]

Mit welchen Elementen ein Aggregat rechnet, sagen die Typen ([[COLL-50]], [[ADR-0063]] T4): `sum`, `mean`, `min-of` und `max-of` gehen über Zahlen, `sum` und `mean` auch über Vektoren und Farben ([[COLL-71]]), `any` und `all` über `Bool`, `count` über alles, und `:else` hat den Typ der Elemente. Der Prüfer meldet einen anderen Typ mit `E-TYP-09` ([[TYPE-04]]), auch wenn es an einem einzigen Element oder an einer leeren Sammlung nichts zu rechnen gäbe:

```fuga finding=E-TYP-09@1
(sum [true])
```

```fuga finding=E-TYP-09@1
(all (list Int))
```

Zeigt erst ein Aufruf, was die Sammlung trägt, hält der Prüfer es dann gegen `:else` und gegen alles, was schon feststeht; das gilt auch für die Namen eines `for-each`:

```fuga finding=E-TYP-09@1
(let [f (fn [xs] (max-of xs :else 0.5))]
  (f [true]))
```

```fuga finding=E-TYP-09@1
(let [f (fn [xs] (for-each [x xs] (if x 1 2)))]
  (f [1]))
```

Dass es Zahlen sein müssen, sagt schon `max-of`; eine 0 an der Stelle von `:else` sagt nicht mehr. Falsch ist dann das Argument, wie ohne `:else` ([[TYPE-32]]):

```fuga finding=E-TYP-09@2
(let [f (fn [xs] (max-of xs :else 0))]
  (f [true]))
```

Eine Zahl ohne Punkt an der Stelle von `:else` ist ein `Float`, wo die Elemente es sind ([[NUM-08]]):

```fuga clean value=1.5
(mean [1.0 2.0] :else 0)
```

```fuga clean value=1
(count [true])
```

## Events an einem Listenoperator

Ein Port mit Events gibt eine Sammlung, die nur diesen Tick lebt ([[PORT-05]]). `for-each`, `fold` und die Aggregate gehen über sie wie über jede ([[EACH-03]], [[COLL-34]], [[COLL-46]]); die Operatoren, die eine Liste nehmen, nehmen sie auch:

![[COLL-74]]

![[COLL-75]]

![[COLL-76]]

## Wo eine `Seq` ankommt

![[COLL-69]]

![[COLL-70]]

Der Prüfer folgt dazu jedem Wert von dort, wo er entsteht, dorthin, wo er ankommt: durch Namen, Aufrufe und Delegates. Den Körper jedes `fn` und jedes `defop` liest er einmal ohne Aufruf, mit Parametern, von denen er nichts weiß, und einmal für jeden Aufruf. Folgt er einem Aufruf der Funktion von außen, zählt für [[GPU-41]] und [[GPU-84]] die Lesung ohne Aufruf nicht mehr, außer die Funktion geht auch an eine Stelle, der er nicht folgt. Dass eine Liste aus einem solchen Parameter kommt, auch aus dem Aufruf eines Parameters, der eine Funktion ist, merkt er sich auch dort, wo ein `if` oder `match` daneben eine andere gibt: Ruft niemand die Funktion auf, ist sie für den Text eine Liste ohne Länge ([[GPU-41]]). Bekommt irgendwo im Programm eine Methode eine Funktion oder eine `Seq`, hält das Modell dort an, denn womit sie ihre Argumente aufruft, verfolgt er nicht. Der Weg zu einem Ausdruck sind die Aufrufe, durch die der Prüfer es erreicht, von außen nach innen; ein `fn`, der im Aufruf seines Operators steht, macht den Weg nicht länger. An einer `Seq` merkt er sich den ersten Aufruf, der sie übergibt; dort steht ein Fehler über ihr. Kommt sie aus diesem Aufruf zurück, übergibt er sie nicht mehr, und was ein `fn` außerhalb seines Aufrufs liest, übergibt sein Aufruf nicht. Ruft ein Operator sich mit denselben Argumenten wieder auf, folgt der Prüfer ihm nicht noch einmal; er liest das Programm so oft, bis sich nicht mehr ändert, was die Funktionen geben. Eine `Seq` geben `range` und `bounded`, dazu `for-each` und `filter` über einer `Seq` ([[COLL-06]], [[COLL-09]]); aus einem `prev`, einem Feld und einem Payload kommt eine Liste ([[COLL-08]]). Ein Element einer Liste wird dort nicht gespeichert und bleibt, was es ist.

```python
@dataclass(frozen=True)
class Shape:
    """What the checker derives of a value (COLL-69): whether it is a Seq, its elements, and the functions it can be."""
    kinds: frozenset = frozenset([False])    # True: a Seq; False: none; both: a branch decides; empty: not known here; None: what a method gives; '?': what an operator the model does not have gives, or a hole; the path of a fn or defop: its parameter, where it is read without a call
    inside: object = None                    # the Shape of its elements, where one of them can be a collection or a function
    functions: frozenset = frozenset()       # each the path of a fn or defop, with the number of the names around it (Following.fn)
    passed: frozenset = field(default=frozenset(), compare=False)    # for each Seq the first call that passes it on to
                                                                     # where it is now, as a way; None where none does


PLAIN, UNSEEN = Shape(), Shape(frozenset())
METHOD = Shape(functions=frozenset([(None, None)]))      # which instance it is, the checker does not follow
LOST = Shape(frozenset([None]))              # what the checker does not follow
UNHEARD = Shape(frozenset(['?']))            # from an operator the model does not have; there it stops at the box library anyway; or from a hole
LAST = ('do', 'reset-when', 'every-when', 'every')     # they give what their last expression gives
IN_PARENTHESES = ('match', 'xfade')                # their branches stand in parentheses: (muster ausdruck)


def one_of(shapes):
    """What a value is that is one of these. Where it can be a function that the checker does not follow, or one of more than
    twenty, it follows none of them."""
    insides = [s.inside for s in shapes if s.inside is not None]
    functions = frozenset(f for s in shapes for f in s.functions)
    return Shape(frozenset(k for s in shapes for k in s.kinds), one_of(insides) if insides else None,
                 functions if len(functions) <= 20 and not METHOD.functions <= functions else METHOD.functions,
                 frozenset(w for s in shapes for w in s.passed))


def handed(shape, before, now):
    """This Shape where each Seq in it that the call `before` passed on is passed on by `now`; None is no call."""
    return Shape(shape.kinds, None if shape.inside is None else handed(shape.inside, before, now), shape.functions,
                 frozenset(now if w == before else w for w in shape.passed))


def passes(shape):
    """The calls that passed on each Seq in this Shape, level by level; two Shapes are the same without them."""
    return () if shape is None else (shape.passed, *passes(shape.inside))


def may_carry(shape):
    """Can this Shape bring a Seq to where the checker does not follow it: as itself, as an element or in a function?"""
    return bool(shape.kinds & {True, None} or shape.functions) or shape.inside is not None and may_carry(shape.inside)


def cut(shape, levels=10):
    """This Shape as so many lists in each other: with an error of the types a list can lie in itself without end."""
    if shape.inside is None:
        return shape
    return Shape(shape.kinds, cut(shape.inside, levels - 1) if levels > 1 else LOST, shape.functions, shape.passed)


def of_parameters(kinds):
    """Those of the kinds that say: a parameter where its function is read without a call."""
    return frozenset(k for k in kinds if isinstance(k, tuple))


def element_shape(shape):
    """What an element of this collection is."""
    return Shape(shape.kinds - {True, None}) if shape.inside is None else shape.inside


def parameter_places(f):
    """Where a fn or defop binds each parameter, by its position or the word of a named one, and the defaults by that place."""
    if f.items[0].text == 'fn':
        return {i: i for i in range(len(fn_parts(f)[0]))}, {}
    params = defop_parts(f)[1]
    (positional, named), at = param_parts(params), {id(p): i for i, p in enumerate(params)}
    return ({**{i: at[id(p)] for i, p in enumerate(positional)}, **{w.text: at[id(p)] for w, p in named}},
            {at[id(p)]: p.items[3] for w, p in named if len(p.items) == 4})


class Following:
    """Follows each value through the program (see the text above): self.at[path][way] is what arrives at the expression at
    this path on this way, the way being the paths of the calls."""
    most = 20000                                         # calls that it follows in a program

    def __init__(self, facts):
        self.facts, self.gives, self.endless, self.around, self.numbers, self.depths = facts, {}, set(), [{}], {}, {}
        self.calls = 0
        self.meant = {use.path: use.binding for use in facts.uses if use.binding is not None}
        self.defops = {node.path for node in facts.notes.get('defop-bodies', [])}
        self.heard, self.loose = computing(facts), {use.path for use in loose_uses(facts)}
        before = None
        while before != (self.gives, self.endless):      # until what the functions give no longer changes
            before, self.at, self.open, self.gone = (dict(self.gives), set(self.endless)), {}, [], False
            self.called, self.unfit, self.away = set(), set(), set()     # paths of functions: with a call from outside that it follows, with one that does not fit, handed on to where it does not follow
            for node in facts.top:
                self.follow(node, {}, ())

    def follow(self, node, names, way):
        shape, ways = cut(self.shape(node, names, way)), self.at.setdefault(node.path, {})
        ways[way] = one_of([ways[way], shape]) if way in ways else shape
        return ways[way]

    def lost(self, node, shape):
        """Can something arrive at this expression that the checker does not follow?"""
        return (None in shape.kinds or shape.kinds == of_parameters(shape.kinds) and (self.gone or bool(shape.kinds & self.away))
                or any(lies_in(node.path, path) for path in self.endless))

    def arriving(self, node):
        """By way what arrives at this expression. The reading of a function without a call is none once a call of it is
        followed, unless others can call it too, where the checker does not follow. Where nothing else arrives, the functions
        call only each other, and it stands for the list they take; but not beside a call that does not fit (FIND-16)."""
        ways, told = self.at.get(node.path, {(): UNSEEN}), (self.called | self.unfit) - self.away
        from_a_call = {way: replace(s, kinds=s.kinds - told) for way, s in ways.items() if not s.kinds or s.kinds - told}
        return from_a_call or {way: s for way, s in ways.items() if not s.kinds & self.unfit}

    def hand_away(self, shapes):
        """These go to where the checker does not follow them: each function in them can be called there with anything."""
        for s in shapes:
            for path, around in s.functions:
                if path is not None and path not in self.away:
                    self.away.add(path)
                    self.hand_away(self.around[around].values())

    def each(self, nodes, names, way):
        return [self.follow(n, names, way) for n in nodes]

    def shape(self, node, names, way):
        if not isinstance(node, Seq):
            return self.name(node, names) if node.path in self.meant else UNHEARD if is_blank(node) else PLAIN
        if not is_call(node):
            inside = one_of(self.each(node.items, names, way))
            return UNHEARD if node.open == '(' else Shape(inside=inside)     # a call without a name is like a hole (box values)
        head, args, parts = node.items[0], node.items[1:], self.facts.notes.get('apart', {}).get(node.path)
        if parts is not None:                            # not written as it must be: like a hole (FIND-12)
            self.each(parts, names, way)
            return UNHEARD
        known = None if head.path in self.meant else head.text
        if known == 'let' and let_parts(node) is not None:
            for i, e in enumerate(let_parts(node)[1]):
                names = {**names, (node.path, i): self.follow(e, names, way)}
            return self.each(let_parts(node)[2], names, way)[-1]
        if known == 'fn' and fn_parts(node) is not None:
            self.each(fn_parts(node)[1], names, way)
            return self.fn(node.path, names)
        if node.path in self.defops:                     # what it gives, it gives to its calls
            self.each([*parameter_places(node)[1].values(), *split_options(defop_parts(node)[3])[1]], names, way)
            return PLAIN
        if known == 'for-each' and each_parts(node) is not None:
            return self.elements(node, names, way)
        if known in IN_PARENTHESES:
            whole = self.follow(args[0], names, way)     # a name as the whole pattern is the value itself (MATCH-02)
            return one_of([self.follow(e.items[1], {**names, (e.path, 0): whole} if is_name(e.items[0]) else names, way)
                           for e in args[1:] if isinstance(e, Seq) and len(e.items) == 2])
        given = self.each(args, names, way)
        if known is None:
            parts, shapes = call_parts(node), {a.path: s for a, s in zip(args, given)}
            if parts is None:
                return UNSEEN                            # E-AUFRUF-01 (DEFOP-34)
            given = {k: shapes[a.path] for k, a in [*enumerate(parts[0]), *parts[1].items()]}
            return self.call(self.name(head, names), given, node, way, written=True)
        if known == 'if' and len(given) == 3:
            return one_of(given[1:])
        if known in LAST and given:
            return given[-1]
        if known == 'or-else' and len(given) == 2:       # what is in the Some is stored there
            return one_of([PLAIN, given[1]])
        return self.operation(known, given, node, way) if node.path in self.heard else UNHEARD

    def fn(self, path, names):
        """The fn or defop at this path, with the names around it. The same names have the same number, so that it takes one
        step to compare two functions, however many lie in the names around them."""
        key = frozenset((place, s, passes(s)) for place, s in names.items())
        if key not in self.numbers:
            self.numbers[key] = len(self.around)
            self.around.append(names)
        if self.depth(path, self.numbers[key]) < 5:
            return Shape(functions=frozenset([(path, self.numbers[key])]))
        called = [call[0][0] for call in self.open]      # who calls itself here hands on another function each time
        self.endless |= {p for i, p in enumerate(called) if p in called[:i]}
        return METHOD

    def depth(self, path, number):
        """How often functions from this path lie in each other among the names with this number."""
        if (path, number) not in self.depths:
            self.depths[path, number] = max([(p == path) + self.depth(path, n) for s in self.around[number].values()
                                             for p, n in s.functions if p is not None], default=0)
        return self.depths[path, number]

    def name(self, node, names):
        """What a name is, or a field path that begins with it: what stands in a field or a payload is stored there."""
        b = self.meant[node.path]
        if node.path in self.loose:                      # which definition it means shows only the repair (TYPE-33)
            return UNHEARD
        if not is_name(node):
            return PLAIN
        if b.index is None and b.place in self.defops:
            return self.fn(b.place, {})
        binder = node_at(self.facts, b.place)
        if is_call(binder) and binder.items[0].text == 'definterface':
            return METHOD
        return names.get((b.place, b.index), Shape(frozenset([b.place])) if is_call(binder) else PLAIN)    # a parameter, where no call is followed

    def elements(self, node, names, way):
        """A for-each: each name is an element of its collection, and the kind is that of the first (COLL-09)."""
        pairs, options, body = each_parts(node)
        over = self.each([c for name, c in pairs], names, way)
        names = {**names, **{(node.path, i): element_shape(s) for i, s in enumerate(over)}}
        self.each(options.values(), names, way)
        inside = self.each(body, names, way)[-1]
        return Shape(over[0].kinds, inside, passed=over[0].passed) if gives_collection(node, self.facts) else PLAIN

    def operation(self, name, given, node, way):
        """What an operation of the language gives, and what its delegates get from it."""
        first = given[0] if given else PLAIN
        if name in ('range', 'bounded'):
            return Shape(frozenset([True]), first.inside if name == 'range' else element_shape(first), passed=frozenset([None]))
        if name == 'prev':
            return PLAIN
        if name == 'list':
            return Shape(inside=one_of(given))           # [a b] is (list a b) (COLL-05)
        delegates = OPERATIONS[name][2] if name in OPERATIONS else ()
        if delegates and len(given) > max(delegates):
            state, before = first, None
            while before != state:                       # the state of a fold or an iterate, until it no longer changes
                before = state
                steps = [self.call(given[d], {0: state, 1: element_shape(given[1])}, node, way) for d in delegates]
                state = one_of([state, steps[0]])
            return Shape(inside=state) if name == 'iterate-all' else state
        inside = one_of([element_shape(s) for s in given])
        for s in given:                                  # another delegate gets elements of the collections beside it
            self.call(s, {i: inside for i in range(len(given))}, node, way)
        return first if name == 'filter' else Shape(inside=inside)

    def call(self, called, given, node, way, written=False):
        """What a call of these functions gives, for the arguments by position and by word. Where the program writes the
        call and they do not fit the parameters, nothing arrives there (FIND-16)."""
        results, here = [Shape(of_parameters(called.kinds))], way + (node.path,)    # what a parameter gives
        for path, around in called.functions:
            self.calls += 1
            if path is None or self.calls > self.most:
                self.gone = self.gone or any(may_carry(s) for s in given.values())
                self.hand_away(given.values())
                results.append(LOST)
                continue
            f, inner = node_at(self.facts, path), way if lies_in(path, node.path) else here
            places, defaults = parameter_places(f)
            taken = {places[k]: s for k, s in given.items() if k in places}
            if written and (len({*taken, *defaults}) < len(places) or any(k not in places for k in given)):
                self.unfit.add(path)
                continue
            if not lies_in(node.path, path):             # else it calls itself
                self.called.add(path)
            names = {**self.around[around], **{(path, i): handed(s, None, here) for i, s in taken.items()}}
            key, again = (path, frozenset(names.items())), [call for call in self.open if call[0][0] == path]
            same = [call for call in again if call[0] == key]
            if same:
                results.append(self.gives.get(same[0], UNSEEN))
            elif again and path in self.endless or len(self.open) >= 40:
                self.endless.add(path)                   # each call of itself hands on another function
                self.hand_away(given.values())
                results.append(LOST)
            else:
                self.open.append((key, here))
                names.update({(path, i): handed(self.follow(e, {}, way), None, here) for i, e in defaults.items() if i not in taken})     # DEFOP-33
                body = fn_parts(f)[1] if f.items[0].text == 'fn' else split_options(defop_parts(f)[3])[1]
                self.gives[key, here] = one_of([self.gives.get((key, here), UNSEEN), self.each(body, names, inner)[-1]])
                self.open.pop()
                results.append(handed(self.gives[key, here], here, None))
        return one_of(results)


def following(facts):
    if 'following' not in facts.notes:
        facts.notes['following'] = Following(facts)
    return facts.notes['following']


def seq_ways(node, facts):
    """The ways on which a Seq arrives at this expression, in one branch at least. The model stops where none does and it
    can depend on what a method gets or gives, or on a function that a call of itself makes anew each time."""
    if (not any(n.items[0].text in ('range', 'bounded') for n in facts.notes.get('operations', []))
            or collection_kind(node, facts) not in ('seq', None)):
        return []
    found = following(facts)
    ways = found.at.get(node.path, {})
    if any(found.lost(node, s) for s in ways.values()) and not any(True in s.kinds for s in ways.values()):
        not_modelled('fn-flow', f'ob in Zeile {node.line} eine Seq ankommt')
    return [way for way, s in ways.items() if True in s.kinds]


def seq_lines(collection, line, facts):
    """Where the checker reports what is an error over a Seq (COLL-69): in the line of the call that passes the Seq on, and
    in this line where no call does."""
    return sorted({line if call is None else node_at(facts, call[-1]).line for way in seq_ways(collection, facts)
                   for call in following(facts).at[collection.path][way].passed})
```

Der Prüfer folgt einer `Seq` auch durch eine Kette aus `|>`, durch die Formen, die ihren letzten Ausdruck geben, und durch `or-else`:

```fuga finding=E-SAMMLUNG-06@1
(|> (range 2) (for-each [x :key x] (prev x 0)))
```

```fuga finding=E-SAMMLUNG-08@1
(append (do (every-when true (range 2))) [1])
```

```fuga finding=E-SAMMLUNG-08@1
(append (or-else (first [[1]]) (range 2)) [3])
```

Ebenso durch einen Namen, der als ganzes Muster den Wert selbst bekommt ([[MATCH-02]]), und durch das, was `fold` und `iterate` geben. Ein Delegate bekommt auch die Elemente einer Liste, wie sie sind, und das Ergebnis von `iterate-all` ist eine Liste, auch wenn darin Folgen liegen:

```fuga finding=E-SAMMLUNG-08@1
(let [s (range 2)] (match s (xs (append xs [1]))))
```

```fuga finding=E-SAMMLUNG-08@1
(append (fold (range 3) [1 2] (fn [a x] a)) [1])
```

```fuga finding=E-SAMMLUNG-08@1
(fold [1] [(range 2)] (fn [a x] (append x a)))
```

```fuga finding=E-SAMMLUNG-08@1
(filter [(range 2)] (fn [x] (= (count (append x [1])) 3)))
```

```fuga clean value=[[0|1]|[0|1]|[0|1]|[1]]
(let [f (fn [xs] (append xs [[1]]))]
  (f (iterate-all (range 2) 2 (fn [s i] s))))
```

Er liest dazu jeden Ausdruck, auch hinter `:key` und in einem Operator, den niemand aufruft, und jedes Argument eines Aufrufs:

```fuga finding=E-SAMMLUNG-08@1
(for-each [x [1 2] :key (count (append (range x) [1]))] (prev x 0))
```

```fuga finding=E-SAMMLUNG-08@1
(defop f [(n Int)] -> (List Int) (append (range n) [1]))
1
```

```fuga finding=E-SAMMLUNG-08@3
(defop f [(a (List Int)) (xs (List Int))] -> (List Int) (append xs a))
(let [x 3 s (range 2)]
  (f [x 4] s))
```

Ein Operator, der sich mit einer neuen `Seq` wieder aufruft, übergibt bei jedem Aufruf dasselbe, nämlich eine `Seq`; der Prüfer kommt damit zu Ende und sieht, dass `f` hier eine Liste gibt:

```fuga clean value=[1|3]
(defop f [(xs (List Int)) (n Int)] -> (List Int) (if (= n 0) [1] (f (range n) (- n 1))))
(append (f [5] 2) [3])
```

Was ein Operator gibt, hängt auch davon ab, was er sich selbst gibt. Hier gibt `f` eine Liste, deren Elemente beim ersten Aufruf Folgen werden; erst beim zweiten läuft der `for-each` über so ein Element und ist selbst eine `Seq`:

```fuga finding=E-SAMMLUNG-08@4
(defop f [(n Int)] -> (List (List Int))
  (if (= n 0) [[1]]
              (for-each [i (fold [1] (f 0) (fn [a x] x))] (range i))))
(append (f 1) [[2]])
```

Die Vorgabe eines Parameters rechnet nur ein Aufruf, der ihn nicht nennt ([[DEFOP-33]]), und nur dort folgt er ihr. Hier ruft die Vorgabe von `k` denselben Operator auf und nennt `k`; der Weg endet dort, und der Fehler dahinter steht für sich:

```fuga finding=E-SAMMLUNG-08@2
(defop g [(x Float) :k (k Float :default (g 0.0 :k 1.0))] -> Float x)
(+ (g 1.0) (sum (append (bounded [1.0] 3) [2.0])))
```

Ruft sie ihn ohne `k` auf, liefe sie ohne Ende. Auch damit kommt der Prüfer zu Ende:

```fuga finding=E-SAMMLUNG-08@2
(defop g [(x Float) :k (k Float :default (g 0.0))] -> Float x)
(+ (g 1.0 :k 1.0) (sum (append (bounded [1.0] 3) [2.0])))
```

Was die Vorgabe gibt, kommt im Körper nur an, wo sie gilt. In Zeile 2 gilt sie für den ersten Aufruf, und die Folge aus `bounded` steht vorn in einem `append` ([[COLL-69]]); ein Aufruf mit `:k` allein ist richtig:

```fuga finding=E-SAMMLUNG-08@2
(defop g [(x Float) :k (k (List Float) :default (bounded [1.0] 2))] -> Float (sum (append k [x])))
(+ (g 1.0) (g 1.0 :k [2.0]))
```

```fuga clean value=3.0
(defop g [(x Float) :k (k (List Float) :default (bounded [1.0] 2))] -> Float (sum (append k [x])))
(g 1.0 :k [2.0])
```

Passen die Argumente eines Aufrufs nicht zu den Parametern, folgt er ihm nicht: Es bleibt bei dem einen Fehler ([[FIND-16]]), und was an den Parametern ankäme, meldet er nicht:

```fuga finding=E-AUFRUF-01@2
(let [g (fn [q r] (append q r))]
  (g (range 2)))
```

```fuga finding=E-AUFRUF-01@2
(let [g (fn [q] (append q [1]))]
  (g (range 2) 3))
```

```fuga finding=E-AUFRUF-01@2
(defop g [(q (List Int))] -> (List Int) (append q [1]))
(g (range 2) :q)
```

Ein falsch geschriebener Zweig eines `match` hält ihn nicht auf:

```fuga finding=E-FORM-03@2,E-SAMMLUNG-08@1
(let [a (append (range 2) [1])]
  (match a 5))
```

Baut ein Operator bei jedem Aufruf seiner selbst eine neue Funktion um die alte, nimmt der Weg kein Ende, und der Prüfer geht ihn nicht weiter. Kommt schon auf dem Stück davor eine `Seq` an, meldet er den Fehler:

```fuga finding=E-SAMMLUNG-08@3
(defop f [(g (Fn [(List Int)] (List Int))) (n Int)] -> (List Int)
  (if (= n 0) (g (range 2)) (f (fn [xs] (g xs)) (- n 1))))
(append (f (fn [xs] xs) 1) [1])
```

Kommt dort keine an, und es kommt darauf an, hält das Modell an (Kasten `fn-flow` in [[63-transitions]]), am Ergebnis des Operators und an seinen Parametern:

```fuga clean open=fn-flow
(defop f [(g (Fn [(List Int)] (List Int))) (n Int)] -> (List Int)
  (if (= n 0) (g [1 2]) (f (fn [xs] (g xs)) (- n 1))))
(append (f (fn [xs] xs) 1) [(count (range 2))])
```

```fuga clean open=fn-flow
(defop f [(g (Fn [Int] Int)) (ys (List Int)) (n Int)] -> Int
  (if (= n 0) (count (append ys [(g 1)])) (f (fn [x] (g x)) ys (- n 1))))
(f (fn [x] x) [(sum (range 2))] 1)
```

Sonst stört so ein Operator nicht: Das Ziel des `append` steht hier im Text, und beide Zweige von `f` rechnen ohne `Seq`.

```fuga clean value=9
(defop f [(g (Fn [Int] Int)) (n Int)] -> Int
  (if (= n 0) (g 1) (+ (f (fn [x] (+ 1 (g x))) (- n 1)) (f g 0))))
(+ (f (fn [x] x) 2) (count (append (do [1]) (range 2))))
```

Welche Instanz ein Interface an einem Aufruf nimmt, sieht der Prüfer hier nicht. Bekommt eine Methode eine `Seq`, und kommt es in einem Körper mit unbekanntem Parameter darauf an, hält das Modell an, ebenso wo es auf das Ergebnis einer Methode ankommt (Kasten `fn-flow` in [[63-transitions]]):

```fuga clean open=fn-flow
(definterface Wachsen [t] (wachsen [(x t)] -> t))
(instance Wachsen (List Int) (wachsen [x] (append x [1])))
(wachsen (range 2))
```

```fuga clean open=fn-flow
(definterface Wachsen [t] (wachsen [(x t)] -> t))
(instance Wachsen (List Int) (wachsen [x] x))
(append (wachsen (range 2)) [1])
```

Das gilt auch, wenn sie keine bekommt und selbst eine bildet:

```fuga clean open=fn-flow
(definterface Folge [t] (folge [(n t)] -> (List Int)))
(instance Folge Int (folge [n] (range n)))
(append (folge 3) [1])
```

Ebenso, wenn eine Methode bekommt, was eine andere gibt:

```fuga clean open=fn-flow
(definterface Folge [t] (folge [(n t)] -> (List Int)))
(instance Folge Int (folge [n] (range n)))
(definterface Wachsen [t] (wachsen [(x t)] -> t))
(instance Wachsen (List Int) (wachsen [x] (append x [1])))
(wachsen (folge 3))
```

Gibt es im Programm keine `Seq`, kommt es nicht darauf an:

```fuga clean value=[1|1|2]
(definterface Wachsen [t] (wachsen [(x t)] -> t))
(instance Wachsen (List Int) (wachsen [x] (append x [1])))
(append (wachsen [1]) [2])
```

Bekommt eine Methode keine `Seq` und keine Funktion, stört sie nicht, auch neben einem Operator, den niemand aufruft:

```fuga clean value=3
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell Float (hell [x] x))
(defop f [(xs (List Int))] -> (List Int) (append xs [1]))
(let [a (hell 1.0)] (sum (range 3)))
```

Ineinander folgt der Prüfer höchstens vierzig Aufrufen. Der Operator hier schiebt bei jedem Aufruf eine `Seq` weiter. Mit 38 Parametern ändert sich nach dem vierzigsten Aufruf nichts mehr; mit einem mehr geht der Prüfer den Weg nicht zu Ende:

```pycon
>>> def schieben(n):
...     namen = [f'p{i}' for i in range(n)]
...     return (f"(defop f [{' '.join(f'({p} (List Int))' for p in namen)} (k Int)] -> (List Int)\n"
...             f"  (if (= k 0) [1] (f {' '.join(namen[1:])} (range k) (- k 1))))\n(append (f {'[1] ' * n}3) [2])")
>>> [len(following(gather(read(schieben(n)))).endless) for n in (38, 39)]
[0, 1]
```

Legt ein Programm Funktionen ineinander, folgt der Prüfer derselben `fn` höchstens fünfmal in sich selbst:

```fuga finding=E-SAMMLUNG-08@3
(let [w (fn [f] (fn [x] (f x)))
      g (w (w (w (w (w (fn [x] x))))))]
  (append (g (range 2)) [1]))
```

```fuga clean open=fn-flow
(let [w (fn [f] (fn [x] (f x)))
      g (w (w (w (w (w (w (fn [x] x)))))))]
  (append (g (range 2)) [1]))
```

So kommt er auch zu Ende, wo ein `iterate` bei jedem Schritt eine Funktion um die vorige legt. Kann ein Wert eine Funktion sein, der er nicht folgt, oder eine von mehr als zwanzig, folgt er keiner davon; kommt es auf sie an, hält das Modell an (Kasten `fn-flow` in [[63-transitions]]):

```pycon
>>> [len(one_of([Shape(functions=frozenset([((i,), 0)])) for i in range(n)]).functions) for n in (20, 21)]
[20, 1]
```

```fuga clean open=fn-flow
(let [g (iterate (fn [x] (append x [1])) 2 (fn [a i] (fn [y] (a y))))] (g (range 2)))
```

```fuga clean open=fn-flow
(let [g (iterate (fn [x] x) 2 (fn [a i] (fn [y] (a y))))] (append (g [1]) (range 2)))
```

Den Rest eines Operators, in dem das steht, stört es nicht:

```fuga clean value=3
(defop f [(xs (List Int)) (n Int)] -> Int
  (let [g (iterate (fn [x] x) n (fn [a i] (fn [y] (a y))))] (g (count (append xs [1])))))
(f [0 0] (count (range 2)))
```

Zwei Aufrufe, die derselben `fn` verschiedene `Seq` mitgeben, hält er auseinander:

```fuga finding=E-SAMMLUNG-08@2,E-SAMMLUNG-08@3
(let [mit (fn [xs] (fn [k] (k xs)))
      a (mit (range 2))
      b (mit (range 3))]
  (+ (count (a (fn [zs] (append zs [1])))) (count (b (fn [zs] (append zs [2]))))))
```

Mit einem Typfehler kann eine Liste bei jedem Schritt in sich selbst liegen. Der Prüfer folgt einem Wert deshalb höchstens zehn Listen tief und kommt auch hier zu Ende:

```fuga finding=E-TYP-09@1
(append (iterate [1] 3 (fn [a i] [a])) (range 3))
```

```fuga finding=E-TYP-09@1
(defop f [(n Int)] -> (List Int) [(f n)])
(append (f 2) (range 3))
```

Was in der zehnten liegt, kennt er nicht mehr:

```pycon
>>> def darin(n):
...     facts = gather(read('[' * n + '(range 2)' + ']' * n))
...     shape = following(facts).at[facts.top[0].path][()]
...     for _ in range(n):
...         shape = shape.inside
...     return shape.kinds
>>> darin(9) == {True}, darin(10) == LOST.kinds
(True, True)
```

Im ganzen Programm folgt er höchstens 20 000 Aufrufen, damit er auch dort zu Ende kommt, wo sich die Wege immer weiter verzweigen. Danach kennt er keinen Wert mehr, den ein Aufruf gibt. Das Programm hier liest er zweimal und folgt dabei jedes Mal einem Aufruf:

```pycon
>>> Following.most
20000
>>> def bei(n):
...     class Kurz(Following):
...         most = n
...     facts = gather(read('(let [f (fn [] (range 2))] (f))'))
...     return Kurz(facts).at[facts.top[0].path][()].kinds
>>> bei(2) == {True}, bei(1) == LOST.kinds
(True, True)
```

## Was der Prüfer an einem `for-each` sieht

![[COLL-54]]

![[COLL-66]]

![[COLL-67]]

![[COLL-68]]

![[NR-54]]

Was im Körper eines `for-each` Zustand hat, sagt [[ADR-0042]] Z1: eine Zelle, also ein `prev` im Körper auf einen Namen, den der `for-each` oder sein Körper bindet, ein `every-when`, `(entered?)` in einem eigenen Zweig und ein Operator mit Zustand. Ein `prev` über einem Ausdruck ohne Namen ist eine Zelle am Ort des `prev` ([[PREV-02]]), also im Körper; ein `prev` auf einen Namen von außerhalb liest dessen Zelle, wie im `fn` ([[FN-02]]). Ob ein Operator Zustand hat und ob er an der Stelle seines Aufrufs liest, leitet der Prüfer ab ([[DEFOP-19]], [[DEFOP-17]]); ein Aufruf eines Operators, der dort liest, zählt wie `(entered?)` an der Stelle des Aufrufs. Liest `(entered?)` das Bit des Elements selbst, direkt oder über einen solchen Aufruf, hat der Körper Zustand ([[EACH-39]]); ein Operator, der so liest, hat Zustand ([[DEFOP-19]]). Die Stellen sammelt [[48-for-each]] (`state_in`).

```python
STANDING = []             # functions(node, facts): does something stand per element in the body of this for-each? (chapter 71)
LIKE_STATE = []           # functions(node, facts): does something in the body go on from tick to tick like state? (chapter 87)


def has_state(node, facts):
    """Does a cell arise in the body of this for-each?"""
    return any(state_in(node, facts))


def lasts_per_element(node, facts):
    """Does each element of this for-each have something of its own that goes on from tick to tick?"""
    return has_state(node, facts) or any(like(node, facts) for like in LIKE_STATE)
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
> Ob ein Pool auf der CPU oder auf der GPU liegt, sagt `:domain` an der Stelle, an der er entsteht (kern 5.1, W7); sein Typ sagt es nicht ([[54-types]]). Wo der Text an einer Stelle keinen Pool zeigt, der Typ aber einen, und das Programm Pools auf beiden Seiten macht oder keinen, hält das Modell an, wo die Regeln es wissen müssen. Die Regeln über einen Pool auf der GPU ([[66-gpu]]) folgen dem Ausdruck vorher noch durch `do`, `match`, `reset-when`, `every-when` und `every`, denn was diese geben, zeigt der Text.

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
