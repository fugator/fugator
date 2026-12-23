---
type: chapter
title: "Übergänge"
status: draft
date: 2026-12-15
needs:
  - "[[00-foundations]]"
  - "[[10-reading]]"
  - "[[20-expressions]]"
  - "[[30-names]]"
  - "[[35-if]]"
  - "[[40-state]]"
  - "[[42-reset-when]]"
  - "[[44-every-when]]"
  - "[[46-entered]]"
  - "[[48-for-each]]"
  - "[[50-fn]]"
  - "[[52-defop]]"
  - "[[54-types]]"
  - "[[56-records]]"
  - "[[58-match]]"
  - "[[59-interfaces]]"
  - "[[60-islands]]"
  - "[[61-ports]]"
  - "[[62-effects]]"
---
# Übergänge

Übergänge im Programm (kern 8, W9): `xfade` blendet zwischen den Zweigen eines Enums nach Gewichten, `:time` macht aus einem springenden Wert Gewichte, `lerp` mischt zwei Werte, und `retain` lässt Elemente einer Menge ausblenden. Die Sätze stehen in [[ADR-0070]]; was `(every n k)` und `pulse-every` rechnen, steht in [[44-every-when]], die beiden Hinweise zu einem Cue in [[42-reset-when]] und [[44-every-when]], und was „Auswahl ohne Blende“ ist, in [[58-match]].

## Wem ein Übergang gehört

![[FADE-01]]

![[FADE-02]]

![[FADE-03]]

## Gewichte

Gewichte sind im Modell kein Wert, den ein Programm hinschreibt: Es bekommt sie vom Operator hinter `:time` ([[FADE-29]]) oder, wenn NK es sagt, von der Show-Engine ([[FADE-07]]). Ein bloßer Wert des Enums ist das Gewicht 1 auf seinem Fall ([[FADE-06]]). Im Lauf sind Gewichte je Fall ein Paar aus einem Wert dieses Falls und seinem Gewicht, in der Folge der Fälle im Enum.

![[FADE-04]]

![[FADE-05]]

![[FADE-06]]

![[FADE-07]]

![[FADE-08]]

![[FADE-09]]

## Die Form

Ein `xfade` hat zuerst die Gewichte, dann die Angaben `:time` und `:inactive`, dann seine Zweige, jeder ein Paar aus Muster und Ausdruck wie bei `match` ([[FADE-22]], [[FADE-23]]).

```python
TIME, INACTIVE = ':time', ':inactive'


def xfade_parts(node):
    """(the weights, the options by keyword, the branches) of an xfade; None if it is not written as
    (xfade gewichte :time t :inactive :freeze (muster k) …) with at least one branch (FADE-22, FADE-23)."""
    items, options = list(node.items[2:]), {}
    while items and is_keyword(items[0]):
        word = items.pop(0).text
        if word not in (TIME, INACTIVE) or word in options or not items:
            return None
        options[word] = items.pop(0)
    if (len(node.items) < 3 or not items or INACTIVE in options and text_of(options[INACTIVE]) not in (':freeze', ':reset')
            or not all(isinstance(b, Seq) and b.open == '(' and len(b.items) == 2 for b in items)):
        return None
    return node.items[1], options, items


def resets(node):
    """Does each branch stand for (reset-when (entered?) k) (FADE-25)?"""
    return INACTIVE in xfade_parts(node)[1] and text_of(xfade_parts(node)[1][INACTIVE]) == ':reset'
```

Der Prüfer liest das erste Argument und den Wert hinter `:time`, wo das `xfade` steht. Jeder Zweig bindet die Namen seines Musters an der Stelle des Zweigs, wie ein Zweig von `match` ([[MATCH-02]]); die Muster sind die von `match`, mit ihren Regeln ([[MATCH-01]], [[MATCH-10]]). Ein Name als ganzes Muster hält das Modell an [[NR-91]].

```python
@scanner('xfade')
def scan_xfade(node, scope, owner, facts):
    parts = xfade_parts(node)
    if parts is None:
        facts.malformed.append((node.line, 'xfade ist nicht als (xfade gewichte :time t :inactive :freeze (muster k) …) geschrieben'))
        return
    weights, options, branches = parts
    facts.note('xfades', node)
    scan(weights, scope, owner, facts)
    if TIME in options:
        scan(options[TIME], scope, owner, facts)
    for pair in branches:
        pattern, expression = pair.items
        names = pattern_names(pattern)
        if is_name(pattern):
            leave_open(facts, 'NR-91', f'der Name {pattern.text} als ganzes Muster eines Zweigs von xfade in Zeile {pattern.line}')
        frame = Frame([Binding(n.text, n.line, pair.path, i) for i, n in enumerate(names)], len(names))
        facts.bindings.extend(frame.bindings)
        facts.note('pattern-literals', literals_in(pattern))
        if len({n.text for n in names}) < len(names):
            facts.note('pattern-twice', pattern)          # E-NAME-02 (MATCH-10)
        scan(expression, scope + (frame,), owner, facts)
```

Der Zweig `((Paar a b) (+ a b))` bindet `a` und `b` an die Payloads seines Falls; ein Name zweimal in einem Muster ist auch hier `E-NAME-02` ([[MATCH-10]]):

```fuga clean value=0.75
(defenum Ding (Paar Float Float) (Leer))
(xfade (Paar 0.5 0.25) ((Paar a b) (+ a b)) (_ 0.25))
```

```fuga finding=E-NAME-02@2
(defenum Ding (Paar Float Float) (Leer))
(xfade (Paar 0.5 0.5) ((Paar c c) c) (_ 0.25))
```

Eine Zahl ist auch hier kein Muster ([[MATCH-01]]):

```fuga finding=E-MUSTER-01@2
(defenum Ding (Wert Float) (Leer))
(xfade (Wert 0.5) ((Wert 0.5) 1.0) (_ 0.25))
```

Ein `prev` auf einem Namen des Musters liest seine Zelle in diesem Zweig, wie in einem Zweig von `match` ([[PREV-02]]): den Payload des vorigen Ticks, in dem der Zweig lief, auch wo das `prev` in jenem Tick nicht rechnete:

```fuga clean value=0.0,0.0,0.5,0.0,1.0
(defenum Ding (Wert Float) (Leer))
(let [t (+ (prev t 0) 1)
      x (+ (prev x 0.0) 0.25)]
  (xfade (Wert x) ((Wert v) (if (= (mod t 2) 1) (prev v 0.0) 0.0)) (_ 0.0)))
```

Den Wert hinter `:time` liest der Prüfer wie jeden anderen Ausdruck, dort, wo das `xfade` steht; vor seiner Bindung ist `d` `E-NAME-01` ([[LET-03]]):

```fuga finding=E-NAME-01@2
(defenum Look (Hell) (Dunkel))
(let [a (xfade (Hell) :time d ((Hell) 1.0) ((Dunkel) 0.0))
      d 0.5]
  a)
```

![[FADE-22]]

![[FADE-23]]

![[NR-91]]

## Welcher Zweig rechnet

Jeder Eintrag der Gewichte gehört zum ersten Zweig, dessen Muster seinen Wert trifft; ein Zweig läuft, wenn er einen Eintrag hat, und sein Gewicht ist die Summe seiner Einträge ([[FADE-10]]). Bevor die Zweige laufen, sagt das `xfade` jeder Funktion in `BRANCHING` ([[35-if]]) für jeden Zweig, ob er läuft; dann rechnet jeder Zweig, der läuft, in der Folge im Text, mit den Namen seines Musters an seiner Stelle ([[MATCH-02]]). Mehrere Einträge treffen einen Zweig nur, wo `_` oder ein Name das ganze Muster ist, und ein Name hält vorher an [[NR-91]].

```python
@form('xfade')
def eval_xfade(node, env, run):
    weights, options, branches = xfade_parts(node)
    value = evaluate(weights, env, run)
    entries = timed(node, value, evaluate(options[TIME], env, run), run) if TIME in options else ((value, 1.0),)
    shares = [[] for _ in branches]
    for v, w in entries:
        shares[next(k for k, pair in enumerate(branches) if matched(pair.items[0], v) is not None)].append((v, w))
    for pair, share in zip(branches, shares):
        for note in BRANCHING:
            note(Seq('(', node.items[:2] + (pair,), node.line, node.path), pair if share else None, run)
    made, effects = [], 0
    for pair, share in zip(branches, shares):
        if share:
            before = len(run.effects)
            made.append((in_branch(node, pair, share[0][0], env, run), weight_of(share)))
            effects += len(run.effects) > before
    if effects and len(made) > 1:
        not_modelled('show-engine', f'eine Wirkung in einem Zweig des xfade in Zeile {node.line}, neben dem ein anderer läuft')
    return mean(made)


def weight_of(share):
    """The weight of a branch: the sum of its entries (FADE-10)."""
    total = share[0][1]
    for v, w in share[1:]:
        total = apply_operator('+', [total, w])
    return total


def in_branch(node, pair, value, env, run):
    """One branch that runs: the names of its pattern at its place; under :inactive :reset it begins anew when it
    is entered (FADE-25)."""
    pattern, expression = pair.items
    inner = Env(dict(env.values), dict(env.places))
    for name, w in zip(pattern_names(pattern), matched(pattern, value)):
        inner.values[name.text] = w
        inner.places[name.text] = pair.path              # a prev on the name reads its cell in this branch (PREV-02)
        run.fresh[(pair.path, name.text)] = w
    if resets(node) and FORMS['entered?'](expression, inner, run):
        run.anew.append(expression.path)
        run = Run({cell: v for cell, v in run.cells.items() if not lies_in(cell[0], expression.path)},
                  run.fresh, run.anew, run.types, run.effects, run.island, run.slower, run.size)
    return evaluate(expression, inner, run)
```

![[FADE-10]]

![[FADE-11]]

![[FADE-12]]

![[FADE-13]]

![[FADE-14]]

## Das gewichtete Mittel

![[FADE-15]]

![[FADE-16]]

![[FADE-17]]

![[FADE-18]]

![[FADE-19]]

## Typen

Das erste Argument hat den Typ des Enums, dessen Fälle die Muster nennen; die Zweige bekommen ihren Typ gemeinsam wie bei `match` ([[TYPE-04]]), und dieser Typ braucht eine Instanz von `Lerp` ([[FADE-20]]). Die Instanz für `Float` hat die Bibliothek ([[FADE-19]]); für einen Typparameter eines `defop` fragt der Prüfer, was `:where` verlangt ([[IFACE-03]]). Über einem Raster kennt `lerp` nur die Bibliothek (NM, Kasten `library`).

```python
@typer('xfade')
def type_xfade(node, t):
    if xfade_parts(node) is None:
        return ANY                                        # E-FORM-03 (FADE-22)
    weights, options, branches = xfade_parts(node)
    got, cases, result = type_of(weights, t), t.var(node.line), t.var(node.line)
    if TIME in options:
        t.expect(FLOAT, type_of(options[TIME], t), options[TIME].line, ':time von xfade')
    for pair in branches:
        pattern, expression = pair.items
        pattern_type(pattern, cases, pair.path, iter(range(len(pattern_names(pattern)))), t)
        t.expect(result, type_of(expression, t), expression.line, 'die Zweige des xfade')
    t.expect(cases, got, node.line, 'das erste Argument von xfade')
    t.unknown_beside([pair.items[1] for pair in branches], node.line, 'die Zweige des xfade')
    t.known(got, lambda: fading(node, got, cases, branches, t))
    lerped(result, node, t)
    return no_function(result, node, t)
```

Steht in einem Zweig ein Raster neben einem Wert, dessen Typ der Prüfer dazu nicht sieht, hält das Modell an, wie bei den Zweigen eines `if` (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures
(defenum Look (Hell) (Dunkel))
(xfade (Hell) ((Hell) 0.5) ((Dunkel) (generate (vox 2 1 1) (fn [p] 1.0))))
```

![[FADE-20]]

![[FADE-21]]

## `:inactive`

![[FADE-24]]

![[FADE-25]]

![[FADE-26]]

![[FADE-27]]

![[FADE-28]]

## `:time`

![[FADE-29]]

![[FADE-30]]

![[FADE-31]]

![[FADE-32]]

![[FADE-33]]

![[FADE-34]]

![[FADE-35]]

![[FADE-36]]

## Zustand, Instanzen und Wirkungen

![[FADE-37]]

![[FADE-38]]

![[FADE-39]]

![[FADE-40]]

## `retain`

![[FADE-41]]

![[FADE-42]]

![[FADE-43]]

![[FADE-44]]

![[FADE-45]]

![[FADE-46]]

![[FADE-47]]

![[FADE-48]]

![[NR-97]]

## Zwei Hinweise eines Cues

Zwei Fallen eines Cues zeigt `check` mit einem Hinweis: wo die Bedingung eines `every-when` im Körper eines `reset-when` Zustand dieses Körpers liest ([[RESET-05]]), und wo die Bedingung eines `reset-when` im Körper eines `every-when` einen Namen von außerhalb dieses Körpers liest ([[EVERY-15]]). Beides gilt auch für die Umschreibungen: für `(every n k)`, dessen Bedingung `(pulse-every n)` zählt ([[EVERY-14]]), und für einen Zweig unter `:inactive :reset`, der für `(reset-when (entered?) k)` steht ([[FADE-25]]). Den Code trägt dieses Kapitel, weil er dafür den Aufrufen eines `defop` und einer Funktion folgt und die Zweige eines `xfade` kennt.

Zum Körper gehören die Operatoren, die er aufruft, und die Funktionen, deren Namen er liest, mit den Namen, die sie binden (`reached` in [[52-defop]]). Was eine Bedingung liest, sucht der Prüfer an ihrem Text und folgt jedem Namen, der im Körper gebunden ist, zu seinem Wert: zum Ausdruck seines `let`, zu dem Wert, den sein Muster trifft, zur Sammlung seines `for-each` und, für einen Parameter, zu dem, was jeder Aufruf im Körper ihm gibt. Einer Funktion folgt er zu ihren Aufrufen über die Namen, an die sie gebunden ist, über die Parameter, denen sie übergeben wird, und über das `let` oder `do`, die Funktion und den `defop`, deren Ergebnis sie ist; als `:key` eines `retain` ruft `retain` sie mit jedem Element auf ([[FADE-42]]). Zum Körper gehört auch jede Funktion, die er so aufruft, mit dem, was sie erreicht. Geht eine Funktion des Programms anders zu ihrem Aufruf, etwa über das Feld eines Records, als Argument des Aufrufs eines Parameters oder durch einen Operator der Bibliothek, und stehen im Programm ein `every-when` und ein Reset, hält das Modell an (Kasten `fn-flow`). Was ein Glied einer Kette bekommt, macht alles, was vor ihm steht ([[DEFOP-31]]). Der Name eines `defop`, eines Records, eines Falls oder einer Methode liest nichts; was ein `defop` an seinen Parametern liest, steht in den Argumenten seines Aufrufs.

```python
def node_at(path, facts):
    """The node at this path of the program; a stage of a chain as it is read, with what the chain puts in (DEFOP-31)."""
    node = facts.top[path[0]]
    for k in path[1:]:
        node = node.items[k]
    return next((stage for chain, whole in facts.notes.get('pipes', []) for stage in stages(whole, chain) if stage.path == path), node)


def stages(whole, chain):
    """The stages of a chain written out, from the last to the first: each calls with the one before as its first argument,
    or runs over it, where it is a for-each (piped)."""
    for _ in chain.items[2:]:
        yield whole
        whole = next(e for e in whole.items[1:] + getattr(whole.items[1], 'items', ()) if e.path[:-1] == chain.path)


def makes(path, facts):
    """The places whose text makes the value here: the place itself, and for a stage of a chain also what stands before it."""
    chain = next((node for node, whole in facts.notes.get('pipes', []) if node.path == path[:-1]), None)
    return [path] if chain is None else [e.path for e in chain.items[1:] if e.path <= path]


def around(path, facts):
    """The node this one stands in as it is read: a member of a chain in the next, the last in the chain, whose value it gives."""
    chain = next((node for node, whole in facts.notes.get('pipes', []) if node.path == path[:-1]), None)
    after = [] if chain is None else [e.path for e in chain.items if e.path > path]
    return node_at(after[0] if after else path[:-1], facts)


def parameter_given(path, facts):
    """The parameter the expression at this path is given to, as the argument of a call of a defop or of a fn a let
    binds; None if it is no such argument."""
    call, head, at = next(((call, head, k) for call, head in facts.notes.get('calls', [])    # a stage of a chain with what the chain puts in (DEFOP-31)
                           for k, e in enumerate(call.items[1:]) if e.path == path), (None, None, None))
    if call is None:
        return None
    for node, own in facts.notes.get('defops', []):
        if head.binding is own and param_parts(defop_parts(node)[1]) is not None:
            name = next((p for p, a in passed(call, node) if a.path == path), None)
            return next((b for b in facts.bindings if b.place == node.path and b.name == name and b.index is not None), None)
    for node, owner in facts.notes.get('fns', []):
        if head.binding is not None and let_binding(node.path, facts) is head.binding:
            return next((b for b in facts.bindings if b.place == node.path and b.index == at), None)
    return None


def goes_to(fn, facts, outer=()):
    """Where this fn goes: each call of it, with the places of its arguments, where it stands at the head of a call or as
    the :key of a retain, through the names a let binds to it, the parameters it is given to, and the let, do, fn and
    defop whose result it is; and each place where it goes anywhere else."""
    calls = {call.path: call for call, head in facts.notes.get('calls', [])}
    keyed = [n.path for n in facts.notes.get('retains', [])]
    found, elsewhere, todo, seen = [], [], [fn.path], [fn.path]
    while todo:
        q = todo.pop()
        if len(q) < 2:
            elsewhere.append(q)
            continue
        up = around(q, facts)
        head = up.items[0].text if is_call(up) else None
        if q[-1] == 0 and q[:-1] in calls:
            found.append((q[:-1], [e.path for e in calls[q[:-1]].items[1:]]))
            continue
        if up.path in keyed:
            found.append((up.path, [up.items[1].path]))           # retain calls the fn at :key with each element (FADE-42)
            continue
        holder = let_binding(q, facts) or parameter_given(q, facts)
        last = q == up.items[-1].path
        if holder is not None:
            more = [u.path for u in facts.uses if u.binding is holder]
        elif last and (head in ('let', 'do') or any(up is chain for chain, whole in facts.notes.get('pipes', []))):
            more = [up.path]
        elif last and head == 'fn' and up.path not in outer:
            given, lost = goes_to(up, facts, outer + (fn.path,))
            elsewhere += lost
            more = [c for c, args in given]
        elif last and head == 'defop':
            more = [call.path for call, callee in operator_calls(facts) if callee is up]
        else:
            elsewhere.append(q)
            continue
        todo += [m for m in more if m not in seen]
        seen += more
    return found, elsewhere


def calls_of_fn(fn, facts):
    """Each call of this fn, with the places of its arguments; None where it goes anywhere else."""
    found, elsewhere = goes_to(fn, facts)
    return None if elsewhere else found


def lost_fn(facts):
    """A fn that comes to its calls in none of the ways calls_of_fn follows, or None."""
    return next((fn for fn, owner in facts.notes.get('fns', []) if calls_of_fn(fn, facts) is None), None)


def belonging(places, facts):
    """These places as reached (52-defop) and each fn called there, with what it reaches, also through those."""
    inside = reached(places, facts)
    more = True
    while more:
        more = [fn.path for fn, owner in facts.notes.get('fns', []) if not any(lies_in(fn.path, i) for i in inside)
                and any(lies_in(c, i) for c, args in calls_of_fn(fn, facts) or [] for i in inside)]
        inside = reached(inside + more, facts)
    return inside


def value_places(b, inside, facts):
    """Where the value of a name bound in these parts comes from (see the text above). The model stops before any fn
    goes to its calls in another way (lost_fn)."""
    node = node_at(b.place, facts)
    head = node.items[0].text if is_call(node) else None
    if head == 'let':
        return [b.place + (1, 2 * b.index + 1)]
    if head == 'defop':
        return [a.path for call, callee in operator_calls(facts) if callee is node and any(lies_in(call.path, i) for i in inside)
                for name, a in passed(call, node) if name == b.name]
    if head == 'fn':
        return [args[b.index] for c, args in calls_of_fn(node, facts)
                if len(args) > b.index and any(lies_in(c, i) for i in inside)]
    if head == 'for-each':
        pairs = each_parts(node)[0]
        return [pairs[b.index][1].path] if b.index < len(pairs) else []
    return [node_at(b.place[:-1], facts).items[1].path]    # a pattern of a match or an xfade: the value it matches


def names_definition(b, facts):
    """Is this the name of a defop, a record, a case or a method? Such a name reads nothing."""
    return b.index is None or text_of(node_at(b.place, facts).items[0]) in ('defenum', 'definterface')


def read_by(places, inside, facts):
    """What an expression at these places reads: the places whose values it reads, itself or through names bound in these
    parts, and the uses there of names bound elsewhere."""
    todo = [q for p in places for q in makes(p, facts)]
    seen, outer = list(todo), []
    while todo:
        p = todo.pop()
        for u in facts.uses:
            if not lies_in(u.path, p) or u.binding is None or names_definition(u.binding, facts):
                continue
            if not any(lies_in(u.binding.place, i) for i in inside):
                outer.append(u)
            elif not u.in_prev:                          # prev reads the cell of the name, not its value
                for more in [q for place in value_places(u.binding, inside, facts) for q in makes(place, facts)]:
                    if more not in seen:
                        seen.append(more)
                        todo.append(more)
    return seen, outer


def bit_inside(node, inside, facts, seen=()):
    """Does (entered?) here, or a call that reads it here, read the bit of a context in these parts? It reads the bit of the
    nearest branch or element around it; where none is, the bit of the context in which its defop is called."""
    top = node_at(min((i for i in inside if lies_in(node.path, i)), key=len), facts)
    if branch_between(top, node, facts) or element_between(top, node):
        return True                                       # the bit of a branch, or of an element (EACH-39)
    return is_call(top) and top.items[0].text == 'defop' and id(top) not in seen and any(
        bit_inside(call, inside, facts, seen + (id(top),)) for call, callee in calls_and_names(facts)
        if callee is top and any(lies_in(call.path, i) for i in inside))


def state_read(places, inside, facts):
    """Does an expression at these places read state that lies in these parts, itself or through a name (RESET-05)?"""
    within = lambda path: any(lies_in(path, i) for i in inside)
    cells = [q.place for q in facts.notes.get('prevs', [])
             if q.target is None or q.target.binding is not None and within(q.target.binding.place)]
    cells += [n.path for n in facts.notes.get('every-whens', [])] + [n.path for n, what in library_cells(facts)]
    cells += [call.path for call, callee in calls_and_names(facts) if way_to_cell(callee, facts) is not None]
    bits = facts.notes.get('entered', []) + [call for call, callee in calls_and_names(facts) if reads_at_call(callee, facts) is not None]
    return any(any(lies_in(c, p) for c in cells) or any(lies_in(e.path, p) and bit_inside(e, inside, facts) for e in bits)
               for p in read_by(places, inside, facts)[0])


def reset_bodies(facts):
    """Each body a cue resets, with the line of its cue: the body of a reset-when, and each branch of an xfade under
    :inactive :reset (FADE-25)."""
    bodies = [(r.line, [e.path for e in r.items[2:]]) for r in facts.notes.get('resets', [])]
    for x in facts.notes.get('xfades', []):
        if resets(x):
            bodies += [(x.line, [pair.items[1].path]) for pair in xfade_parts(x)[2]]
    return bodies


def flow_unknown(facts):
    """Where a fn goes to its calls in another way, the model does not know which body it belongs to or what a condition
    reads; with an every-when and a reset in the program, a hint could hang on it (box fn-flow)."""
    lost = lost_fn(facts) if facts.notes.get('every-whens') and reset_bodies(facts) else None
    if lost is not None:
        leave_open(facts, 'fn-flow', f'die Funktion in Zeile {lost.line} geht auf einem Weg zu ihrem Aufruf, dem das Modell nicht folgt')
    return lost is not None


@rule('RESET-05')
def beat_in_reset(facts):
    if flow_unknown(facts):
        return
    hinted = set()
    for line, body in reset_bodies(facts):
        inside = belonging(body, facts)
        for w in facts.notes.get('every-whens', []):
            if w.line not in hinted and any(lies_in(w.path, i) for i in inside) and state_read([w.items[1].path], inside, facts):
                hinted.add(w.line)
                yield Finding('W-HINWEIS-13', w.line, f'die Bedingung liest Zustand im Körper des Resets aus Zeile {line}; ein Cue lässt ihn neu beginnen')


@rule('EVERY-15')
def cue_in_every(facts):
    if flow_unknown(facts):
        return
    hinted = set()
    for w in facts.notes.get('every-whens', []):
        inside = belonging([e.path for e in w.items[2:]], facts)
        for r in facts.notes.get('resets', []):
            outer = read_by([r.items[1].path], inside, facts)[1] if any(lies_in(r.path, i) for i in inside) else []
            if r.line not in hinted and outer:
                hinted.add(r.line)
                yield Finding('W-HINWEIS-14', r.line, f'die Bedingung liest {outer[0].name} von außerhalb des Körpers des every-when aus Zeile {w.line}; einen Cue zwischen zwei Läufen sieht sie nicht')
```

Ein Schlag, den der Körper nur liest, aber außerhalb bindet, gibt keinen Hinweis; ebenso ein Cue, der nur Namen des Körpers liest ([[RESET-05]], [[EVERY-15]]).

Liest die Bedingung einen Namen, den der Körper bindet, folgt der Prüfer ihm zu seinem Wert. Hier hat `u` Zustand im Körper, `d` nicht, und `check` gibt den Hinweis in Zeile 6:

```fuga finding=W-HINWEIS-13@6 value=1,2,2,3,3,1,2,2
(defop schritt [] -> Int (let [s (+ (prev s 0) 1)] (mod s 4)))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 6)
    (let [d 2
          u (+ (prev u 0) 1)]
      (every-when (= (mod u d) 0) (schritt)))))
```

Ebenso zu dem Wert, den das Muster eines Zweigs trifft:

```fuga finding=W-HINWEIS-13@6 value=1,2,2,3,3,1,2,2
(defenum Takt (Schlag Int))
(defop schritt [] -> Int (let [s (+ (prev s 0) 1)] (mod s 4)))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 6)
    (match (Schlag (let [u (+ (prev u 0) 1)] u))
      ((Schlag n) (every-when (= (mod n 2) 0) (schritt))))))
```

Und zur Sammlung eines `for-each`:

```fuga finding=W-HINWEIS-13@5 value=[1],[2],[2],[3],[3],[1],[2],[2]
(defop schritt [] -> Int (let [s (+ (prev s 0) 1)] (mod s 4)))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 6)
    (for-each [x [(let [u (+ (prev u 0) 1)] u)]]
      (every-when (= (mod x 2) 0) (schritt)))))
```

Steht das `every-when` im Körper eines `defop`, folgt der Prüfer dem Parameter zu den Argumenten der Aufrufe im Körper des Resets. `(schlag 2)` hat Zustand, und der Hinweis steht in Zeile 3, der Zeile des `every-when`:

```fuga finding=W-HINWEIS-13@3 value=1,2,2,3,3,1,2,2
(defop schlag [(n Int)] -> Bool (let [u (+ (prev u 0) 1)] (= (mod u n) 0)))
(defop schritt [] -> Int (let [s (+ (prev s 0) 1)] (mod s 4)))
(defop takt [(c Bool)] -> Int (every-when c (schritt)))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 6) (takt (schlag 2))))
```

Nur die Aufrufe dieses `defop` zählen. Hier bekommt `c` in `takt` den Wert `(= (mod t 2) 0)`, und `t` ist außen gebunden; `(schlag 2)` geht an `zahl`. Es gibt keinen Hinweis:

```fuga clean value=1,3,2,4,3,1,2,2
(defop schlag [(n Int)] -> Bool (let [u (+ (prev u 0) 1)] (= (mod u n) 0)))
(defop schritt [] -> Int (let [s (+ (prev s 0) 1)] (mod s 4)))
(defop takt [(c Bool)] -> Int (every-when c (schritt)))
(defop zahl [(c Bool)] -> Int (if c 1 0))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 6) (+ (takt (= (mod t 2) 0)) (zahl (schlag 2)))))
```

Ein Operator, der `(entered?)` liest, liest das Bit des Zweigs, in dem er aufgerufen wird ([[DEFOP-17]]); liegt der Zweig im Körper, ist das Bit Zustand des Körpers:

```fuga finding=W-HINWEIS-13@6 value=1,2,2,3,3,1,1,2
(defop frisch [] -> Bool (entered?))
(defop schritt [] -> Int (let [s (+ (prev s 0) 1)] (mod s 4)))
(let [t (+ (prev t 0) 1)
      c (= (mod t 2) 0)]
  (reset-when (= t 6)
    (every-when (if c (frisch) false) (schritt))))
```

Ebenso, wo das `every-when` im Körper des Operators steht und der Körper des Resets ihn in einem Zweig aufruft:

```fuga finding=W-HINWEIS-13@2 value=1,1,1,1,1,1,1,1
(defop schritt [] -> Int (let [s (+ (prev s 0) 1)] (mod s 4)))
(defop takt [] -> Int (every-when (entered?) (schritt)))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 6)
    (if true (takt) 0)))
```

Ruft der Körper ihn außerhalb eines Zweigs auf, liest `(entered?)` das Bit des Kontexts, in dem das `reset-when` steht, und es gibt keinen Hinweis, auch wenn ein anderer Operator im Körper in einem Zweig steht:

```fuga clean value=2,2,2,2,2,2,2,2
(defop schritt [] -> Int (let [s (+ (prev s 0) 1)] (mod s 4)))
(defop eins [] -> Int 1)
(defop takt [] -> Int (every-when (entered?) (schritt)))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 6)
    (+ (takt) (if true (eins) 0))))
```

Das Bit eines Elements ist Zustand im Körper des `for-each` ([[EACH-39]]), also im Körper des Resets, und es gibt den Hinweis. Mit dem Cue in Tick 5 beginnt es neu wie die Zelle von `schritt` in jedem Element, und `(schritt)` gibt wieder 1:

```fuga finding=W-HINWEIS-13@4 value=[1|1],[1|1],[1|1],[1|1],[1|1],[1|1],[1|1],[1|1]
(defop schritt [] -> Int (let [s (+ (prev s 0) 1)] (mod s 4)))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 6)
    (for-each [x [1 2]] (every-when (entered?) (schritt)))))
```

Im Körper zweier Resets kommt der Hinweis einmal in seiner Zeile:

```fuga finding=W-HINWEIS-13@6 value=1,2,1,2,2,1,2,2
(defop schlag [(n Int)] -> Bool (let [u (+ (prev u 0) 1)] (= (mod u n) 0)))
(defop schritt [] -> Int (let [s (+ (prev s 0) 1)] (mod s 4)))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 6)
    (reset-when (= t 3)
      (every-when (schlag 2) (schritt)))))
```

Ebenso ein `reset-when` im Körper zweier `every-when`:

```fuga finding=W-HINWEIS-14@5 value=1,2,2,1,1,2,2,3
(defop zaehler [] -> Int (let [z (+ (prev z 0) 1)] z))
(let [t (+ (prev t 0) 1)]
  (every-when (= (mod t 2) 0)
    (every-when true
      (reset-when (= t 4) (zaehler)))))
```

Steht das `reset-when` in einer Funktion, folgt der Prüfer dem Parameter zu den Argumenten ihrer Aufrufe im Körper des `every-when`. `(= t 3)` liest `t` von außerhalb, und der Hinweis steht in Zeile 4:

```fuga finding=W-HINWEIS-14@4 value=1,2,2,3,3,4,4,5
(defop zaehler [] -> Int (let [z (+ (prev z 0) 1)] z))
(let [t (+ (prev t 0) 1)]
  (every-when (= (mod t 2) 0)
    (let [f (fn [k c] (reset-when c k))]
      (f (zaehler) (= t 3)))))
```

Ein Aufruf außerhalb des Körpers zählt dabei nicht; im Körper bekommt `c` nur `true`, und es gibt keinen Hinweis:

```fuga clean value=3,3,3,3,3,3,3,3
(let [t (+ (prev t 0) 1)
      f (fn [k c] (reset-when c k))]
  (+ (f 1 (= t 3))
     (every-when (= (mod t 2) 0) (f 2 true))))
```

Eine Funktion, die der Körper weder aufruft noch beim Namen liest, gehört nicht zu ihm, auch wenn er andere Namen liest. Das `reset-when` in `f` steht deshalb nicht im Körper des `every-when`, und es gibt keinen Hinweis:

```fuga clean value=2,3,4,5
(let [t (+ (prev t 0) 1)
      f (fn [] (reset-when (= t 3) 1))]
  (+ (f) (every-when true t)))
```

Fehlt dem Parameter das Argument, ist der Aufruf `E-AUFRUF-01` ([[DEFOP-34]]), und die Bedingung liest dort nichts:

```fuga finding=E-AUFRUF-01@3
(let [t (+ (prev t 0) 1)
      f (fn [k c] (reset-when c k))]
  (every-when (= (mod t 2) 0) (f 1)))
```

Der Parameter eines `defop`, in dessen Körper das `every-when` steht, ist ein Name von außerhalb dieses Körpers. Die Funktion, die `wende` bekommt, geht über diesen Parameter zu ihrem Aufruf, und das Modell hält nicht an `fn-flow` an:

```fuga finding=W-HINWEIS-14@3 value=1,1,1,1,1,1,1,1
(wende (fn [] true))
(defop zaehler [] -> Int (let [z (+ (prev z 0) 1)] z))
(defop wende [(g (Fn [] Bool))] -> Int (every-when true (reset-when (g) (zaehler))))
```

Ebenso in einer Kette: Ein Glied bekommt zuerst, was die Kette ihm gibt ([[DEFOP-31]]), und danach, was in ihm steht. Hier geht `(fn [] 1)` an `g`, einmal als Argument des Glieds und einmal als Anfang der Kette; `every-when` und Reset stehen daneben, und kein Hinweis hängt an der Funktion:

```fuga clean value=2,3,4,5
(defop ruf [(x Int) (g (Fn [] Int))] -> Int (+ x (g)))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 2) (|> (every-when true t) (ruf (fn [] 1)))))
```

```fuga clean value=2,3,4,5
(let [ruf (fn [x g] (+ x (g)))
      t (+ (prev t 0) 1)]
  (reset-when (= t 2) (|> (every-when true t) (ruf (fn [] 1)))))
```

```fuga clean value=2,3,4,5
(defop ruf [(g (Fn [] Int))] -> Int (g))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 2) (|> (fn [] 1) (ruf) (+ (every-when true t)))))
```

Auch der Wert einer Kette darf eine Funktion sein; `g` ist hier der `fn` aus `mk`, und ihn ruft `(g true)`:

```fuga clean value=1,1,1,1
(let [mk (fn [x] (fn [c] (reset-when c x)))
      g (|> 1 (mk))]
  (every-when true (g true)))
```

```fuga clean value=1,1,1,1
(let [g (|> (fn [c] (reset-when c 1)) (do))]
  (every-when true (g true)))
```

`c` bekommt hier `(= t 2)` aus der Kette und `k` die 1 aus dem Glied; die Bedingung liest über `c` den Namen `t` von außerhalb des `every-when`:

```fuga finding=W-HINWEIS-14@2 value=1,1,1,1
(let [t (+ (prev t 0) 1)
      g (fn [c k] (reset-when c k))]
  (every-when true (|> (= t 2) (g 1))))
```

Was die Kette einem Glied gibt, macht alles, was davor steht. `x` bekommt in `f` den Wert von `(+ 1)`, und in ihn geht der Zustand von `every` ein; `f` steht im Körper des Resets aus Zeile 3. Der Hinweis steht am `every-when` in Zeile 2 und an dem, für das `every` steht, in Zeile 3:

```fuga finding=W-HINWEIS-13@2,W-HINWEIS-13@3 value=1,1,1,1
(defop f [(x Int)] -> Int
  (every-when (= x 2) 1))
(reset-when true (|> (every 2 1) (+ 1) (f)))
```

Was nach ihm steht, geht nicht ein: `c` bekommt nur `(= 1 2)`, und dass `g` und `t` von außerhalb des `every-when` kommen, betrifft die Bedingung nicht:

```fuga clean value=2,3,4,5
(let [t (+ (prev t 0) 1)
      g (fn [c k] (reset-when c k))]
  (every-when true (|> (= 1 2) (g 1) (+ t))))
```

Ein `for-each` als Glied läuft über den Wert der Kette; `x` kommt aus `[t]`:

```fuga finding=W-HINWEIS-14@4 value=1,1,1,1
(let [t (+ (prev t 0) 1)]
  (every-when true
    (count (|> [t]
               (for-each [x] (reset-when (= x 2) 1))))))
```

Ebenso `retain`, dessen `:key` seine Elemente bekommt:

```fuga finding=W-HINWEIS-14@4
(let [t (+ (prev t 0) 1)]
  (every-when true
    (|> [t]
        (retain :key (fn [x] (reset-when (= x 2) x)) :for 1.0))))
```

Der Name eines Falls, eines Records oder einer Methode ist kein Name, dessen Wert die Bedingung liest; hier hängt sie an nichts von außerhalb:

```fuga clean value=1,1,1,1
(defenum Stufe (Hoch (n Int)) (Tief))
(every-when true
  (reset-when (match (Hoch 2) ((Hoch n) (= n 2)) ((Tief) false))
    1))
```

```fuga clean value=1,1,1,1
(defrecord Punkt (a Int))
(every-when true
  (let [p (Punkt :a 2)]
    (reset-when (= p.a 2) 1)))
```

```fuga clean value=1,1,1,1
(definterface Hell [t] (hell [(x t)] -> Int))
(instance Hell Int (hell [x] (+ x 1)))
(every-when true
  (reset-when (= (hell 1) 2) 1))
```

Einem Namen folgt der Prüfer nur einmal, auch wo ein Operator sich selbst aufruft; der Lauf hält dann an `depth` an:

```fuga finding=W-HINWEIS-14@3 open=depth
(defop d [(g (Fn [] Int))] -> Int (d g))
(let [t (+ (prev t 0) 1)]
  (every-when true (reset-when (= t 2) (d (fn [] 1)))))
```

Gibt ein `defop` eine Funktion, folgt der Prüfer ihr über seine Aufrufe. `g` ist die Funktion, die `mk` gibt; das `every-when` ruft sie auf, ihr Reset gehört deshalb zu seinem Körper, und seine Bedingung `c` liest über das Argument `(= t 3)` den Namen `t` von außerhalb. `check` gibt den Hinweis in Zeile 1:

```fuga finding=W-HINWEIS-14@1 value=1,1,1,1,1,1,1,1
(defop mk [] -> (Fn [Bool] Int) (fn [c] (reset-when c 1)))
(let [t (+ (prev t 0) 1)
      g (mk)]
  (every-when (= (mod t 2) 0) (g (= t 3))))
```

Ebenso eine Funktion, die eine Funktion gibt, und ein `let`, dessen Ergebnis sie ist:

```fuga finding=W-HINWEIS-14@2 value=1,2,2,4,4,6,6,8
(let [t (+ (prev t 0) 1)
      mk (fn [] (fn [c] (reset-when c t)))]
  (every-when (= (mod t 2) 0) (let [g (mk)] (g (= t 3)))))
```

Hängt an einer solchen Funktion kein Hinweis, rechnet das Modell ohne einen:

```fuga clean value=2,3,4,5
(defop mk [] -> (Fn [Int] Int) (fn [x] x))
(let [g (mk)
      t (+ (prev t 0) 1)]
  (+ (g 1) (reset-when (= t 2) (every-when true t))))
```

Ebenso das `let`, dessen Ergebnis eine Funktion ist:

```fuga finding=W-HINWEIS-14@2 value=1,1,1,1
(let [t (+ (prev t 0) 1)
      g (let [k 1] (fn [c] (reset-when c k)))]
  (every-when (= (mod t 2) 0) (g (= t 3))))
```

Ebenso das `do`, das für ein `let` steht ([[LET-14]]):

```fuga finding=W-HINWEIS-14@2 value=1,1,1,1
(let [t (+ (prev t 0) 1)
      g (do (fn [c] (reset-when c 1)))]
  (every-when true (g (= t 2))))
```

Die Funktion hinter `:key` ruft `retain` auf; auch sie hält das Modell nicht an:

```fuga clean value=[1|2],[1|2],[1|2]
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 2) (every-when true (for-each [r (retain [1 2] :key (fn [x] x) :for 1.0)] r.value))))
```

`retain` ruft sie mit jedem Element von `xs` auf. Liest eine Bedingung in ihr den Parameter, folgt der Prüfer ihm zu `xs`; hier liest sie über `[t]` den Namen `t` von außerhalb des `every-when`:

```fuga finding=W-HINWEIS-14@1
(let [t (+ (prev t 0) 1)] (every-when true (retain [t] :key (fn [x] (reset-when (< x 2) x)) :for 1.0)))
```

Eine Funktion, die der Wert von `main` ist, ruft niemand im Programm auf; ihr folgt der Prüfer nicht. Ebenso wenig einer Funktion, die eine Funktion gibt, der er selbst nicht folgt, hier als Argument des Aufrufs des Parameters `k`:

```pycon
>>> facts = gather(read('(let [t (+ (prev t 0) 1)] (reset-when (= t 2) (every-when true t)))\n(fn [x] x)'))
>>> [calls_of_fn(fn, facts) for fn, owner in facts.notes['fns']]
[None]
>>> facts = gather(read('(defop ap [(k (Fn [(Fn [] (Fn [Bool] Int))] Int))] -> Int (k (fn [] (fn [c] (reset-when c 1)))))'))
>>> [calls_of_fn(fn, facts) for fn, owner in facts.notes['fns']]
[None, None]
```

## Was das Modell noch nicht enthält

> [!missing] fn-flow
> Wohin eine Funktion als Wert geht, wenn nicht über einen Namen, den ein `let` an sie bindet, einen Parameter, dem sie übergeben wird, das Ergebnis eines `let` oder `do`, einer Funktion oder eines `defop` oder als `:key` eines `retain`, verfolgt das Modell für die zwei Hinweise eines Cues nicht ([[RESET-05]], [[EVERY-15]]): etwa über das Feld eines Records, als Argument des Aufrufs eines Parameters oder durch einen Operator der Bibliothek. Gibt es eine solche Funktion im Programm und dazu ein `every-when` und einen Reset, hält es an, denn ob ein Hinweis kommt, kann daran hängen, zu welchem Körper die Funktion gehört und was eine Bedingung über sie liest. Hier läse die Bedingung `c` über `h` den Namen `t` von außerhalb des `every-when`:

```fuga open=fn-flow
(defop ap [(k (Fn [(Fn [Bool] Int)] Int))] -> Int (k (fn [c] (reset-when c 1))))
(let [t (+ (prev t 0) 1)]
  (every-when (= (mod t 2) 0) (ap (fn [h] (h (= t 3))))))
```

Das Modell hält auch an, wo kein Hinweis an der Funktion hängt; hier stehen ein Reset und ein `every-when` daneben:

```fuga open=fn-flow
(defop ap [(k (Fn [(Fn [Bool] Int)] Int))] -> Int (k (fn [c] (if c 1 0))))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3) (every-when true 1)))
```

> [!missing] show-engine
> Was W9 an NK gibt: Gewichte, die ein Enum-Control im Übergang liefert, die Schreibweise der Lesart als einfacher Wert, Wirkungen in zwei Zweigen, die zugleich laufen, das Gewicht im Zweig lesbar, die Schwelle für kleine Gewichte und die Spur einer Timeline auf Gewichten ([[FADE-07]], [[FADE-39]]). Dazu, was die Show mit `Send` an einen Eingang mit `:from` schickt ([[72-sources]]). Dort hält das Modell an.

Was nach [[ADR-0070]] nicht in dieses Paket gehört, hält wie vorher an seinem Kasten: `Lerp` für Records (für Vektoren und `Color` rechnet es seit [[ADR-0088]], [[LIB-40]]), `derive Lerp`, der Verlauf des Gewichts, `xfade` über Raster und `:phase` an der Bibliothek (Kasten `library` in [[20-expressions]]), derselbe Operator mit Zustand in zwei Zweigen an `instances` ([[DEFOP-04]]), ein Fall ohne Zweig an `holes` ([[58-match]]) und ein `prev` über `tick-dt` an `time-values` ([[60-islands]]); `tick-dt` selbst ist seit [[ADR-0088]] eine `Duration` ([[TIME-04]]). Das Modell rechnet außerdem jede Bindung eines `let`, auch was vor einem `xfade` steht und nur ein Zweig liest, der nicht läuft; kern 7 Nr. 13 sagt dagegen: „Gerechnet wird nur, was in diesem Tick gebraucht wird“. Diese Lücke hat das Modell schon vor diesem Kapitel.
