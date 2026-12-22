---
type: rule
id: INCR-28
title: "Hinweis, wenn etwas in jedem Tick läuft"
status: decided
decisions:
  - "[[ADR-0085]]"
diagnostic: W-KOSTEN-02
---
# INCR-28 Hinweis, wenn etwas in jedem Tick läuft

> Hat etwas, das nicht klein ist, nach den Raten die Rate "in jedem Tick", gibt `check` den Hinweis `W-KOSTEN-02`.

Neuer Wortlaut N1 nach `nf-abschluss.md` Abschnitt 5, Punkt 11 ([[ADR-0085]], F3). Die Raten und dass jeder Teilausdruck das Maximum der Raten seiner Eingänge bekommt, sind dort entschieden: `now`, `random`, `new-id` und nativer Code, der außerhalb seiner Argumente liest, haben die Rate „in jedem Tick“ ([[INCR-13]]), und die Rate geht durch jede Rechnung hindurch, auch durch einen Operator. Von Hand: In 01-julia, Zeile 55, und in `projekt/lib/pinsel` läuft etwas, das nicht klein ist, „in jedem Tick, wegen `now`“, und `check` gibt dort `W-KOSTEN-02`; ebenso `(grow tiefe (floor (/ (seconds now) 5.0)))`, obwohl der Baum nur alle fünf Sekunden neu gebaut wird, denn Raten sagen, wie oft sich etwas höchstens ändern kann.

Das Modell leitet die Raten so ab: Die Rate eines Ausdrucks ist das, wovon er sie hat. `now`, `random`, `random2`, `random3` und `new-id` geben die Rate „in jedem Tick“ ([[INCR-13]]). Ein Ausdruck hat, was er selbst liest, und die Raten der Namen, die er liest: ein Name des `let` die seines Ausdrucks, ein Binder die seiner Sammlung, ein Parameter die der Argumente, mit denen seine Funktion aufgerufen wird, ein Operator die seines Körpers. Von den Raten, die diese Gleichungen zulassen, nimmt das Modell die kleinsten; so zählt eine Zelle ihren eigenen vorigen Wert nicht ([[INCR-29]]). Ein Control, ein Gerät, ein Trigger und die Show geben keine eigene Rate: Nach Punkt 11 zeigt `explain` „bei Änderung von `(control tiefe)`“, und 36-bedienung bekommt keinen Hinweis (F3a in [[ADR-0085]]). Nicht klein sind eine Liste, eine Form über eine Sammlung und ein Aufruf eines Operators, der nicht klein ist ([[INCR-17]], [[INCR-18]]); eine Liste, die direkt in einer anderen steht, zählt mit ihr ([[INCR-06]]). Je solchem Ausdruck gibt `check` einen Hinweis:

```fuga finding=W-KOSTEN-02@1
(fold 0.0 [1.0 2.0] (fn [a x] (+ a (* x (seconds now)))))
```

Eine Liste fester Zahlen hat keine Rate, auch wenn das Programm `now` liest:

```fuga clean value=3.0,3.0166666507720947
(+ (seconds now) (fold 0.0 [1.0 2.0] (fn [a x] (+ a x))))
```

Die Rate kommt über einen Namen, hier `t`; die Liste unter `xs` hat keine:

```fuga finding=W-KOSTEN-02@2
(let [t (seconds now) xs [1.0 2.0]]
  (for-each [x xs] (* x t)))
```

Eine Liste, die direkt in einer Liste steht, zählt mit ihr ([[INCR-06]]) und bekommt keinen eigenen Hinweis:

```fuga finding=W-KOSTEN-02@1
[[(seconds now)] [1.0]]
```

Der Text des Hinweises nennt, was die Rate gibt; liest der Ausdruck daneben etwas, dessen Rate offen ist, ändert das nichts:

```pycon
>>> [f.text for f in every_tick(gather(read('[(+ (seconds now) (seconds tick-dt))]')))]
['[(+ (seconds now) (seconds tick-dt))] läuft nach den Raten in jedem Tick, wegen now']
```

Über ein Control kommt keine:

```fuga clean
(Control tiefe :default 3 :range [1 8])
(+ (seconds now) (fold 0.0 (range (control tiefe)) (fn [a i] (+ a 1.0))))
```

Die Rate geht durch einen Operator hindurch. Der Aufruf mit `now` ist nicht klein und hat sie; im Körper haben sie `(fold …)` und `(range n)`, denn eine Funktion wird dort gerechnet, wo sie aufgerufen wird ([[INCR-20]]), und in diesem Aufruf hat `n` sie. Der Aufruf mit `3` hat sie nicht:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1,W-KOSTEN-02@3
(defop summe [(n Int)] -> Int (fold 0 (range n) (fn [a i] (+ a i))))
(+ (summe 3)
   (summe (round-int (seconds now))))
```

Wie jeden Befund gibt `check` den Hinweis auch dort, wo nichts den Operator aufruft ([[ADR-0019]]); sein Körper zählt dann, wie er dasteht:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1 value=1
(defop nie [] -> Int (count [(round-int (seconds now))]))
1
```

Ein Binder von `match` und von `xfade` hat die Rate des Werts, den die Form ansieht:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1
(match (seconds now) (x (fold 0.0 [x] (fn [a y] (+ a y)))))
```

```fuga finding=W-KOSTEN-02@2,W-KOSTEN-02@2
(defenum Licht (An (s Float)) (Aus))
(xfade (An (seconds now)) ((An s) (fold 0.0 [s] (fn [a x] (+ a x)))) ((Aus) 0.0))
```

Ein Schritt eines `|>` liest den Wert der Schritte vor ihm, denn er bekommt ihn als erstes Argument ([[INCR-09]]); hier läuft der `for-each` über eine Liste, die `now` liest, und sein Binder hat ihre Rate:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1,W-KOSTEN-02@1
(|> [1.0 (seconds now)] (for-each [t] [t]))
```

Ebenso bekommt ein Operator dort den Wert als ersten Parameter, hier `j`; der zweite, `k`, hat keine Rate:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1,W-KOSTEN-02@3 value=2
(defop g [(j Int) (k Int)] -> Int (+ (count [j])
  (count [k])))
(|> (round-int (seconds now)) (g 2))
```

Steht `now` im anderen Argument, ist es umgekehrt:

```fuga finding=W-KOSTEN-02@2,W-KOSTEN-02@2,W-KOSTEN-02@3 value=2
(defop g [(j Int) (k Int)] -> Int (+ (count [j])
  (count [k])))
(|> 2 (g (round-int (seconds now))))
```

Läuft ein `for-each` über mehrere Sammlungen, hat jeder Binder die Rate der seinen; hier hat `t` sie, `x` nicht:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@2,W-KOSTEN-02@4,W-KOSTEN-02@4 value=[2|2]
(for-each [x [1.0 2.0]
           t [(seconds now) 1.0]]
  (+ (count [x])
     (count [t])))
```

Bekommt ein `fold` nichts, was eine Rate hat, haben auch die Parameter seiner Funktion keine:

```fuga clean
(+ (seconds now) (fold 0.0 [1.0] (fn [a x] (+ a (fold 0.0 [x] (fn [b y] (+ b y)))))))
```

Ob ein Aufruf eines Operators klein ist, kann an einem Operator der Bibliothek hängen, den das Modell nicht kennt; hat der Aufruf eine Rate, hält es dort an (Kasten `library` in [[20-expressions]]):

```pycon
>>> facts = gather(read('(defop f [(x Float)] -> Float (wackeln x))\n(f (seconds now))'))
>>> list(every_tick(facts)), facts.undetermined
([], ['library: Operator wackeln in Zeile 1', 'library: ob wackeln in Zeile 1 klein ist'])
```

Wo nur der Körper eines `every-when` etwas rechnet, gibt es keinen Hinweis ([[INCR-30]]). Wo eine Rate an `tick-dt` oder `tick-rate` hängt, hält das Modell an [[NR-130]], wo sie über einen Port, ein `Stored`, `(entered?)` oder die Bedingung eines `reset-when` kommt, an [[NR-131]], und wo es die Rate je Ausprägung bräuchte, am Kasten `rates` in [[71-incremental]].


## Modell

```python
RATED = ('random', 'random2', 'random3', 'new-id')      # forms whose value changes in every tick (INCR-13, RAND-07)
TICKING = ('now',) + RATED                               # the rate "in jedem Tick" (INCR-13)
OPEN_RATES = {'tick-dt': 'NR-130', 'tick-rate': 'NR-130', 'port': 'NR-131', 'stored': 'NR-131', 'entered?': 'NR-131',
              'reset': 'NR-131'}
GIVEN = {'fold': ((0, 1, 2), (1,)), 'filter': ((0,),), 'find': ((0,),), 'find-last': ((0,),), 'remove-where': ((0,),),
         'update-where': ((0,),)}      # for each parameter of the delegate, the arguments of the call it gets its value from


@rule('INCR-28')
def every_tick(facts):
    """W-KOSTEN-02 where something that is not small has the rate "in jedem Tick" and computes outside the body of an
    every-when (INCR-30) and the start value of a prev: in each instance, by what it reads itself, or in some
    instance, where all run outside. A program that reads nothing with a rate of its own has no rate."""
    if not parts_of(facts.top, facts)[0]:
        return
    joined, alone = rates_of(facts, True), rates_of(facts, False)
    for node in costly(facts):
        rate = rate_now(rate_parts(node, facts), joined)
        runs = runs_where(node.path, facts)
        if not rate or runs == {'in'}:
            continue
        what = f'{text_of(node)} in Zeile {node.line}'
        try:
            on_gpu = on_the_gpu_side(node, facts)
            if not not_small(node, facts) or on_gpu and fixed_work(node, facts):
                continue
            if on_gpu:
                not_modelled('rates', f'ob {what} auf der GPU feste Arbeit und damit klein ist')
        except Unspecified as stop:
            facts.undetermined.append(str(stop))
            continue
        exact = runs == {'out'} and not {'instance', 'over'} & rate
        alone_rate = rate_now(rate_parts(node, facts), alone)
        sure = [r for r in TICKING + tuple(OPEN_RATES) if r in alone_rate and 'out' in runs or r in rate and exact]
        if any(r in TICKING for r in sure):
            yield Finding('W-KOSTEN-02', node.line, f'{text_of(node)} läuft nach den Raten in jedem Tick, wegen '
                          + ', '.join(r for r in sure if r in TICKING))
        elif sure:
            leave_open(facts, min(OPEN_RATES[r] for r in sure), f'ob {what} in jedem Tick läuft, wegen {", ".join(sure)}')
        else:
            leave_open(facts, 'rates', f'ob {what} in jedem Tick läuft')


def costly(facts):
    """What may not be small: a list literal, but not one written directly in another (INCR-06), a form that runs over
    a collection (INCR-17), a call of a defop (INCR-18)."""
    vectors, defops = facts.notes.get('vectors', []), {u.path for u, d in operator_names(facts)}
    for tree in facts.top:
        for n in nodes_in(tree):
            if any(v is n for v in vectors):
                outer = node_at(facts.top, n.path[:-1]) if len(n.path) > 1 else None
                if not any(v is outer for v in vectors):
                    yield n
            elif is_call(n) and (built_in(n, facts) in LOOPS or n.items[0].path in defops):
                yield n


def on_the_gpu_side(node, facts):
    """Does this part compute on the GPU: in a GPU body or in what one calls (GPU-05), or as a form that gives a pool
    there from a pool there (GPU-15)?"""
    if any(lies_in(node.path, place) for place, line in gpu_bodies(facts)):
        return True
    call, head = filled(node, facts), built_in(node, facts)
    if head not in ('for-each', 'filter', 'append'):
        return False
    collection = each_parts(call)[0][0][1] if head == 'for-each' else call.items[1]
    kind, typ = collection_kind(collection, facts), resolved(typing(facts).types.get(collection.path, ANY))
    if kind is None and isinstance(typ, Con) and typ.name == 'Pool':
        kind = kind_by_type(collection, node, facts)
    return kind == 'gpu-pool'


def fixed_work(node, facts):
    """Is the work of this part on the GPU fixed per texel or per element, and so small (INCR-15)? An iterate with its
    number of steps written down, and a for-each over a pool without state in its body, where nothing in them is
    without a fixed number of steps (nf-abschluss.md Abschnitt 5, Punkt 4). Of the rest the model does not know it."""
    call, head = filled(node, facts), built_in(node, facts)
    if not (head == 'iterate' and is_number(call.items[2]) or head == 'for-each' and not has_state(call, facts)):
        return False
    within = each_parts(call)[2] if head == 'for-each' else call.items[3:]
    return all(fixed_work(n, facts) for n in costly(facts) if any(lies_in(n.path, b.path) for b in within) and not_small(n, facts))


def rate_parts(node, facts):
    """What the rate of an expression comes from: what it reads that has a rate of its own, and the names, ports,
    Stored, bits of contexts and resets whose rate it gets; a step of a |> reads the step before it. The start value
    of a prev gives none, since it runs in one tick only (PREV-06); neither does a control, a device, a trigger or
    the show (nf-abschluss.md Abschnitt 5, Punkt 11; F3a in ADR-0085)."""
    starts, islands = start_values(facts), written_islands(facts.top) + ['main']
    own, names = set(), set()
    for u in facts.uses:
        if lies_in(u.path, node.path) and not any(lies_in(u.path, s) for s in starts):
            if u.binding is None and u.name in READ_NAMES:
                own.add(u.name)
            elif u.binding is not None and not lies_in(u.binding.place, node.path):
                names.add((name_key(u.binding), None))
    for n in nodes_in(node):
        head = None if any(lies_in(n.path, s) for s in starts) else built_in(n, facts)
        if head in RATED:
            own.add(head)
        elif head == 'retain' or head == 'xfade' and timed_by(n):
            own.add('tick-dt')                           # FADE-43, FADE-32
        elif head == 'port' and len(n.items) > 2 and text_of(n.items[1]) in islands:
            names.add((('port', text_of(n.items[1]), text_of(n.items[2])), 'port'))
        elif head == 'stored' and len(n.items) > 1:
            names.add((('stored', text_of(n.items[1])), 'stored'))
        elif head == 'entered?':
            names.add((('entered?', n.path), 'entered?'))
    if holds_state(node, facts):
        names |= {(('reset', p), 'reset') for form, k in forms_around(node.path, facts) for p in reset_places(form)
                  if p == form.path and k >= 2 or p == form.items[k].path}
    before, given = parts_of(step_before(node, facts), facts)
    return own | before, names | given


def start_values(facts):
    """The places of the start values: what computes only where a reader finds no previous value (PREV-06)."""
    return [p.start.path for p in facts.notes.get('prevs', []) if p.start is not None]


def timed_by(node):
    """Does time move the weights of this xfade (FADE-32)?"""
    return xfade_parts(node) is not None and ':time' in xfade_parts(node)[1]


def forms_around(path, facts):
    """The calls around the part at this place, from the inside out, each with the number of its part that holds it."""
    for i in reversed(range(1, len(path))):
        form = node_at(facts.top, path[:i])
        if is_call(form):
            yield form, path[i]


def reset_places(form):
    """Where state begins anew by this form: in its body for a reset-when, in each branch for an xfade with
    :inactive :reset, whose branch k stands for (reset-when (entered?) k) (FADE-25)."""
    if form.items[0].text == 'reset-when':
        return [form.path]
    if form.items[0].text == 'xfade' and xfade_parts(form) is not None and resets(form):
        return [b.path for b in xfade_parts(form)[2]]
    return []


def step_before(node, facts):
    """The step of a |> before this one, whose value it gets as its first argument; none anywhere else."""
    holder, k = node_at(facts.top, node.path[:-1]) if len(node.path) > 1 else None, node.path[-1]
    return [holder.items[k - 1]] if is_call(holder) and holder.items[0].text == '|>' and k > 1 else []


def filled(node, facts):
    """A step of a |> as the call it stands for, with the value of the step before it in its place (DEFOP-31); any
    other part as it is written."""
    return next((n for pipe, whole in facts.notes.get('pipes', []) for n in nodes_in(whole) if n.path == node.path), node)


def holds_state(node, facts):
    """Does state arise in this part: a cell, an every-when, a form with state, or a call of a defop that has state
    (ADR-0042 Z1)? The bit of a context has a word of its own among the rates."""
    places = [p.place for p in facts.notes.get('prevs', [])] + [n.path for n in facts.notes.get('every-whens', [])] + [
        n.path for n, what in library_cells(facts)] + [c.path for c, cell, read in derived(facts) if cell is not None]
    return any(lies_in(p, node.path) for p in places)


def name_key(b):
    return b.place, b.index, b.name


def rate_now(parts, rates):
    """The rate of an expression, with the rates of names, ports and Stored as far as they are known."""
    own, names = parts
    return frozenset(own).union(*(rate_through(rates.get(k, frozenset()), word) for k, word in names))


def rate_through(rate, word):
    """A rate as it is; where it comes through a port, a Stored, the bit of a context or a reset, as the word for that;
    where the model joins more than it must, with the word 'over' beside it."""
    return rate if word is None or not rate else rate | {word} if word == 'over' else frozenset([word])


def rates_of(facts, joined):
    """The rate of each name, each port, each Stored, the bit of each context and each reset: the least rates the
    equations allow, so that the rate of a cell does not count its own previous value (INCR-29). Joined, a parameter
    has the rates its arguments have in any instance; alone, none."""
    equations = {name_key(u.binding): name_parts(u.binding, facts, joined) for u in facts.uses if u.binding is not None}
    for n in (n for tree in facts.top for n in nodes_in(tree) if is_call(n)):
        head = built_in(n, facts)
        if head == 'port' and len(n.items) > 2:
            island, port = text_of(n.items[1]), text_of(n.items[2])
            equations[('port', island, port)] = [(sent(island, port, facts), None)]
        elif head == 'Save' and len(n.items) > 2:
            equations.setdefault(('stored', text_of(n.items[1])), []).append(([n.items[2]] + deciding(n.path, facts), None))
        elif head == 'entered?':
            equations[('entered?', n.path)] = [(deciding(n.path, facts), None)]
        for place in reset_places(n):
            equations[('reset', place)] = [([n.items[1]] if place == n.path else deciding(place + (1,), facts), None)]
    equations = {k: [(parts_of(nodes, facts), word) for nodes, word in groups] for k, groups in equations.items()}
    rates, changed = {}, True
    while changed:
        changed = False
        for k, groups in equations.items():
            rate = frozenset().union(*(rate_through(rate_now(parts, rates), word) for parts, word in groups))
            if rate != rates.get(k, frozenset()):
                rates[k], changed = rate, True
    return rates


def parts_of(nodes, facts):
    """What the rate of these expressions together comes from; a word stands for itself: 'instance' for a value only
    an instance knows, 'tick-dt' for the time that moves an xfade."""
    parts = [({n}, set()) if isinstance(n, str) else rate_parts(n, facts) for n in nodes]
    return set().union(*(p[0] for p in parts)), set().union(*(p[1] for p in parts))


def sent(island, port, facts):
    """What gives a port of an island of the program its value: what each send to it in the island sends, and what
    decides whether it runs. A defop sends to no port of an island (EFFECT-20)."""
    trees = expressions(facts.top) if island == 'main' else [
        t for t in facts.notes.get('islands', []) if island_head(t).name.text == island]
    return [part for n, target in facts.notes.get('sends', []) if target == port and any(lies_in(n.path, t.path) for t in trees)
            for part in [n.items[1]] + deciding(n.path, facts)]


def deciding(path, facts, seen=()):
    """What decides whether the contexts around this place run or begin anew (ENTER-01): the condition, the value, the
    weights or the collection of each form that makes one, in a function also of those around its calls."""
    out = []
    for form, k in forms_around(path, facts):
        head = form.items[0].text
        if head in CONTEXTS + ('match',) and k >= 2:
            out += [form.items[1]] + step_before(form, facts) + (['tick-dt'] if head == 'xfade' and timed_by(form) else [])
        if head in ('fn', 'defop'):
            for call in [] if form.path in seen else [calling(p, facts) for p in named_at(form, facts)]:
                out += ['instance'] if call is None else deciding(call.path, facts, seen + (form.path,))
            break
    return out


def name_parts(b, facts, joined):
    """What gives a name its value, as groups of expressions, each with the word for how its rate comes: the value of a
    let, a collection of a for-each, what a match or an xfade looks at, the start value and the source of an input of
    an island, a defop by its text, a record or an enum by nothing, a parameter by its arguments. Any other name has
    a rate only an instance knows (kern 9.4)."""
    form = node_at(facts.top, b.place)
    around = node_at(facts.top, b.place[:-1]) if len(b.place) > 1 else None
    head = form.items[0].text if is_call(form) else None
    if head == 'let':
        return [([let_parts(form)[1][b.index]], None)]
    if head == 'for-each':
        pairs = each_parts(filled(form, facts))[0]
        return [([c for i, (n, c) in enumerate(pairs) if b.index in (i, len(pairs))], None)]
    if is_call(around) and around.items[0].text in ('match', 'xfade'):
        return [([around.items[1]], None)]
    if head == 'defop' and b.index is None:
        return [([form], None)]
    if head in ('defrecord', 'defenum'):
        return []
    if head == 'defisland':
        entry = next(e for i, e in facts.notes.get('inputs', []) if i is b)
        source = text_of(entry.get(':from')) if entry.get(':from') is not None else None
        return [([entry.get(':init')] if entry.get(':init') is not None else [], None),
                (sent(source, entry.name.text, facts), 'port')]
    if head in ('fn', 'defop') and not joined:
        return []
    if head in ('fn', 'defop'):
        return [arguments_at(p, form, b.index, facts) for p in named_at(form, facts)]
    return [(['instance'], None)] if joined else []


def calling(place, facts):
    """The call that runs the function named at this place: a call with it at its head, or a form over a collection
    that gets it; None where it goes on as a value."""
    holder = node_at(facts.top, place[:-1]) if len(place) > 1 else None
    return holder if is_call(holder) and (place[-1] == 0 or built_in(holder, facts) in OVER_COLLECTION) else None


def arguments_at(place, function, index, facts):
    """What the call that runs the function named at this place gives its parameter with this number: the argument
    at its place; where a form over a collection calls it, what GIVEN names; where neither says it, or the call or the
    parameters have a keyword, all arguments and defaults, more than it must."""
    holder = calling(place, facts)
    if holder is None:
        return ['instance'], None
    arguments = list(filled(holder, facts).items[1:])
    given = GIVEN.get(holder.items[0].text, ()) if place[-1] != 0 else ()
    if index < len(given):
        return [arguments[i] for i in given[index] if i < len(arguments)], None
    params = defop_parts(function)[1] if function.items[0].text == 'defop' else ()     # a fn has no keywords
    if place[-1] != 0 or any(is_keyword(a) for a in (*arguments, *params)):
        return arguments + list(params), 'over'
    return arguments[index:index + 1], None


def runs_where(path, facts):
    """Where the part at this path computes: in the body of an every-when or a start value ('in'), outside ('out'), or
    in a function that goes on as a value ('value'), as a method of an interface does. A function computes where it is
    called (INCR-20), also by a form over a collection; one that nothing calls, as it is written."""
    return called_where(path, facts, ()) or {'out'}


def called_where(path, facts, seen):
    for form, k in forms_around(path, facts):
        head = form.items[0].text
        if head in ('every-when', 'every') and k >= 2 or form.items[k].path in start_values(facts):
            return {'in'}
        if head == 'instance':
            return {'value'}
        if head in ('fn', 'defop'):
            if form.path in seen:
                return set()
            places = named_at(form, facts)
            return set().union(*(called_where(calling(p, facts).path, facts, seen + (form.path,))
                                 if calling(p, facts) is not None else {'value'} for p in places)) if places else {'out'}
    return {'out'}
```
