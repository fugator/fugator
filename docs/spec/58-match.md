---
type: chapter
title: "match"
status: draft
date: 2026-12-10
needs:
  - "[[56-records]]"
---
# `match`

kern 2 Nr. 5 gibt die Schreibweise: `(match wert ((Show l) ausdruck) (_ ausdruck))`; Zweige sind Paare aus einem Muster und einem Ausdruck (W10). Was ein Muster ist, welcher Zweig gilt und was mit einem Fall geschieht, für den kein Zweig da ist, sagen die Regeln dieses Kapitels; die Sätze stehen in [[ADR-0036]] und [[ADR-0063]]. Wie die Zweige ihren Typ bekommen, sagt [[TYPE-04]].

## Die Schreibweise

Ein `match` hat seinen Wert und dann mindestens einen Zweig, jeder ein Paar aus Muster und Ausdruck; anders geschrieben meldet der Prüfer `E-FORM-03` ([[MATCH-09]]). Ein Muster bindet jedes Wort, das kein Fall ist, an der Stelle seines Zweigs ([[MATCH-02]]); der Prüfer schreibt die Literale auf, die als Muster stehen ([[MATCH-01]]), und die Namen, die ein Muster zweimal bindet ([[MATCH-10]]).

```python
def match_parts(node):
    """(the value, the branches) of a match, each branch (pattern, expression); None if it is not written as
    (match wert (muster ausdruck) …) with at least one branch (Z1.5)."""
    if len(node.items) < 3 or not all(isinstance(b, Seq) and b.open == '(' and len(b.items) == 2 for b in node.items[2:]):
        return None
    return node.items[1], [(b.items[0], b.items[1]) for b in node.items[2:]]


def branch_place(node, k):
    """The place of the k-th branch of a match: its pattern defines its names there (PREV-02)."""
    return node.items[2:][k].path


def pattern_names(pattern):
    """The names a pattern binds, in their order: every word but _, and in a case every word after its name (MATCH-02)."""
    if is_name(pattern):
        return [pattern]
    if is_call(pattern):
        return [n for p in pattern.items[1:] for n in pattern_names(p)]
    return []


def literals_in(pattern):
    """What stands in a pattern and is no case, no name and no _: a number, a Bool, a string or a keyword (MATCH-01)."""
    if is_call(pattern):
        return [l for p in pattern.items[1:] for l in literals_in(p)]
    return [] if is_name(pattern) or is_blank(pattern) else [pattern]


def note_literals(pattern, facts):
    """Note what stands in a pattern and is none (MATCH-01); a leaf in it may be a finding of its own (READ-20)."""
    facts.note('pattern-literals', literals_in(pattern))
    for leaf in leaves_in(pattern):
        if not (is_name(leaf) or is_blank(leaf) or is_field_path(leaf)):
            scan(leaf, (), None, facts)


def leaves_in(pattern):
    return [pattern] if isinstance(pattern, Atom) else [leaf for item in pattern.items for leaf in leaves_in(item)]


def note_twice(names, facts):
    """Note each name that stands in its pattern before: E-NAME-02 at each (MATCH-10)."""
    for i, n in enumerate(names):
        if any(as_code(o) == as_code(n) for o in names[:i]):
            facts.note('pattern-twice', n)


@scanner('match')
def scan_match(node, scope, owner, facts):
    parts = match_parts(node)
    if parts is None:
        facts.malformed.append((node.line, 'match ist nicht als (match wert (muster ausdruck) …) geschrieben'))
        return apart(node, (), scope, owner, facts)
    value, branches = parts
    scan(value, scope, owner, facts)
    facts.note('matches', node)
    for k, (pattern, expression) in enumerate(branches):
        place = branch_place(node, k)
        names = pattern_names(pattern)
        frame = Frame([bound_as(n, place, i) for i, n in enumerate(names)], len(names))
        facts.bindings.extend(frame.bindings)
        note_literals(pattern, facts)
        note_twice(names, facts)
        scan(expression, scope + (frame,), owner, facts)
```

![[MATCH-09]]

## Muster

Der Wert hat den Typ der Fälle in den Mustern. Ein Fall eines anderen Typs und ein Payload mit einer anderen Zahl von Teilen sind `E-MUSTER-02` ([[MATCH-04]], [[ENUM-05]]); ein einzelnes Wort, das wie ein Fall des Typs heißt, ist `E-MUSTER-03` ([[MATCH-05]]). `Some` und `None` sind die Fälle von `Option` ([[LIB-44]]), `Ok` und `Err` die von `Result` ([[88-failure]]). Ein anderer Fall, den das Programm nicht definiert, gehört zur Bibliothek (Z1.4), und dort hält der Prüfer an, denn welche Fälle die Bibliothek hat, weiß das Modell nicht; heißt ein Record oder ein Enum des Programms so, ist es keiner ([[MATCH-12]]). Die Zweige bekommen ihren Typ zusammen ([[TYPE-04]]). Fehlt einem `match` ein Zweig für einen Fall, ist es unfertig ([[MATCH-06]]). Ein Record im Muster:

```fuga finding=E-MUSTER-02@3
(defrecord Dot (x Float))
(let [d (Dot :x 0.5)]
  (match d ((Dot x) x) (_ 0.0)))
```

Was ein Name im Payload eines solchen Falls bekommt, kennt der Prüfer nicht; es gilt ihm wie ein Loch ([[TYPE-35]]):

```fuga clean open=library
(match (no-such-op 1)
  ((Mitte v) (+ v 0.5))
  (_ 0))
```

```fuga finding=E-TYP-09@2 open=library
(match (no-such-op 1)
  ((Mitte v) (+ v true))
  (_ 0))
```

Was im Payload eines solchen Falls steht, liest der Prüfer dennoch als Muster: Hier hat `Punkt` keinen Payload (`E-MUSTER-02`, [[MATCH-04]]), und das Modell hält zugleich am Fall `Mitte` an:

```fuga finding=E-MUSTER-02@3 open=library
(defenum Form (Punkt))
(match (no-such-op 1)
  ((Mitte (Punkt x)) 1)
  (_ 0))
```

Im Payload von `Some` hat der Name den Typ, den der Wert hineingab:

```fuga finding=E-TYP-09@2
(match (Some 1)
  ((Some v) (+ v true))
  (_ 0))
```

Ein Literal im Payload ist ein Literal im Muster ([[MATCH-01]]), auch an der ersten Stelle:

```fuga finding=E-MUSTER-01@3
(defenum Form (Kreis (r Float)) (Punkt))
(match (Kreis 2.0)
  ((Kreis 1.0) 1)
  (_ 0))
```

```python
@typer('match')
def type_match(node, t):
    """The value has the type of the cases in its patterns (MATCH-04), a value on the GPU that of its texel (GPU-79); on
    the top level GPU-30 names it. The branches get their type together, the one the match has (TYPE-04); a branch that
    is missing is a hole (MATCH-06)."""
    value, branches = match_parts(node)
    got, given = texel_view(type_of(value, t), t), []
    for k, (pattern, expression) in enumerate(branches):
        place = branch_place(node, k)
        names = iter(range(len(pattern_names(pattern))))
        pattern_type(pattern, got, place, names, t)
        given.append((type_of(expression, t), expression))
    t.known(got, lambda: covered(node, got, t))
    return no_function(t.together(given, 'die Zweige des match'), node, t)


def pattern_type(pattern, got, place, names, t):
    """A case belongs to the type of the value, with a pattern for each part of its payload (MATCH-04): otherwise
    E-MUSTER-02; a word that is a case of that type is E-MUSTER-03 (MATCH-05); a name gets the type at its place."""
    if is_name(pattern):
        b = t.binding(place, next(names))
        t.own[b] = got

        def check():
            whole = off_gpu(got, t)
            if pattern.text in map(written_name, cases_of(whole, t) or ()):     # it binds the word as it is written (chapter 70)
                t.report('E-MUSTER-03', pattern.line, f'{pattern.text} ist ein Fall von {show_type(whole)}: ({pattern.text})')
        t.known(got, check)
    elif is_call(pattern):
        case = pattern.items[0].text
        enum = defined_in(t.facts).cases.get(case)
        if enum is None and case in LIBRARY_CASES:
            whole, payload = LIBRARY_CASES[case](pattern, t)  # a case of an enum the library gives (chapter 73)
        elif enum is None:
            kinds = {kind for n, kind, *_ in type_names_of(t.facts) if n.text == case}
            if is_field_path(pattern.items[0]) or kinds and 'case' not in kinds:
                t.report('E-MUSTER-02', pattern.line, f'{case} ist kein Fall')    # MATCH-12
            elif not kinds:                               # a case of the library the model does not know (Ok, Err, Z1.4), or none
                leave_open(t.facts, 'library', f'der Fall {case} in Zeile {pattern.line}')
            for p in pattern.items[1:]:                   # which of two cases of the name it is shows only the repair (TYPE-33)
                pattern_type(p, ANY if 'case' in kinds else t.hole(p), place, names, t)
            return
        else:
            whole, payload = Con(enum), t.facts.notes['payloads'][enum][case]
        if not t.expect(got, whole, pattern, f'der Fall {case}', 'E-MUSTER-02'):
            payload = [ANY] * len(payload)
        if len(pattern.items) - 1 != len(payload):
            t.report('E-MUSTER-02', pattern.line, f'{case} hat {len(payload)} Teile im Payload')
            payload = [ANY] * len(pattern.items)          # zip takes as many as the pattern has parts
        for p, typ in zip(pattern.items[1:], payload):
            pattern_type(p, typ, place, names, t)


LIBRARY_CASES = {}        # case -> function(pattern, typing) giving (the type of its enum, the types of its payload) for a case of an enum the library gives (chapter 73)
CASES = []                # functions(type, typing) -> {case: the types of its payload} for an enum the library gives, None for another type (chapter 73)


def cases_of(typ, t):
    """The cases of an enum and the types of their payloads; None for a type that is no enum."""
    if is_enum(typ, t):
        return t.facts.notes['payloads'][typ.name]
    return next((found for found in (f(typ, t) for f in CASES) if found is not None), None)


def covered(node, got, t):
    """Does a branch fit every value of the type? Where one is missing, the match has a hole (MATCH-06), and the
    model stops there."""
    whole = seen(got, t)
    if whole != ANY:
        lacks_cases(node, uncovered([[p] for p, e in match_parts(node)[1]], [whole], t), t.facts)


def lacks_cases(node, rows, facts):
    """The cases a match or an xfade has no branch for, as patterns, are noted; where one of them comes, there is a hole."""
    if rows:
        facts.notes.setdefault('missing-cases', {})[node.path] = node, [row[0] for row in rows]


def uncovered(rows, types, t, empty=()):
    """The values of these types that no row of patterns covers, column by column, as patterns; none where the rows cover
    all. A column of names and _ covers every value of its type; without rows, an enum met again on the way down has a
    value no row covers."""
    if not types:
        return [] if rows else [[]]
    first, out = off_gpu(types[0], t), []
    wild = [row for row in rows if not is_call(row[0])]  # a name or _ first: it covers each part of each case too
    cases = cases_of(first, t)
    if cases is None or (rows and len(wild) == len(rows)):
        return [['_'] + row for row in uncovered([row[1:] for row in wild], types[1:], t, empty)]
    if not rows and first.name in empty:
        return [['_'] * len(types)]                       # an enum that holds itself (TYPE-11)
    for case, payload in cases.items():
        n = len(payload)
        rows_here = [list(row[0].items[1:]) + row[1:] for row in rows if is_call(row[0]) and row[0].items[0].text == case
                     and len(row[0].items) - 1 == n]
        rows_here += [[row[0]] * n + row[1:] for row in wild]
        out += [[f"({' '.join([written_name(case)] + row[:n])})"] + row[n:]
                for row in uncovered(rows_here, list(payload) + types[1:], t, empty + (first.name,))]
    return [['_'] * len(types)] if out and not rows else out
```

Steht ein Fall im Payload eines Falls, fragt der Prüfer Teil für Teil, ob jede Verbindung von Fällen einen Zweig hat; ein Name und `_` decken jeden Fall. Hier hat jede einen, und der Wert ist 1:

```fuga clean value=1
(defenum Farbe (Rot) (Gruen))
(defenum Ding (Ball Farbe Farbe) (Leer))
(match (Ball (Rot) (Gruen))
  ((Ball (Rot) x) 1)
  ((Ball (Gruen) (Rot)) 2)
  ((Ball _ (Gruen)) 3)
  ((Leer) 0))
```

Fehlt `(Ball (Gruen) (Gruen))`, fehlt ein Zweig ([[MATCH-06]]):

```fuga clean value=1 unfinished=3
(defenum Farbe (Rot) (Gruen))
(defenum Ding (Ball Farbe Farbe) (Leer))
(match (Ball (Rot) (Gruen))
  ((Ball (Rot) x) 1)
  ((Ball (Gruen) (Rot)) 2)
  ((Leer) 0))
```

Ebenso, wo der erste Teil nur Namen hat und dem zweiten ein Fall fehlt:

```fuga clean value=1 unfinished=3
(defenum Farbe (Rot) (Gruen))
(defenum Ding (Ball Farbe Farbe) (Leer))
(match (Ball (Rot) (Rot))
  ((Ball x (Rot)) 1)
  ((Leer) 0))
```

![[MATCH-01]]

![[MATCH-02]]

![[MATCH-03]]

![[MATCH-04]]

![[MATCH-12]]

![[MATCH-05]]

![[MATCH-10]]

## Auswahl mit Blende

![[MATCH-11]]

## Fehlende Fälle

![[MATCH-06]]

![[MATCH-07]]

![[MATCH-08]]

Ein Enum, das sich selbst enthält, ist schon ein Fehler ([[TYPE-11]]); fehlt seinem `match` ein Fall, führt `check` es dennoch als unfertig. Hier fehlt `(A (A x))`:

```fuga finding=E-TYP-15@1 unfinished=2
(defenum T (A T) (B))
(defop f [(x T)] -> Int (match x ((A (B)) 2) ((B) 0)))
(f (B))
```

Trifft der Prüfer dabei ohne Zweig wieder auf das Enum, fehlt ein Zweig, auch wo jeder Fall es selbst hält:

```fuga finding=E-TYP-15@1 unfinished=2
(defenum T (A T) (C T))
(defop f [(x T)] -> Int (match x ((A y) 1)))
1
```

Ein Fall, dessen Payload keinen Wert haben kann, braucht keinen Zweig, denn kein Wert trifft ihn ([[MATCH-07]]):

```fuga clean value=0
(defenum Nie)
(defenum T (A Nie) (B))
(defop f [(x T)] -> Int (match x ((B) 0)))
(f (B))
```

## Welcher Zweig gilt

Der erste Zweig, dessen Muster zum Wert passt, gibt den Wert des `match` ([[MATCH-03]]); seine Namen haben dort die Werte, die das Muster aus dem Wert nimmt.

Bevor der Zweig läuft, sagt das `match` jeder Funktion in `BRANCHING` ([[35-if]]), welcher es ist, wie ein `if`. So bekommt jeder Zweig sein Bit für `(entered?)` ([[ENTER-04]], [[ENTER-16]]).

Ein Name im Muster ist dort definiert, im Zweig; ein `prev` auf ihn liest, was er hatte, als der Zweig zuletzt lief ([[PREV-01]], [[PREV-02]]), auch wenn das `prev` selbst damals nicht gerechnet wurde:

```fuga clean value=1,1,3
(defenum Mag (Ja Int) (Nein))
(let [c (+ (prev c 0) 1)]
  (match (Ja c)
    ((Ja n) (if (= n 2) (prev n 0) n))
    (_ 0)))
```

```python
def matched(pattern, value):
    """The values a pattern binds, in the order of its names, if the value fits it; None if not."""
    if is_blank(pattern):
        return []
    if is_name(pattern):
        return [value]
    if pattern.items[0].text != value.name:
        return None
    out = []
    for p, v in zip(pattern.items[1:], value.payload):
        got = matched(p, v)
        if got is None:
            return None
        out += got
    return out


@form('match')
def eval_match(node, env, run):
    """The first branch whose pattern fits the value gives the value of the match (MATCH-03)."""
    value, branches = match_parts(node)
    v = evaluate(value, env, run)
    fitting = [(k, matched(pattern, v)) for k, (pattern, expression) in enumerate(branches)]
    k, got = next(((k, got) for k, got in fitting if got is not None), (None, None))
    for note in BRANCHING:
        note(node, None if k is None else node.items[2:][k], run)     # the branch is the pair of pattern and expression (ENTER-16)
    if k is None:                                         # the branch that is missing is a hole (MATCH-06)
        raise Missing(HOLE)
    pattern, expression = branches[k]
    inner = Env(dict(env.values), dict(env.places))
    place = branch_place(node, k)
    for name, w in zip(pattern_names(pattern), got):
        inner.places[name.text] = place                  # a prev on the name reads its cell in this branch (PREV-02)
        inner.values[name.text] = kept_in((place, name.text), w, run)
    return evaluate(expression, inner, run)
```

## Die Stelle eines Zweigs

![[NR-40]]

## Zweige für `(entered?)`

Ein Zweig von `match` ist ein Kontext wie ein Zweig von `if` (kern 4.4 Nr. 1, [[ENTER-02]]); derselbe Zweig mit anderem Payload ist kein Eintritt ([[ENTER-16]]). Dem Prüfer sagt das `match` deshalb, dass jeder seiner Zweige ein Zweig ist (`BRANCHES` in [[ENTER-09]]): Ein `(entered?)` in einem Zweig eines `match` im Startwert ist `E-REIN-05`, und der Hinweis aus [[FN-18]] gilt an einem Zweig von `match` wie an einem von `if`. Der Wert, auf den das `match` blickt, ist kein Zweig.

```python
def match_branches(node, k, facts):
    """Is item k of this call a branch of a match the scanner read? Each item after the value is one (MATCH-09)."""
    return k >= 2 and any(n is node for n in facts.notes.get('matches', []))


BRANCHES.append(match_branches)
```

Der `fn` liest das Bit der obersten Ebene, wo er steht, aufgerufen wird er im Zweig `(A)`; den Hinweis gibt `check` am Aufruf in Zeile 3:

```fuga finding=W-HINWEIS-03@3 value=true,false,false
(defenum Phase (A) (B))
(let [f (fn [] (entered?))]
  (match (A) ((A) (f)) ((B) false)))
```

Steht der Aufruf im Wert, auf den das `match` blickt, gibt es keinen Hinweis:

```fuga clean value=1,2,2
(defenum Phase (A) (B))
(let [f (fn [] (entered?))]
  (match (if (f) (A) (B)) ((A) 1) ((B) 2)))
```
