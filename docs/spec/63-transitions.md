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

Der Prüfer liest das erste Argument und den Wert hinter `:time`, wo das `xfade` steht. Jeder Zweig bindet die Namen seines Musters an der Stelle des Zweigs, wie ein Zweig von `match` ([[MATCH-02]]); die Muster sind die von `match`, mit ihren Regeln ([[MATCH-01]], [[MATCH-10]]). Ein Name als ganzes Muster ist hier ein Fehler ([[FADE-49]]).

```python
MIXING.append('xfade')


@scanner('xfade')
def scan_xfade(node, scope, owner, facts):
    parts = xfade_parts(node)
    if parts is None:
        facts.malformed.append((node.line, 'xfade ist nicht als (xfade gewichte :time t :inactive :freeze (muster k) …) geschrieben'))
        return apart(node, (), scope, owner, facts)
    weights, options, branches = parts
    facts.note('xfades', node)
    scan(weights, scope, owner, facts)
    if TIME in options:
        scan(options[TIME], scope, owner, facts)
    for pair in branches:
        pattern, expression = pair.items
        names = pattern_names(pattern)
        if is_name(pattern):
            facts.note('xfade-names', pattern)            # E-MUSTER-04 (FADE-49)
        frame = Frame([bound_as(n, pair.path, i) for i, n in enumerate(names)], len(names))
        facts.bindings.extend(frame.bindings)
        note_literals(pattern, facts)
        note_twice(names, facts)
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

![[FADE-49]]

![[NR-91]]

## Welcher Zweig rechnet

Jeder Eintrag der Gewichte gehört zum ersten Zweig, dessen Muster seinen Wert trifft; ein Zweig läuft, wenn er einen Eintrag hat, und sein Gewicht ist die Summe seiner Einträge ([[FADE-10]]). Bevor die Zweige laufen, sagt das `xfade` jeder Funktion in `BRANCHING` ([[35-if]]) für jeden Zweig, ob er läuft; dann rechnet jeder Zweig, der läuft, in der Folge im Text, mit den Namen seines Musters an seiner Stelle ([[MATCH-02]]). Mehrere Einträge treffen einen Zweig nur, wo `_` das ganze Muster ist; ein Name ist dort ein Fehler ([[FADE-49]]).

```python
WEIGHED = [lambda node, value, env, run: ((value, 1.0),)]    # the first argument, its value -> (value, weight) for each case it gives (99-cues)


@form('xfade')
def eval_xfade(node, env, run):
    weights, options, branches = xfade_parts(node)
    value, *t = all_of([tried(evaluate, e, env, run) for e in [weights] + ([options[TIME]] if TIME in options else [])])
    entries = timed(node, value, *t, run) if t else WEIGHED[0](weights, value, env, run)
    shares, lost = [[] for _ in branches], []
    for v, w in entries:                                 # one without a branch meets a hole (FADE-12)
        k = next((k for k, pair in enumerate(branches) if matched(pair.items[0], v) is not None), None)
        (lost if k is None else shares[k]).append((v, w))
    for pair, share in zip(branches, shares):
        for note in BRANCHING:
            note(Seq('(', node.items[:2] + (pair,), node.line, node.path), pair if share else None, run)
    made, effects = [], 0
    for pair, share in zip(branches, shares):
        if share:
            before = len(run.effects)
            made.append((tried(in_branch, node, pair, share[0][0], env, run), weight_of(share)))
            effects += len(run.effects) > before
    if effects and len(made) > 1:
        not_modelled('show-engine', f'eine Wirkung in einem Zweig des xfade in Zeile {node.line}, neben dem ein anderer läuft')
    parts = all_of([v for v, w in made] + [HOLE] * bool(lost))[:len(made)] + [w for v, w in made]
    return mixed(parts, lambda typ, parts: mean(list(zip(parts, parts[len(made):])), typ, node, env, run), node, env, run, 'xfade')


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
        inner.places[name.text] = pair.path              # a prev on the name reads its cell in this branch (PREV-02)
        inner.values[name.text] = kept_in((pair.path, name.text), w, run)
    if resets(node) and FORMS['entered?'](expression, inner, run):
        run.anew.append(expression.path)
        run = Run({cell: v for cell, v in run.cells.items() if not lies_in(cell[0], expression.path)},
                  run.fresh, run.anew, run.types, run.effects, run.island, run.slower, run.size, run.on_gpu, begun=run.begun)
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

Das erste Argument hat den Typ des Enums, dessen Fälle die Muster nennen; die Zweige bekommen ihren Typ gemeinsam wie bei `match` ([[TYPE-04]]), und dieser Typ braucht eine Instanz von `Lerp` ([[FADE-20]]). Die Instanz für `Float` hat die Bibliothek ([[FADE-19]]); für einen Typparameter eines `defop` fragt der Prüfer, was `:where` verlangt ([[IFACE-03]]). Über Rastern genügt die Instanz ihres Texel-Typs ([[FADE-52]]); eine für das Raster selbst geht vor ([[FADE-18]]).

```python
def mixed_over_texels(node, parts, result, t):
    """Over rasters a form that mixes these parts does it texel by texel (FADE-52)."""
    t.soon(lambda: any(interface == 'Lerp' and may_name(name, result) for interface, name in t.facts.notes['instance-of'])
           or t.lifts.append((node, parts)), lambda: not open_vars(result))


@typer('xfade')
def type_xfade(node, t):
    weights, options, branches = xfade_parts(node)
    got, cases, given = type_of(weights, t), t.var(node.line), []
    if TIME in options:
        t.expect(FLOAT, type_of(options[TIME], t), options[TIME], ':time von xfade')
    for pair in branches:
        pattern, expression = pair.items
        pattern_type(pattern, cases, pair.path, iter(range(len(pattern_names(pattern)))), t)
        given.append((type_of(expression, t), expression))
    t.expect(cases, got, weights, 'das erste Argument von xfade')
    t.known(got, lambda: fading(node, got, cases, branches, t))
    result = t.together(given, 'die Zweige des xfade')
    lerped(result, node, t)
    mixed_over_texels(node, [pair.items[1] for pair in branches], result, t)
    return no_function(result, node, t)
```

Ein Raster in einem Zweig neben einem Wert der CPU im anderen sind zwei Typen, wie in den Zweigen eines `if` ([[RASTER-92]]):

```fuga finding=E-TYP-09@2
(defenum Look (Hell) (Dunkel))
(xfade (Hell) ((Hell) 0.5) ((Dunkel) (generate (vox 2 1 1) (fn [p] 1.0))))
```

![[FADE-20]]

![[FADE-52]]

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

![[FADE-50]]

![[FADE-51]]

![[NR-97]]

## Zwei Hinweise eines Cues

Zwei Fallen eines Cues zeigt `check` mit einem Hinweis: wo die Bedingung eines `every-when` im Körper eines `reset-when` Zustand dieses Körpers liest ([[RESET-05]]), und wo die Bedingung eines `reset-when` im Körper eines `every-when` einen Namen von außerhalb dieses Körpers liest ([[EVERY-15]]). Beides gilt auch für die Umschreibungen: für `(every n k)`, dessen Bedingung `(pulse-every n)` zählt ([[EVERY-14]]), und für einen Zweig unter `:inactive :reset`, der für `(reset-when (entered?) k)` steht ([[FADE-25]]). Den Code trägt dieses Kapitel, weil er dafür den Aufrufen eines `defop` und einer Funktion folgt und die Zweige eines `xfade` kennt.

Zum Körper gehören die Operatoren, die er aufruft, und die Funktionen, deren Namen er liest, mit den Namen, die sie binden (`reached` in [[52-defop]]). Was eine Bedingung liest, sucht der Prüfer an ihrem Text und folgt jedem Namen, der im Körper gebunden ist, zu seinem Wert: zum Ausdruck seines `let`, zu dem Wert, den sein Muster trifft, zur Sammlung seines `for-each` und, für einen Parameter, zu dem, was jeder Aufruf im Körper ihm gibt. Einer Funktion folgt er zu ihren Aufrufen über die Namen, an die sie gebunden ist, über die Parameter, denen sie übergeben wird, und über das `let` oder `do`, die Funktion und den `defop`, deren Ergebnis sie ist; als `:key` eines `retain` ruft `retain` sie mit jedem Element auf ([[FADE-42]]). Zum Körper gehört auch jede Funktion, die er so aufruft, mit dem, was sie erreicht. Ein Operator der Bibliothek, der eine Funktion bekommt und nichts gibt, was eine sein oder halten kann, ruft sie nur auf, etwa `generate`, `fold` oder `track` über einem `Clip`, der rechnet ([[LINE-41]]); was er ihrem Parameter gibt, macht er aus dem, was in seinem Aufruf steht, und dort sucht der Prüfer weiter. Geht eine Funktion noch anders zu ihrem Aufruf, etwa als Argument des Aufrufs eines Parameters oder im Payload eines Falls, weiß das Modell nicht, was ihre Parameter bekommen; liest eine Bedingung einen von ihnen, hält es an (Kasten `fn-flow`). Ebenso hält es an, wenn im Programm ein `every-when` und ein Reset stehen und eines davon zu einer Funktion gehört, die einem dieser anderen Wege folgt oder an einen Operator der Bibliothek geht. Der Name eines `defop`, eines Records, eines Falls oder einer Methode liest nichts; was ein `defop` an seinen Parametern liest, steht in den Argumenten seines Aufrufs.

```python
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
        up = node_at(facts, q[:-1])
        head = up.items[0].text if is_call(up) else None
        if q[-1] == 0 and q[:-1] in calls:
            found.append((q[:-1], [e.path for e in calls[q[:-1]].items[1:]]))
            continue
        if up.path in keyed:
            found.append((up.path, [up.items[1].path]))           # retain calls the fn at :key with each element (FADE-42)
            continue
        bound = let_binding(q, facts)
        holders = parameters_given(q, facts)[1] if bound is None else [bound]
        last = q == up.items[-1].path
        if holders:
            more = [u.path for u in facts.uses if any(u.binding is b for b in holders)]
        elif value_place(q, facts) != q:
            more = [value_place(q, facts)]
        elif last and head == 'fn' and up.path not in outer:
            given, lost = goes_to(up, facts, outer + (fn.path,))
            elsewhere += lost
            more = [c for c, args in given]
        elif last and any(up is form for form in operators_written(facts)):
            more = [call.path for call in calls_into(up, facts)]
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


def may_hold_a_fn(typ):
    """Can a value of this type be a function or hold one, as far as the type says it?"""
    return not isinstance(typ, Con) or typ == ANY or is_function(typ) or any(map(may_hold_a_fn, typ.args))


def only_run(q, facts):
    """The call of an operator of the library that gets a fn at this place and only runs it, for what it gives holds none;
    None where the fn goes on from there."""
    call = node_at(facts, q[:-1]) if q[:-1] else None
    of_the_library = any(call is form and form.items[0].text not in KERN_FORMS for form in facts.notes.get('forms', []))
    return call.path if of_the_library and not may_hold_a_fn(final_type(call, typing(facts))) else None


def belonging(places, facts):
    """These places as reached (52-defop) and each fn, defop and method called there, with what it reaches, also through those."""
    calls = [(fn, [c for c, args in calls_of_fn(fn, facts) or []]) for fn, owner in facts.notes.get('fns', [])]
    calls += [(form, [call.path for call in calls_into(form, facts)]) for form in operators_written(facts)]
    inside = reached(places, facts)
    more = True
    while more:
        more = [form.path for form, at in calls if not any(lies_in(form.path, i) for i in inside) and any(lies_in(c, i) for c in at for i in inside)]
        inside = reached(inside + more, facts)
    return inside


MATCHED = []              # functions(b, facts) -> the places of the value that a pattern of a later form matches, none of them where a cell holds it; None for a name of another


def matched_later(b, facts):
    """What MATCHED says of this name."""
    return next((places for find in MATCHED for places in [find(b, facts)] if places is not None), None)


def value_places(b, inside, facts):
    """Where the value of a name bound in these parts comes from (see the text above); the model stops at a parameter of a
    fn of which it does not know what it gets."""
    node = node_at(facts, b.place)
    head = node.items[0].text if is_call(node) else None
    if head == 'let':
        return [b.place + (1, 2 * b.index + 1)]
    if any(node is form for form in operators_written(facts)):
        return [a.path for call in calls_into(node, facts) if any(lies_in(call.path, i) for i in inside)
                for a in call.items[1:] if any(p is b for p in parameters_given(a.path, facts)[1])]
    if head == 'fn':
        found, elsewhere = goes_to(node, facts)
        runs = [only_run(q, facts) for q in elsewhere]
        if None in runs:
            leave_open(facts, 'fn-flow', f'was {b.name} in Zeile {node.line} ist')
        given = [(c, args[b.index]) for c, args in found if len(args) > b.index] + [(c, c) for c in runs if c is not None]
        return [p for c, p in given if any(lies_in(c, i) for i in inside)]
    if head == 'for-each':
        pairs = each_parts(node)[0]
        return [pairs[b.index][1].path] if b.index < len(pairs) else []
    later = matched_later(b, facts)
    return [node_at(facts, b.place[:-1]).items[1].path] if later is None else later    # of a match or an xfade: the value it matches


def read_by(places, inside, facts):
    """What an expression at these places reads: the places whose values it reads, itself or through names bound in these
    parts, and the uses there of names bound elsewhere."""
    todo, seen, outer = list(places), list(places), []
    while todo:
        p = todo.pop()
        for u in facts.uses:
            if not lies_in(u.path, p) or u.binding is None or names_definition(u.binding, facts):
                continue
            if not any(lies_in(u.binding.place, i) for i in inside):
                outer.append(u)
            elif not u.in_prev:                          # prev reads the cell of the name, not its value
                for more in value_places(u.binding, inside, facts):
                    if more not in seen:
                        seen.append(more)
                        todo.append(more)
    return seen, outer


def bit_inside(node, inside, facts, seen=()):
    """Does (entered?) here, or a call that reads it here, read the bit of a context in these parts? It reads the bit of the
    nearest branch or element around it; where none is, the bit of the context in which its defop is called."""
    top = node_at(facts, min((i for i in inside if lies_in(node.path, i)), key=len))
    if branch_between(top, node, facts) or element_between(top, node):
        return True                                       # the bit of a branch, or of an element (EACH-39)
    return is_call(top) and top.items[0].text == 'defop' and id(top) not in seen and any(
        bit_inside(call, inside, facts, seen + (id(top),)) for call, callee in calls_and_names(facts)
        if callee is top and any(lies_in(call.path, i) for i in inside))


def state_read(places, inside, facts):
    """Does an expression at these places read state that lies in these parts, itself or through a name (RESET-05)?"""
    within = lambda path: any(lies_in(path, i) for i in inside)
    cells = [q.place for q in facts.notes.get('prevs', [])
             if q.target is None and not is_blank(q.of) or q.target is not None and q.target.binding is not None and within(q.target.binding.place)]
    cells += [n.path for n in facts.notes.get('every-whens', [])] + [n.path for n, what in library_cells(facts)]
    cells += [call.path for call, callee in calls_and_names(facts) if way_to_cell(callee, facts) is not None]
    cells += [u.path for u in facts.uses if u.binding is not None and within(u.binding.place) and matched_later(u.binding, facts) == []]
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
    """Where a fn goes to its calls in another way, the model does not know which body it belongs to; with an every-when and a
    reset in the program, a hint could hang on one of them that belongs to it (box fn-flow)."""
    beats = [(w.line, w.path) for w in facts.notes.get('every-whens', [])]
    cues = [(line, path) for line, body in reset_bodies(facts) for path in body]
    lost = [fn.path for fn, owner in facts.notes.get('fns', []) if beats and cues and calls_of_fn(fn, facts) is None]
    inside = belonging(lost, facts)
    line = next((line for line, path in beats + cues if any(lies_in(path, i) for i in inside)), None)
    if line is not None:
        leave_open(facts, 'fn-flow', f'was in Zeile {line} steht, gehört zu einer Funktion, die auf einem Weg zu ihrem Aufruf geht, dem das Modell nicht folgt')
    return line is not None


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

Einem Namen folgt der Prüfer nur einmal, auch wo ein Operator sich selbst aufruft; der Lauf scheitert dann an der Grenze der Tiefe:

```fuga finding=W-HINWEIS-14@3 value=_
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

Die Funktion hinter `:key` ruft `retain` auf; auch sie hält das Modell nicht an:

```fuga clean value=[1|2],[1|2],[1|2]
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 2) (every-when true (for-each [r (retain [1 2] :key (fn [x] x) :for 1.0)] r.value))))
```

`retain` ruft sie mit jedem Element von `xs` auf. Liest eine Bedingung in ihr den Parameter, folgt der Prüfer ihm zu `xs`; hier liest sie über `[t]` den Namen `t` von außerhalb des `every-when`:

```fuga finding=W-HINWEIS-14@1
(let [t (+ (prev t 0) 1)] (every-when true (retain [t] :key (fn [x] (reset-when (< x 2) x)) :for 1.0)))
```

An einem Operator der Bibliothek, der seine Funktion nur aufruft, hält das Modell nicht an. Ein Bild darf also neben einem Cue und einem Schlag stehen:

```fuga clean value=2x1[2.0;2.0],2x1[4.0;4.0],2x1[3.0;3.0],2x1[6.0;6.0]
(let [t (+ (prev t 0) 1)
      n (reset-when (= t 3) (let [z (+ (prev z 0) 1)] z))
      m (every-when (= (mod t 2) 0) t)]
  (generate (pixels 2 1) (fn [p] (float (+ n m)))))
```

Ebenso eine Spur, deren `Clip` rechnet:

```fuga clean value=2.0,3.0,3.0,3.0
(Timeline stueck (Track licht (Clip (fn [x] 1.0) 0:00)))
(let [t (+ (prev t 0) 1)
      n (reset-when (= t 3) (let [z (+ (prev z 0) 1)] z))]
  (every-when (= (mod t 2) 0) (+ (float n) (track stueck.licht (seconds 1.0) :else 0.0))))
```

Was seine Parameter bekommen, steht in seinem Aufruf. Hier liest die Bedingung über `summe` die Funktion und die Liste, und in der Liste steht `t` von außerhalb des `every-when`:

```fuga finding=W-HINWEIS-14@4 value=1,1,1,1
(let [t (+ (prev t 0) 1)]
  (every-when true
    (let [summe (fold 0 [t 2] (fn [a b] (+ a b)))]
      (reset-when (= summe 4) 1))))
```

Ohne `t` in der Liste liest sie nichts von außerhalb:

```fuga clean value=1,1,1,1
(let [t (+ (prev t 0) 1)]
  (every-when (= (mod t 2) 0)
    (let [summe (fold 0 [1 2] (fn [a b] (+ a b)))]
      (reset-when (= summe 4) 1))))
```

In einem Reset geht ebenso der Zustand von `u` über `fold` in die Bedingung ein:

```fuga finding=W-HINWEIS-13@5 value=1,1,1,1
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 6)
    (let [u (+ (prev u 0) 1)
          summe (fold u [1 2] (fn [a b] (+ a b)))]
      (every-when (= (mod summe 2) 0) 1))))
```

Eine Spur, deren `Clip` rechnet, liest an ihrer Stelle den Kopf, hier `t`:

```fuga finding=W-HINWEIS-14@4 value=1,1,1,1
(Timeline stueck (Track licht (Clip (fn [x] (seconds x)) 0:00)))
(let [t (+ (prev t 0) 1)]
  (every-when true
    (reset-when (> (track stueck.licht (seconds t) :else 0.0) 2.0) 1)))
```

Bekommt eine Funktion auf zwei Wegen etwas, zählt jeder, wie bei zwei Aufrufen: `b` bekommt in der Bedingung die 1 und in `filter` ein Element von `[t]`:

```fuga finding=W-HINWEIS-14@5 value=0,1,1,1
(let [t (+ (prev t 0) 1)]
  (every-when true
    (let [gross (fn [b] (> b 1))
          viele (count (filter [t] gross))]
      (reset-when (gross 1) viele))))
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
> Wohin eine Funktion als Wert geht, wenn nicht über einen Namen, den ein `let` an sie bindet, einen Parameter, dem sie übergeben wird, das Ergebnis eines `let` oder `do`, einer Funktion oder eines `defop` oder als `:key` eines `retain`, verfolgt das Modell für die zwei Hinweise eines Cues nicht ([[RESET-05]], [[EVERY-15]]): etwa als Argument des Aufrufs eines Parameters, im Payload eines Falls oder durch einen Operator der Bibliothek. Gehört zu einer solchen Funktion ein `every-when` oder ein Reset und steht im Programm auch das andere, hält es an, denn ob ein Hinweis kommt, kann daran hängen, zu welchem Körper die Funktion gehört. Liest eine Bedingung einen Parameter einer solchen Funktion, hält es ebenso an, außer an einem Operator der Bibliothek, der sie nur aufruft. Für die Frage, ob an einem Aufruf eine `Seq` ankommt ([[COLL-69]], Abschnitt „Wo eine `Seq` ankommt“ in [[64-collections]]), verfolgt es außerdem nicht, was eine Methode eines Interface bekommt und gibt, noch eine Funktion, die ein Operator bei jedem Aufruf seiner selbst neu um die alte baut, noch weiter, als dort steht: derselben `fn` höchstens fünfmal in sich selbst, einem Wert, der eine von mehr als zwanzig Funktionen sein kann, gar nicht, und im ganzen Programm höchstens 20 000 Aufrufen; hängt eine Meldung daran, hält es dort an. Welche Funktion ein Muster aus einem Payload nimmt, verfolgt es auch für einen GPU-Körper nicht und hält dort an ([[GPU-20]]). Im ersten Beispiel läse die Bedingung `c` über `h` den Namen `t` von außerhalb des `every-when`:

```fuga open=fn-flow
(defop ap [(k (Fn [(Fn [Bool] Int)] Int))] -> Int (k (fn [c] (reset-when c 1))))
(let [t (+ (prev t 0) 1)]
  (every-when (= (mod t 2) 0) (ap (fn [h] (h (= t 3))))))
```

Hier liest die Bedingung über `f` den Parameter `x`, und was er bekommt, wenn ein Muster die Funktion aus einem Payload nimmt, weiß das Modell nicht:

```fuga open=fn-flow
(every-when true
  (match (Some (fn [x] (= x 2)))
    ((Some f) (reset-when (f 1) 1))
    ((None) 0)))
```

Ebenso, wo eine Funktion auch als Argument des Aufrufs eines Parameters weitergeht; was `b` hinter `k` bekommt, weiß es nicht:

```fuga open=fn-flow
(defop ap [(k (Fn [(Fn [Int] Bool)] Int))] -> Int
  (every-when true
    (let [f (fn [b] (= b 2))]
      (reset-when (f 1) (k f)))))
(ap (fn [h] (if (h 2) 1 0)))
```

Und wo sie der Wert von `main` ist:

```fuga finding=E-FUNKTION-02@6 open=fn-flow
(defop mk [] -> (Fn [Int] Bool)
  (let [f (fn [b] (= b 2))
        n (reset-when (f 1) 1)]
    f))
(defop schlag [] -> Bool (every-when true (let [g (mk)] (g 2))))
(mk)
```

Eine Form der Sprache ruft keine Funktion auf, die an ihrer Stelle steht. Hier ist die Bedingung selbst eine Funktion; das ist ein Fehler, und einen Hinweis gibt es dazu nicht:

```fuga finding=E-TYP-09@1 open=fn-flow
(reset-when true (every-when (fn [y] y) 1))
```

Bekommt sie dort ein Operator der Bibliothek, der sie nur aufruft, rechnet es:

```fuga clean value=3,3,3,3
(defop mk [] -> (Fn [Int Int] Int)
  (let [f (fn [a b] (+ a b))
        n (reset-when (= (f 1 2) 3) 1)]
    f))
(defop schlag [] -> Int (every-when true (let [g (mk)] (g 1 2))))
(fold 0 [1 2] (mk))
```

Bei einer Funktion, die ein Operator der Bibliothek aufruft und zu der ein Cue gehört, hält das Modell auch an, wo sich die Antwort denken ließe:

```fuga open=fn-flow
(let [t (+ (prev t 0) 1)]
  (every-when true
    (fold 0 [1 t] (fn [a b] (reset-when (= b 2) (+ a b))))))
```

Gehört weder ein `every-when` noch ein Reset zu der Funktion, rechnet das Modell; hier stehen beide daneben:

```fuga clean value=1,1,1,1
(defop ap [(k (Fn [(Fn [Bool] Int)] Int))] -> Int (k (fn [c] (if c 1 0))))
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 3) (every-when true 1)))
```

Ebenso, wo im ganzen Programm nur das eine steht:

```fuga clean value=3
(fold 0 [1 2] (fn [a b] (reset-when (= b 2) (+ a b))))
```

> [!missing] show-engine
> Was W9 an NK gibt und [[ADR-0170]] nicht beantwortet: Wirkungen in zwei Zweigen, die zugleich laufen, das Gewicht im Zweig lesbar, die Schwelle für kleine Gewichte und die Spur einer Timeline auf Gewichten ([[FADE-39]]). Dazu eine Zeile des Drehbuchs für einen Eingang mit `:from` ([[72-sources]]). Dort hält das Modell an. Welche Gewichte ein Enum-Control im Übergang gibt und wo sein einfacher Wert gilt, sagt [[99-cues]] ([[CUE-27]], [[CUE-30]]).

Was nach [[ADR-0070]] nicht in dieses Paket gehört, hält wie vorher an seinem Kasten: der Verlauf des Gewichts und `:phase` an der Bibliothek (Kasten `library` in [[20-expressions]]), derselbe Operator mit Zustand in zwei Zweigen an `instances` ([[DEFOP-04]]) und ein `prev` über `tick-dt` an `time-values` ([[60-islands]]). Ein Fall ohne Zweig hat seit [[ADR-0125]] keinen Wert und steht in der Liste der unfertigen Stellen ([[HOLE-02]]); `Lerp` rechnet für Vektoren und `Color` seit [[ADR-0088]] ([[LIB-40]]) und für Records seit [[ADR-0112]] ([[IFACE-28]]); `tick-dt` selbst ist seit [[ADR-0088]] eine `Duration` ([[TIME-04]]). Das Modell rechnet außerdem jede Bindung eines `let`, auch was vor einem `xfade` steht und nur ein Zweig liest, der nicht läuft; kern 7 Nr. 13 sagt dagegen: „Gerechnet wird nur, was in diesem Tick gebraucht wird“. Diese Lücke hat das Modell schon vor diesem Kapitel.
