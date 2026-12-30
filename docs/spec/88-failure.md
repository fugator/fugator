---
type: chapter
title: "Löcher und Fehler"
status: draft
date: 2026-12-23
needs:
  - "[[20-expressions]]"
  - "[[40-state]]"
  - "[[44-every-when]]"
  - "[[50-fn]]"
  - "[[52-defop]]"
  - "[[53-purity]]"
  - "[[56-records]]"
  - "[[58-match]]"
  - "[[60-islands]]"
  - "[[61-ports]]"
  - "[[62-effects]]"
  - "[[63-transitions]]"
  - "[[67-rasters]]"
  - "[[69-swap]]"
  - "[[70-modules]]"
  - "[[71-incremental]]"
  - "[[85-data]]"
  - "[[54-types]]"
  - "[[73-library]]"
---
# Löcher und Fehler

Ein Loch (`_`) heißt „fehlt noch“, und ein Fehler zur Laufzeit heißt „hier und jetzt nicht“. Für das Programm ist beides dasselbe: Der Ausdruck hat in diesem Tick keinen Wert. Dann setzt nur aus, was diesen Wert braucht; alles andere läuft weiter. Eine Show steht nicht still, weil eine Zeile einer Datei kaputt ist, und an einem unfertigen Programm sieht man schon, was fertig ist.

Die Grundsätze stehen in `ne-abschluss.md` 5.2b und 6.1a; die Sätze dieses Kapitels in [[ADR-0125]]. Einige Regeln dazu stehen dort, wo ihre Form steht: am `for-each` [[EACH-35]] bis [[EACH-38]], am `fold` [[COLL-35]], an Wirkungen [[EFFECT-12]], beim Neu-Rechnen [[INCR-25]], in GPU-Körpern [[GPU-18]] bis [[GPU-20]], in Abläufen [[STEP-30]], [[STEP-31]], [[STEP-56]] und [[STEP-57]]. Was ein Ausgang zeigt, der nichts Neues bekommt, sagt `:fallback` in [[86-devices]].

Im Modell rechnet `evaluate` in [[20-expressions]] einen Ausdruck zu seinem Wert oder hebt `Missing` mit einem `NoValue`: dem Text des Fehlers und ob er an einem Loch liegt. Jede Form, die mehrere Argumente hat, rechnet erst alle (`all_of`) und gibt dann auf. Was einen fehlenden Wert aushält, fragt mit `tried`: ein Körper für jeden seiner Ausdrücke, eine Zelle für ihren neuen Wert, `catch` für das, was es fängt. In den Beispielen und in der Ausgabe von `run` steht `_` für einen Tick ohne Wert ([[ADR-0126]]).

## Löcher

![[HOLE-01]]

![[HOLE-02]]

![[HOLE-03]]

![[HOLE-04]]

![[HOLE-05]]

Welchen Typ ein Loch hat, sagen [[TYPE-06]], [[TYPE-34]] und [[TYPE-35]].

## Ein Wert oder keiner

![[FAIL-01]]

![[FAIL-02]]

![[FAIL-03]]

![[FAIL-04]]

![[FAIL-05]]

![[FAIL-06]]

![[FAIL-07]]

![[FAIL-08]]

![[FAIL-09]]

![[FAIL-10]]

## Wo zwei Sätze zusammentreffen

An drei Stellen trifft „behält den alten Wert“ auf einen Satz, der etwas anderes sagt. Welcher gilt, steht hier.

![[FAIL-11]]

![[FAIL-12]]

![[FAIL-13]]

## `raise`

![[FAIL-14]]

![[FAIL-15]]

![[FAIL-16]]

## Was in einem Fehler steht

![[FAIL-17]]

![[FAIL-18]]

![[FAIL-19]]

![[FAIL-20]]

## Fangen

![[FAIL-21]]

![[FAIL-22]]

![[FAIL-23]]

![[FAIL-24]]

![[FAIL-25]]

![[FAIL-26]]

## `Result`

![[FAIL-27]]

![[FAIL-28]]

![[FAIL-29]]

## Operatoren dazu

![[FAIL-30]]

![[FAIL-31]]

![[FAIL-32]]

![[FAIL-33]]

![[FAIL-42]]

## Was scheitern kann, und wohin ein fehlender Wert führt

Ob ein Aufruf scheitern kann, sieht der Prüfer dem Text an ([[FAIL-34]]). `failing` geht von jedem `!` der Bibliothek und jedem `raise` nach außen: zum Aufruf des `defop` oder der Methode, in deren Körper es steht, und zum Aufruf, der eine Funktion damit bekommt. Was in einem `catch` steht, zählt für das nicht, was um das `catch` herum steht.

```python
def caught(path, part, facts):
    """Does a catch in this part of the program catch what fails at the place?"""
    return any(lies_in(path, c.items[1].path) and lies_in(c.path, part) for c in facts.notes.get('catches', []))


def run_by(node, facts, seen=()):
    """The parts a call runs that gets the value of this expression: the fn it is, the one a let binds to the name, the
    defop or the methods it names, in groups (alternatives); none where the names lead in a circle (E-KAUSAL-01)."""
    if is_call(node) and node.items[0].text == 'fn':
        return [[[node.path]]]
    e = None if node.path in seen else bound_expression(node, facts)
    return ([[[] if form is None else [form.path] for form in group] for use in facts.uses if use.path == node.path for group in alternatives(use, facts)]
            + ([] if e is None else run_by(e, facts, (*seen, node.path))))


def defaults_run(call, defop):
    """The parameters of the defop whose default this call computes, for it gives them nothing."""
    return [p for word, p in param_parts(defop_parts(defop)[1])[1] if p.items[0].text not in dict(passed(call, defop))]


def computed_at(use, facts):
    """Of the defop and of each method this name leads to, also a second name, the parts that are computed where it is used, in
    groups (alternatives): a call leaves out the defaults of what it gives."""
    call = next((call for call, head in facts.notes.get('calls', []) if head is use), None)
    return [[[] if form is None else [form.path] if call is None or form.items[0].text != 'defop' else
             [e.path for e in (*form.items[BODY_FROM['defop']:], *defaults_run(call, form))] for form in group]
            for group in alternatives(uses_behind(use, facts)[-1], facts)]


def failing(facts):
    """Where a call can fail (FAIL-34): {its place: (the call, what fails in it)}. Where a hole leaves open what it runs, it
    can only if it can with each of them (FIND-17)."""
    found = {n.path: (n, f'{n.items[0].text} in Zeile {n.line}') for n in facts.notes.get('forms', [])
             if n.items[0].text == 'raise' or n.items[0].text.endswith('!')}
    heads = {u.path[:-1]: u for u in facts.notes.get('called', []) + mixes(facts)}
    calls = [n for n in [call for call, head in facts.notes.get('calls', [])] + facts.notes.get('forms', []) if n.path in heads or n.items[0].text not in KERN_FORMS]
    groups = [(call, (computed_at(heads[call.path], facts) if call.path in heads else []) + [g for a in call.items[1:] for g in run_by(a, facts)]) for call in calls]

    def why(parts):
        return next((what for q, (n, what) in found.items() for p in parts if lies_in(q, p) and not caught(q, p, facts)), None)
    more = bool(found)
    while more:
        more = False
        for call, group in groups:
            whys = [[why(parts) for parts in one] for one in group] if call.path not in found else []
            if reasons := [w[0] for w in whys if w and all(w)]:
                found[call.path], more = (call, f'{call.items[0].text}, darin {reasons[0]}'), True
    return found
```

Zwei Raster haben dieselbe Größe, wenn ihre Größen derselbe Ausdruck sind (kern 6 Nr. 4). `size_shown` folgt dafür Namen, dem Körper eines `defop`, eines `fn` oder einer Methode, dem Feld eines Records, der dasteht, dem, was ein Muster ansieht, und den Rastern, aus denen ein Raster entsteht; eine Zelle behält die Größe ihres Startwerts ([[RASTER-76]]). Derselbe Text ist nur derselbe Ausdruck, wo nichts darin von seinem Ort abhängt: Eine Zelle, `(entered?)` und eine Aufrufstelle ([[RAND-02]]) stehen darum mit ihrem Ort da und mit den Aufrufen, die dorthin führen. Was `READING` in [[INCR-09]] nennt, gibt überall dasselbe, aber im nächsten Tick vielleicht etwas anderes (`settled`). Nur das Bild einer `texture` und eines Geräts behält seine Größe, und ein Blick zurück auf eine Zahl ändert sich nach seinem ersten Tick nicht mehr; ihn sehen die Beispiele von [[RASTER-58]] nicht als Grund für einen Hinweis. Wo zwei verknüpft werden und der Text nicht zeigt, dass sie gleich groß sind, kann der Ausdruck scheitern ([[RASTER-24]]).

```python
def size_shown(node, facts, given=None, seen=(), fields=(), whole=False):
    """The size of a raster, or of a field of what stands here, as the text shows it: equal for two that are equal in every
    tick; with None where a hole stands for it or for a part of it. whole: the value itself instead, as the text shows it.
    given: what the functions around this place get here (given_to)."""
    given = given or {'known': {}}
    head, args = built_in(node, facts), getattr(node, 'items', ())[1:]

    def more(e, given=given, fields=fields, whole=whole):
        return size_shown(e, facts, given, seen + (node.path,), fields, whole)

    def value(e):
        return more(e, fields=(), whole=True)

    def shown(first, *parts):
        return first, *((f,) for f in fields), *parts

    def one_of(found, otherwise):                         # what a part of it may be is not said twice, or a chain of them never ends
        said = otherwise(*(None if isinstance(size, frozenset) else size for size in found))
        same = said if unlike(found) else functools.reduce(either, found)
        return same if same is said or all(map(no_hole, found)) else frozenset({*may_be(same), said})
    own, reading = of_their_own(facts)
    if not_chosen(node.path, facts) or whole and not_known(node.path, facts):
        return None                                       # also of an operator that is not chosen yet, the text says nothing
    if node.path in seen:
        return shown(node.path, *map(value, args))
    if node.path in own and is_name(node):                # an operator by its name
        return shown(place_in(node.path, given))
    if is_name(node) or begins_with_name(node):
        b, e = binding_at(node, facts), bound_expression(node, facts)
        fields = (*node.text.split('.')[1:], *fields)
        if b in given:
            return given[b](fields, whole)
        if e is not None:
            known = given['known']                        # what a name stands for is looked at once
            if (e.path, fields, whole) not in known:
                known[e.path, fields, whole] = more(e, fields=fields)
            return known[e.path, fields, whole]
        if b is not None and not any(b is x for form, x in facts.notes.get('defops', [])):
            what, taken = what_it_names(b, facts)
            return shown(what, value(taken))
        return shown((as_code(node),) if node.path in reading else as_code(node))
    if head in ('let', 'do'):
        return more(args[-1])
    if head in ('if', 'match'):
        found = [more(e if head == 'if' else e.items[1]) for e in args[1:]]
        patterns = [(text_of(e.items[0]),) for e in args[1:] if head == 'match']
        return one_of(found, lambda *found: (head, value(args[0]), *patterns, *found))
    behind = {text_of(k): e for k, e in zip(args, args[1:])}
    if fields and ':' + fields[0] in behind and (head == 'with' or text_of(node.items[0]) in typing(facts).facts.notes['fields']):
        return more(behind[':' + fields[0]], fields=fields[1:])
    if head == 'with' and fields:
        return more(args[0])
    if head == 'size-of' and args:
        return more(args[0], fields=(), whole=False)
    if head == 'prev' and len(args) > 1:                  # the cell keeps the size it began with (RASTER-76)
        size, b = None if whole else more(args[1]), binding_at(args[0], facts)
        met = [(x, name) for x in facts.bindings if x.index is not None and lies_in(node.path, x.place) for name in (x.name, None)] if is_blank(args[0]) else [] if b is None else [(b, text_of(args[0]))]
        cells = frozenset(cell_of(x, name, given, facts) for x, name in met) or {place_in(node.path, given)}
        cell = cells if len(cells) > 1 else next(iter(cells))      # of a hole that of each name around it, and of a field of it (FIND-17)
        return size if not whole and settled(size) else shown(cell, *map(value, args[1:]))
    if not whole:
        if head in ('generate', 'fill') and args:
            return value(args[0])
        found = [frozenset(size for part in sizes for size in may_be(part)) if sizes[1:] else sizes[0] for group in groups_run(node, facts)
                 for sizes in [[more(form.items[-1], given | given_to(node, form, given, facts, seen)) for form in group]]]
        rasters = [a for n, items in typing(facts).lifts if n.path == node.path for a in items if shows_raster(a, facts)]
        if found or rasters:
            return one_of(found, lambda *found: shown(place_in(node.path, given))) if found else more(rasters[0])
    if node.path in own:
        return shown(place_in(node.path, given))
    kept = image_kept(node, facts) if head == 'port' and not whole else None
    if kept is not None and (':init' not in behind or may_agree(more(behind[':init']), kept)):
        return kept
    sent = head == 'port' and text_of(args[0]) in written_islands(facts.top)      # an island may send another size, a device or a texture keeps its own
    stands = node.path not in reading or not whole and not sent and kept is None
    return shown(node.open if stands else (node.open,), *map(value, node.items)) if isinstance(node, Seq) else shown(
        str(number_of(node)) if is_number(node) else text_of(node))


def image_kept(read, facts):
    """The size of the picture this read of a device gives, as its declaration says it (no_image in 86-devices), as size_shown
    gives one; None where it says none."""
    first = output_of(island_heads(facts.top), *map(text_of, read.items[1:3])).get(':init')
    own = [(text_of(n),) for n in first.items[1:]] if isinstance(first, Seq) and text_of(first.items[0]) == 'Bild{leer}' else []
    return ('(', ('pixels',), *own) if own else None


def binding_at(node, facts):
    """What the name at this place means, also one a field path begins with; None for a name the language gives."""
    return next((u.binding for u in facts.uses if u.path == node.path), None)


def what_it_names(b, facts):
    """(what of it the name stands for, the expression a form other than a let takes its value from): of a match the part its
    pattern names, equal in two that look at the same; else this name of this form, of what stands behind the head."""
    around, form = node_at(facts, b.place[:-1]) if len(b.place) > 1 else None, node_at(facts, b.place)
    if built_in(around, facts) == 'match':
        return text_of(form.items[0]) + ' ' + b.name, around.items[1]
    return (b.place, b.name), (around if built_in(around, facts) == 'xfade' else form).items[1]

def place_in(path, given):
    """This place, with the places of the calls of operators that lead to it: one place in an operator gives two values at
    two calls; a fn reads where it stands (RAND-02)."""
    return (path, *(call for form, call in given.items() if isinstance(form, tuple) and lies_in(path, form)))


def of_their_own(facts):
    """(the places that need not give what the same text gives elsewhere: where state arises, what reads the contexts around
    it (ENTER-02) or the place of its call (RAND-02); those that read what may be another in the next tick (READING in
    INCR-09, count only the pictures of a folder)); of both also the calls that run one."""
    if 'of-their-own' not in facts.notes:
        nodes = [n for tree in facts.top for n in nodes_in(tree) if built_in(n, facts) in READING]
        own = state_sites(facts) | entry_sites(facts) | {n.path for n in nodes if built_in(n, facts) in RATED}
        reading = {n.path for n in nodes if built_in(n, facts) != 'count' or is_name(n.items[-1]) and not bound_here(n.items[-1], facts)}
        reading |= {u.path for u in facts.uses if u.binding is None and u.name in READ_NAMES}
        facts.notes['of-their-own'] = calls_reaching(own, facts), calls_reaching(reading, facts)
    return facts.notes['of-their-own']


def calls_reaching(places, facts):
    """These places, and each call and each bare name of an operator with one of them in its body; that of a fn stands in the
    text its name stands for."""
    while new := {path for form in functions(facts) if form.items[0].text != 'fn' and any(lies_in(p, form.path) for p in places)
                  for path in [call.path for call in calls_into(form, facts)] + named_at(form, facts)} - places:
        places = places | new
    return places


def unlike(sizes):
    """Is one of these sizes another than one of the others, whatever comes into the holes in them (FIND-17)?"""
    return any(not may_agree(a, b) for a in sizes for b in sizes)


def cell_of(b, name, given, facts):
    """The cell of this name, or of a field of it, as size_shown gives it; as one text where it looks back on a number, which stays (settled, RASTER-58)."""
    cell, back = (*place_in(b.place, given), name), let_parts(node_at(facts, b.place))[1][b.index] if bound_by_let(b, facts) else None
    return cell if back is None or isinstance(back, Seq) or is_name(back) else str(cell)


class Given(tuple):
    """What a parameter gets that only a call in a hole will show (givens), as the place of its operator and its name: any size,
    but none with this one in it, and none of what the operator itself keeps."""


def has_part(size, part):
    """Is this one size, or a part of it, the other?"""
    return size == part or isinstance(size, tuple) and any(has_part(x, part) for x in size)


def made_in(size, place):
    """Is something at this place, such as a state there, a part of this size (place_in)?"""
    return isinstance(size, tuple) and type(size) is not Given and (lies_in(size, place) if isinstance(size[0], int) else any(made_in(x, place) for x in size))


def may_be(size):
    """What this size may be: where parts of an if or a match are the same only once a hole in them is filled so, each of the two."""
    return size if isinstance(size, frozenset) else [size]


def no_hole(size):
    """Does no hole say anything of this size, as size_shown gives it?"""
    return all(map(no_hole, size)) if type(size) is tuple else size is not None and not isinstance(size, (frozenset, Given))


def may_agree(a, b):
    """Are these two sizes, as size_shown gives them, the same, or may they be once the holes are filled?"""
    if None in (a, b) or a == b:
        return True
    if frozenset in (type(a), type(b)):
        return any(may_agree(x, y) for x in may_be(a) for y in may_be(b))
    if Given in (type(a), type(b)):
        return not has_part(a, b) and not has_part(b, a) and not any(type(x) is Given and made_in(y, x[0]) for x, y in ((a, b), (b, a)))
    return isinstance(a, tuple) and isinstance(b, tuple) and len(a) == len(b) and all(map(may_agree, a, b))


def either(a, b):
    """What at least one of these two sizes says, which may be the same (may_agree)."""
    if frozenset in (type(a), type(b)):
        return frozenset(either(x, y) for x in may_be(a) for y in may_be(b) if may_agree(x, y))
    return a if b is None or a == b or type(b) is Given else b if a is None or type(a) is Given else tuple(map(either, a, b))


def settled(size):
    """Does the text alone say this size, as size_shown gives it, so that it is the same in every tick, or may it?"""
    if isinstance(size, frozenset):
        return any(map(settled, size))
    return size is None or type(size) is Given or isinstance(size, tuple) and any(isinstance(x, str) for x in may_be(size[0])) and all(map(settled, size[1:]))


def given_to(call, form, given, facts, seen=()):
    """What a call gives a defop, a fn or a method: {parameter: function(fields, whole) -> what is shown of the argument, its
    place: that of the call, 'known': what names there stand for (size_shown)}."""
    own = {} if form.items[0].text == 'fn' else {form.path: place_in(call.path, given)}
    return own | {'known': {}} | {
        b: functools.cache(lambda fields, whole, a=a: size_shown(a, facts, given, seen, fields, whole))
        for a in call.items[1:] for b in parameters_given(a.path, facts)[1] or left_parameters(a.path, facts) if b.place == form.path}


def groups_run(call, facts):
    """The bodies this call may run (forms_run), in groups (alternatives)."""
    left = [head for c, head in facts.notes.get('calls', []) if c is call and not_known(call.path, facts)]
    return alternatives(uses_behind(left[0], facts)[-1], facts) if left else [[form] for form in forms_run(call, facts)]


def givens(path, facts, seen=()):
    """What is given at this place, once for each way of calls that leads to it. Where nothing names a defop or a method yet,
    but a hole may, the text says nothing of what it gets (FIND-17)."""
    around = [form for form in functions(facts) if lies_in(path, form.path) and path != form.path and form.path not in seen]
    if not around:
        return [{'known': {}}]
    form = max(around, key=lambda f: len(f.path))
    if form.items[0].text != 'fn' and not uses_leading_to(form, facts) and called_by_holes(form, facts, seen):
        return [outer | {b: lambda *asked, b=b: Given((b.place, b.name, repr(asked))) for b in facts.bindings if b.place == form.path}
                for outer in givens(form.path, facts, seen)]
    calls = calls_into(form, facts)
    if form.items[0].text == 'fn' and any(c not in [call.path for call in calls] for c, args in calls_of_fn(form, facts) or [(None, [])]):
        calls = []                                        # it goes to a call that does not say what it gives
    return [outer | given_to(call, form, outer, facts) for call in calls for outer in givens(call.path, facts, seen + (form.path,))] or givens(form.path, facts, seen)


def loose_sizes(facts):
    """The calls that combine two rasters of which only the run says whether they have the same size (RASTER-24)."""
    return [n for n, items in typing(facts).lifts
            for rasters in [[a for a in items if shows_raster(a, facts)]] if len(rasters) > 1
            and any(unlike([size_shown(a, facts, given) for a in rasters]) for given in givens(n.path, facts))
            and not any(f.line == n.line for f in sizes_differ(facts))]
```

`lost_after` geht den Weg eines Werts, der fehlt, durch den Text: vom Ausdruck zu dem, in dem er steht, von einem Namen zu seinen Gebräuchen. Ein `prev` braucht den Wert nicht, auf den es zurückblickt ([[FAIL-07]]), und ein `catch` fängt ihn. Fehlt eine Bedingung, läuft nichts von dem, was unter ihr steht ([[FAIL-06]]). Am Ende eines `defop` hört der Weg auf, denn dort beginnt der seines Aufrufs; für zwei Raster geht er weiter (`outward`), weil deren Größen für den Aufruf nicht zählen. Mit `into` geht er auch dem Wert selbst nach: in die Parameter eines Operators und in die Namen eines Musters. Formen späterer Kapitel tragen ihren Weg in `WAYS` ein ([[40-state]]).

```python
BODY_FROM = {'do': 1, 'let': 2, 'fn': 2, 'reset-when': 2, 'every-when': 2, 'every': 2, 'for-each': 2, 'defop': 5}    # the part from which on a form holds a body
ASKING = ('if', 'when', 'match', 'xfade', 'for-each', 'reset-when', 'every-when', 'every')      # the forms that need their first part to run any other (FAIL-06)


def used_at(b, facts):
    """Where the value of a name is needed: at its uses, and for one in a fn that gets it from outside at the fn (FN-03)."""
    fns = [fn.path for fn, owner in facts.notes.get('fns', []) if not lies_in(b.place, fn.path)]
    uses = [u.path for u in facts.uses if u.binding is b and not u.in_prev]
    return [min((f for f in fns if lies_in(u, f)), key=len, default=u) for u in uses]


def way_on(q, facts, outward, into):
    """Where a value goes from this place: (the expressions that have none without it, the forms that lack a part, what
    does not run then)."""
    b = let_binding(q, facts)
    if b is not None:
        return used_at(b, facts), [], []
    up = node_at(facts, q[:-1])
    k = next(k for k, e in enumerate(up.items) if e.path == q)
    head, last = built_in(up, facts), q == up.items[-1].path
    if not_chosen(up.path, facts):
        return [], [], []                                 # what comes there may need no value from it (FIND-17)
    found = next((way for way in (find(up, k, facts) for find in WAYS) if way is not None), None)
    if found is not None:
        return found
    if head in ASKING and k == 1:
        rest = [e.path for e in up.items[2:]]
        bound = [b for b in facts.bindings if b.place == up.path or head in ('match', 'xfade') and b.place in rest] if into else []
        return [up.path] + [u for b in bound for u in used_at(b, facts)], [up.path], rest
    if head in ('catch', 'defisland') or head in BODY_FROM and not last:
        return [], [], []
    if head == 'prev':
        return [up.path] if k > 1 else [], [], []
    if head == 'xfade' and any(q == pair.path for pair in xfade_parts(up)[2]):
        return [up.path], [], []
    if head == 'fn':
        calls, elsewhere = goes_to(up, facts)
        return [c for c, args in calls] + [e[:-1] for e in elsewhere if outward], [], []
    if any(up is form for form in operators_written(facts)):
        return [call.path for call in calls_into(up, facts) if outward and last], [], []
    if up.path in effect_places(facts):
        return [], [up.path], []
    call, given = parameters_given(q, facts)
    sizes = [a.path for n, items in typing(facts).lifts for a in items if shows_raster(a, facts)]
    if call is not None and all(b.name == '_' for b in given) and q not in sizes:
        return [], [], []                                 # a parameter _ needs no value, only the raster a call gets its size from (FAIL-02)
    return [u for b in given for u in used_at(b, facts)] if into and given else [up.path], [up.path], []


def lost_after(place, facts, outward, into):
    """All a value that lacks at this place leads to, in the three parts of way_on."""
    values, forms, idle = [place], [], []
    for q in values:                                      # it grows
        if len(q) > 1:
            more, lacking, still = way_on(q, facts, outward, into)
            values += [m for m in dict.fromkeys(more) if m not in values]
            forms, idle = forms + lacking, idle + still
    return values, forms, idle
```

Was dann stehen bleibt oder nicht geschieht, nennt `STAYS` ([[40-state]]): eine Zelle, der ein neuer Wert fehlt ([[FAIL-07]]), der Zustand in einem Aufruf, der nicht läuft ([[FAIL-03]]), eine Wirkung ([[EFFECT-12]]) und ein Port ([[FAIL-08]]).

```python
def cells_kept(facts):
    out = []
    for p in facts.notes.get('prevs', []):
        b = binding_at(p.of, facts)
        if is_blank(p.of):
            continue                                      # over a hole there is none (HOLE-04)
        if p.target is None and b is None:
            out.append(Stays(p.of.path, f'die Zelle des {p.head} in Zeile {p.line}', 'cell'))
        elif b is not None and built_in(form := tree_at(facts, b.place), facts) not in ('defop', 'defisland'):     # what an input reads comes from elsewhere
            pairs = built_in(form, facts) in ('let', 'for-each')
            source = b.place + (1, 2 * b.index + 1) if pairs else b.place[:-1] + (1,)      # of a branch what its match looks at
            hidden = b.name.partition(' von ')[2]
            out.append(Stays(source, f'die Zelle eines {hidden}' if hidden else f'die Zelle {b.name}', 'cell'))
    out += [Stays(w.items[-1].path, f'was das every-when in Zeile {w.line} hält', 'cell') for w in facts.notes.get('every-whens', [])]
    out += [Stays(n.path, f'der Zustand von {n.items[0].text} in Zeile {n.line}', 'cell', True) for n, what in library_cells(facts)]
    return out + [Stays(call.path, f'der Zustand in {callee.items[1].text}', 'cell', True) for call, callee in operator_calls(facts)
                  if way_to_cell(callee, facts) is not None]


def effects_kept(facts):
    own, out = [n for n, head in facts.notes.get('own-sends', [])], []
    for n in facts.notes.get('effects', []):
        head = n.items[0].text
        target = text_of(n.items[3 if head == 'send' else 1])
        out.append(Stays(n.path, f'der Port {target}' if any(n is s for s in own) else f'der Ausgang {target}' if head == 'output'
                        else f'die Wirkung an {target}', 'events' if to_events(n, facts) else 'effect', True))
    out += [Stays(call.path, f'die Wirkung in {callee.items[1].text}', 'effect', True) for call, callee in operator_calls(facts)
            if in_body(callee, effect_places(facts), facts)]
    ports = [e for node in facts.notes.get('islands', []) for side in (':in', ':out') for e in entries(island_head(node), side)] + list(heads_in(facts).outside.values())
    out += [Stays(e.node.path, f'der Port {e.name.text}' if is_name(e.name) else f'der Ausgang {text_of(e.node.items[1])}', 'effect') for e in ports]    # the content of a File has no name
    return out + [Stays(tree.path, f'der Ausgang {text_of(tree.items[1])}', 'effect') for tree in facts.notes.get('stored', [])]


def to_events(node, facts):
    """Is this a send to a port for events?"""
    entry = next((own_output(head, node.items[3].text) for n, head in facts.notes.get('own-sends', []) if n is node), None)
    return entry is not None and is_events(entry)


STAYS.extend([cells_kept, effects_kept])


def kept_after(place, facts, resting, outward, into):
    """What stays as it was where the value at this place lacks, in the order of the text; without resting only what the
    value itself would go to, not what does not run without it."""
    values, forms, idle = lost_after(place, facts, outward, into)
    return sorted({k for find in STAYS for k in find(facts) if k.path in (forms if k.of_form else values)
                   or resting and any(lies_in(k.path, i) for i in idle)}, key=lambda k: (k.path, k.name))
```

![[FAIL-34]]

![[FAIL-43]]

![[FAIL-35]]

![[FAIL-36]]

## Hinweise

`check` weist auf fünf Stellen hin, an denen ein fehlender Wert leicht etwas anderes tut als gedacht. Ein Hinweis ist kein Fehler; das Programm läuft.

![[FAIL-37]]

![[FAIL-38]]

![[FAIL-39]]

![[FAIL-40]]

![[FAIL-41]]

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert (`{}` steht für einen Ausdruck). Ein Loch, ein `raise`, ein `catch` und die beiden `try` stehen damit in jedem kleinen Programm an jeder Stelle, auch in den Hüllen der Gesetze in [[80-guarantees]]. Der Treiber rechnet mit einer kleineren Grenze der Rekursion als [[PURE-59]], fünf Aufrufen statt tausend: Ein kleines Programm erreicht sie nur, wenn sich ein Operator ohne Ende selbst aufruft, und dann bei fünf wie bei tausend.

```small 4
_
(raise "x")
(catch {})
(try {} :else {})
(try {} :hold {})
```
