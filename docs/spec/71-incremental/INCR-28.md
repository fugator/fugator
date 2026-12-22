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


@rule('INCR-28')
def every_tick(facts):
    """W-KOSTEN-02 where something that is not small has the rate "in jedem Tick" and computes outside the body of an
    every-when (INCR-30): in each instance, by what it reads itself, or in some instance, where all run outside. A
    program that reads none of the names and forms with a rate of their own has no rate."""
    if not any(u.name in READ_NAMES and u.binding is None for u in facts.uses) and not any(
            is_call(n) and n.items[0].text in RATED for tree in facts.top for n in nodes_in(tree)):
        return
    joined, alone = rates_of(facts, True), rates_of(facts, False)
    for node in costly(facts):
        rate = rate_now(rate_parts(node, facts), joined)
        runs = runs_where(node.path, facts)
        if not rate or runs == {'in'}:
            continue
        try:
            if not not_small(node, facts):
                continue
        except Unspecified as stop:
            facts.undetermined.append(str(stop))
            continue
        exact = runs == {'out'} and not {'instance', 'over'} & rate
        alone_rate = rate_now(rate_parts(node, facts), alone)
        sure = [r for r in TICKING + tuple(OPEN_RATES) if r in alone_rate and 'out' in runs or r in rate and exact]
        what = f'ob {text_of(node)} in Zeile {node.line} in jedem Tick läuft'
        if any(r in TICKING for r in sure):
            yield Finding('W-KOSTEN-02', node.line, f'{text_of(node)} läuft nach den Raten in jedem Tick, wegen '
                          + ', '.join(r for r in sure if r in TICKING))
        elif sure:
            leave_open(facts, min(OPEN_RATES[r] for r in sure), f'{what}, wegen {", ".join(sure)}')
        else:
            leave_open(facts, 'rates', what)


def costly(facts):
    """What may not be small: a list literal, but not one written directly in another (INCR-06), a form over a
    collection (INCR-17), a call of a defop (INCR-18)."""
    vectors, defops = facts.notes.get('vectors', []), {u.path for u, d in operator_names(facts)}
    for tree in facts.top:
        for n in nodes_in(tree):
            if any(v is n for v in vectors):
                outer = node_at(facts.top, n.path[:-1]) if len(n.path) > 1 else None
                if not any(v is outer for v in vectors):
                    yield n
            elif is_call(n) and (n.items[0].text in LOOPS or n.items[0].path in defops):
                yield n


def rate_parts(node, facts):
    """What the rate of an expression comes from: what it reads that has a rate of its own, and the names, ports,
    Stored and resets whose rate it gets, a port by what its island sends to it, a Stored by what is saved in it, the
    state in the body of a reset-when by its condition; a step of a |> reads the step before it. A control, a device,
    a trigger and the show give none (nf-abschluss.md Abschnitt 5, Punkt 11; F3a in ADR-0085)."""
    own, names, islands = set(), set(), written_islands(facts.top) + ['main']
    for u in facts.uses:
        if lies_in(u.path, node.path) and u.binding is None and u.name in READ_NAMES:
            own.add(u.name)
        elif lies_in(u.path, node.path) and u.binding is not None and not lies_in(u.binding.place, node.path):
            names.add((name_key(u.binding), None))
    for n in nodes_in(node):
        if is_call(n) and not bound_here(n.items[0], facts) and n.items[0].text in RATED + ('entered?',):
            own.add(n.items[0].text)
        elif is_call(n) and n.items[0].text == 'port' and len(n.items) > 2 and text_of(n.items[1]) in islands:
            names.add((('port', text_of(n.items[1]), text_of(n.items[2])), 'port'))
        elif is_call(n) and n.items[0].text == 'stored' and len(n.items) > 1:
            names.add((('stored', text_of(n.items[1])), 'stored'))
    for k in range(1, len(node.path)):
        around = node_at(facts.top, node.path[:k])
        if is_call(around) and around.items[0].text == 'reset-when' and node.path[k] >= 2 and holds_state(node, facts):
            names.add((('reset', around.path), 'reset'))
    before, given = parts_of(step_before(node, facts), facts)
    return own | before, names | given


def step_before(node, facts):
    """The step of a |> before this one, whose value it gets as its first argument; none anywhere else."""
    holder, k = node_at(facts.top, node.path[:-1]) if len(node.path) > 1 else None, node.path[-1]
    return [holder.items[k - 1]] if is_call(holder) and holder.items[0].text == '|>' and k > 1 else []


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
    """A rate as it is; where it comes through a port or a function that goes on as a value, as the word for that;
    where the model joins more than it must, with the word 'over' beside it."""
    return rate if word is None or not rate else rate | {word} if word == 'over' else frozenset([word])


def rates_of(facts, joined):
    """The rate of each name, each port read and each Stored: the least rates the equations allow, so that the rate
    of a cell does not count its own previous value (INCR-29). Joined, a parameter has the rates its arguments have
    in any instance; alone, none."""
    islands = written_islands(facts.top) + ['main']
    names = {name_key(u.binding): u.binding for u in facts.uses if u.binding is not None}
    equations = {k: name_parts(b, facts, islands, joined) for k, b in names.items()}
    for n in (n for tree in facts.top for n in nodes_in(tree)):
        if is_call(n) and n.items[0].text == 'port' and len(n.items) > 2 and text_of(n.items[1]) in islands:
            equations[('port', text_of(n.items[1]), text_of(n.items[2]))] = [(sent(text_of(n.items[1]), text_of(n.items[2]), facts), None)]
        if is_call(n) and n.items[0].text == 'Save' and len(n.items) > 2:
            equations.setdefault(('stored', text_of(n.items[1])), []).append((n.items[2:], None))
        if is_call(n) and n.items[0].text == 'reset-when' and len(n.items) > 2:
            equations[('reset', n.path)] = [([n.items[1]], None)]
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
    """What the rate of these expressions together comes from; 'instance' for a value only an instance knows."""
    if nodes == 'instance':
        return {'instance'}, set()
    parts = [rate_parts(n, facts) for n in nodes]
    return set().union(*(p[0] for p in parts)), set().union(*(p[1] for p in parts))


def island_body(name, facts):
    if name == 'main':
        return expressions(facts.top)
    return [e for t in facts.notes.get('islands', []) if island_head(t).name.text == name for e in island_head(t).body]


def sent(island, port, facts):
    """What gives a port of an island of the program its value: what each send to it in the body of the island
    sends, and what decides whether the contexts around it run; where the body sends nothing to it, all that the
    island computes."""
    out = []
    for e in island_body(island, facts):
        for n in nodes_in(e):
            if is_call(n) and n.items[0].text == 'send' and len(n.items) == 4 and text_of(n.items[3]) == port:
                around = [node_at(facts.top, n.path[:k]) for k in range(len(e.path), len(n.path))]
                out += [n.items[1]] + [a.items[1] for a in around if is_call(a) and a.items[0].text in
                                       ('if', 'when', 'match', 'xfade', 'for-each', 'every-when', 'every', 'reset-when')]
    return out or island_body(island, facts)


def name_parts(b, facts, islands, joined):
    """What gives a name its value, as groups of expressions, each with the word for how its rate comes: the value of a
    let, a collection of a for-each, what a match or an xfade looks at, the start value and the source of an input of
    an island, a defop by its text, a record or an enum by nothing, a parameter by its arguments. Any other name has
    a rate only an instance knows (kern 9.4)."""
    form = node_at(facts.top, b.place)
    around = node_at(facts.top, b.place[:-1]) if len(b.place) > 1 else None
    head = form.items[0].text if is_call(form) else None
    if head == 'let':
        return [([let_parts(form)[1][b.index]], None)]
    if head == 'for-each' and each_parts(form) is not None:
        pairs = each_parts(form)[0]
        return [([c for i, (n, c) in enumerate(pairs) if b.index in (i, len(pairs))], None)]
    if head == 'for-each':
        return [(step_before(form, facts), None)]
    if is_call(around) and around.items[0].text in ('match', 'xfade'):
        return [([around.items[1]], None)]
    if head == 'defop' and b.index is None:
        return [([form], None)]
    if head in ('defrecord', 'defenum'):
        return []
    if head == 'defisland':
        entry = next(e for i, e in facts.notes.get('inputs', []) if i is b)
        source = text_of(entry.get(':from')) if entry.get(':from') is not None else None
        return [([entry.get(':init')] if entry.get(':init') is not None else [], None)] + (
            [(sent(source, entry.name.text, facts), 'port')] if source in islands else [])
    if head in ('fn', 'defop') and not joined:
        return []
    if head in ('fn', 'defop'):
        return [arguments_at(p, form, b.index, facts) for p in named_at(form, facts)]
    return [('instance', None)] if joined else []


def calling(place, facts):
    """The call that runs the function named at this place: a call with it at its head, or a form over a collection
    that gets it; None where it goes on as a value."""
    holder = node_at(facts.top, place[:-1]) if len(place) > 1 else None
    return holder if is_call(holder) and (place[-1] == 0 or holder.items[0].text in OPERATIONS) else None


def arguments_at(place, function, index, facts):
    """What the call that runs the function named at this place gives its parameter with this number: the argument
    at its place, after the value of the step of a |> before the call; where a form over a collection calls it, or
    the call or the parameters have a keyword, all arguments and defaults, more than it must."""
    holder = calling(place, facts)
    if holder is None:
        return 'instance', None
    params = defop_parts(function)[1] if function.items[0].text == 'defop' else ()     # a fn has no keywords
    arguments, before = [[a] for a in holder.items[1:]], step_before(holder, facts)
    if before:
        arguments = [before] + arguments
    if place[-1] != 0 or any(is_keyword(a) for a in (*holder.items, *params)):
        return [a for group in arguments for a in group] + list(params), 'over'
    return [a for group in arguments[index:index + 1] for a in group], None


def runs_where(path, facts):
    """Where the part at this path computes: in the body of an every-when ('in'), outside ('out'), or in a function
    that goes on as a value ('value'). A function computes where it is called (INCR-20), also by a form over a
    collection; one that nothing calls, as it is written."""
    return called_where(path, facts, ()) or {'out'}


def called_where(path, facts, seen):
    for i in reversed(range(1, len(path))):
        around = node_at(facts.top, path[:i])
        if is_call(around) and around.items[0].text in ('every-when', 'every') and path[i] >= 2:
            return {'in'}
        if is_call(around) and around.items[0].text in ('fn', 'defop'):
            if around.path in seen:
                return set()
            places = named_at(around, facts)
            if not places:
                return {'out'}
            return set().union(*(called_where(calling(p, facts).path, facts, seen + (around.path,))
                                 if calling(p, facts) is not None else {'value'} for p in places))
    return {'out'}
```
