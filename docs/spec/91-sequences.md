---
type: chapter
title: "Abläufe"
status: draft
date: 2026-12-22
needs:
  - "[[00-foundations]]"
  - "[[10-reading]]"
  - "[[20-expressions]]"
  - "[[30-names]]"
  - "[[40-state]]"
  - "[[44-every-when]]"
  - "[[46-entered]]"
  - "[[48-for-each]]"
  - "[[52-defop]]"
  - "[[53-purity]]"
  - "[[54-types]]"
  - "[[56-records]]"
  - "[[58-match]]"
  - "[[60-islands]]"
  - "[[61-ports]]"
  - "[[65-stored]]"
  - "[[66-gpu]]"
  - "[[69-swap]]"
  - "[[70-modules]]"
  - "[[71-incremental]]"
  - "[[73-library]]"
  - "[[74-time]]"
---
# Abläufe

Ein Ablauf ist „tu das, warte, tu das“: Licht an, zwei Sekunden warten, Tür auf. Das Kapitel bringt die Regeln des Pakets Abläufe ([[ADR-0134]]) und mit ihnen die Form `sequence`; `kern.md` 10.3 führte das Thema als offene Gruppe NI. Ein Ablauf darf auch einen Wert haben. Dann sagt er, was gerade gilt, und der Rest des Programms leitet Licht und Bild daraus ab, mit den Formen, die es gibt; hier geht das Licht, während der Film läuft, in drei Bildern aus und danach wieder an:

```fuga clean value=1.0,1.0,1.0,0.6666666865348816,0.3333333432674408,0.0,0.0,0.3333333432674408,0.6666666865348816,1.0
(defenum Phase (Bereit) (Film))
(let [phase (sequence
              (repeat
                (stay (Bereit) :for 0.03333)
                (stay (Film) :for 0.0666)))]
  (xfade phase :time 0.05
    ((Bereit) 1.0)
    ((Film) 0.0)))
```

Die Schritte eines Ablaufs und ihre Schreibweise; `:step name` darf an jedem Warteschritt stehen:

| Schritt | was er tut | Regeln |
| --- | --- | --- |
| eine Handlung, etwa `(send 1.0 -> tuer)` | geschieht einmal, ohne Zeit | [[STEP-06]] |
| `(wait t)` | wartet t Sekunden | [[STEP-09]] |
| `(wait-for c)`, `(wait-for c :timeout t)` | wartet auf `c`, höchstens t Sekunden | [[STEP-12]], [[STEP-13]] |
| `(stay k)`, `(stay k :for t)`, `(stay k :until c)`, `(stay k :for t :until c)`, `(stay k :until c :timeout t)` | wartet ebenso; so lange ist `k` der Wert des Ablaufs | [[STEP-15]], [[STEP-16]] |
| `(repeat s …)`, `(repeat :times n s …)` | wiederholt seine Schritte | [[STEP-24]] |
| `(together a b …)` | lässt seine Teile zugleich laufen | [[STEP-26]] |
| `let`, `do`, `if`, `when`, `match` | wie sonst; in ihnen dürfen Schritte stehen | [[STEP-05]] |

`wait`, `wait-for` und `stay` heißen zusammen Warteschritte.

## Die Form und die Schreibweise der Schritte

![[STEP-01]]

![[STEP-02]]

![[STEP-49]]

![[STEP-39]]

Der Prüfer liest die Ausdrücke in einem Schritt wie an jeder anderen Stelle und merkt sich den Schritt. Ob er dort stehen darf, fragt [[STEP-03]] am Ende, wenn er das ganze Programm kennt.

```python
STEP_WORDS = {'wait': (':step',), 'wait-for': (':timeout', ':step'), 'stay': (':for', ':until', ':timeout', ':step')}    # each waiting step and the words behind its first expression


def waiting_parts(node):
    """The expression behind the head of a waiting step and its options by keyword; None where it is not written as
    (wait t), (wait-for c :timeout t), (stay k :for t :until c) or (stay k :until c :timeout t), each also with :step name."""
    words, values = node.items[2::2], node.items[3::2]
    options = {w.text: v for w, v in zip(words, values) if is_keyword(w) and w.text in STEP_WORDS[node.items[0].text]}
    if (len(node.items) < 2 or not len(words) == len(values) == len(options) or ':step' in options and not is_name(options[':step'])
            or node.items[0].text == 'stay' and ':timeout' in options and (':until' not in options or ':for' in options)):
        return None
    return node.items[1], options


def repeat_parts(node):
    """The expression behind :times, or None, and the steps of a repeat; None where it is not written as (repeat :times n s …)."""
    times, steps = None, node.items[1:]
    if steps and is_keyword(steps[0]):
        if steps[0].text != ':times' or len(steps) < 2:
            return None
        times, steps = steps[1], steps[2:]
    return (times, steps) if steps else None


def expressions_of(node):
    """The expressions of a waiting step: the first and those behind its words, but not the name behind :step."""
    first, options = waiting_parts(node)
    return [first] + [e for word, e in options.items() if word != ':step']


def malformed_step(node, facts):
    facts.malformed.append((node.line, f'{node.items[0].text} ist nicht so geschrieben, wie ein Ablauf es kennt'))


@scanner('wait')
@scanner('wait-for')
@scanner('stay')
def scan_waiting(node, scope, owner, facts):
    if waiting_parts(node) is None:
        malformed_step(node, facts)
        return
    facts.note('waiting-steps', node)
    for e in expressions_of(node):
        scan(e, scope, owner, facts)


@scanner('repeat')
@scanner('together')
def scan_group(node, scope, owner, facts):
    head = node.items[0].text
    if head == 'repeat' and repeat_parts(node) is None or len(node.items) < 2:
        malformed_step(node, facts)
        return
    facts.note(head, node)
    times, steps = repeat_parts(node) if head == 'repeat' else (None, node.items[1:])
    for e in ([] if times is None else [times]) + list(steps):
        scan(e, scope, owner, facts)


@form('wait')
@form('wait-for')
@form('stay')
@form('repeat')
@form('together')
def eval_step_elsewhere(node, env, run):
    raise AssertionError(f'{node.items[0].text} has no value of its own; the checker reports it outside a sequence (STEP-03)')


KERN_FORMS.extend([*STEP_WORDS, 'repeat', 'together'])    # they stand in no chain of |> (DEFOP-32)
```

![[STEP-33]]

## Durch den Ablauf gehen

`ways` nennt zu einer Form, was der Ablauf an ihr rechnet und welche Wege von ihr weiterführen; `role` sagt, was ein Schritt für seinen Ablauf ist, und `steps_in` zählt die Schritte in der Folge des Textes auf. Ein Schritt, der als Kette aus `|>` dasteht, ist der Aufruf, für den sie steht ([[REWRITE-02]]). Dass ein Ablauf Zustand ist, sagt dem Prüfer der Eintrag in `CELLS`.

```python
def noted(node, key, facts):
    """Did the scanner note this node under the key?"""
    return any(n is node for n in facts.notes.get(key, []))


def written_out(step, facts):
    """A step that is a chain of |> as the call it stands for (REWRITE-02)."""
    return next((whole for node, whole in facts.notes.get('pipes', []) if node is step), step)


def written_at(node, facts):
    """Where a step stands: of the call a chain of |> stands for, the place of the chain."""
    return next((step.path for step, whole in facts.notes.get('pipes', []) if whole is node), node.path)


def ways(node, facts):
    """What a sequence asks when it comes to this form, and the ways on from there, each as its steps: a let, a do and
    a repeat have one, an if, a when and a match as many as they have branches. None for any other node."""
    head = head_of(node) if noted(node, 'forms', facts) else None
    if head == 'let' and let_parts(node):
        return let_parts(node)[1], (let_parts(node)[2],)
    if head == 'do' and len(node.items) > 1:
        return (), (node.items[1:],)
    if head == 'if' and len(node.items) == 4:
        return node.items[1:2], (node.items[2:3], node.items[3:])
    if head == 'when' and len(node.items) == 3:
        return node.items[1:2], (node.items[2:], ())
    if head == 'match' and match_parts(node):
        return node.items[1:2], tuple((e,) for pattern, e in match_parts(node)[1])
    if head == 'repeat' and repeat_parts(node):
        times, steps = repeat_parts(node)
        return () if times is None else (times,), (steps,)
    return None


def role(step, facts):
    """What a step is for its sequence: 'waits' for a waiting step, 'together', the head of a form it goes through step
    by step (STEP-05), 'lasts' (STEP-27), None for an action (STEP-06)."""
    if noted(step, 'waiting-steps', facts):
        return 'waits'
    if noted(step, 'together', facts):
        return 'together'
    asked, on = ways(step, facts) or ((), ())
    if noted(step, 'repeat', facts) or any(noted(a, 'waiting-steps', facts) for a in asked) or any(
            role(written_out(s, facts), facts) for way in on for s in way):
        return head_of(step)
    return 'lasts' if lasting(step, facts) else None


def steps_in(steps, facts):
    """(role, node) of each of these steps and of those in them, in the order of the text; also ('asked', node) of what
    the sequence asks when it comes to a form it goes through, 'waits' where that is a waiting step."""
    for step in steps:
        node = written_out(step, facts)
        what = role(node, facts)
        yield what, node
        asked, on = ((), (node.items[1:],)) if what == 'together' else ways(node, facts) if what not in ('waits', 'lasts', None) else ((), ())
        for a in asked:
            yield 'waits' if noted(a, 'waiting-steps', facts) and what != 'repeat' else 'asked', written_out(a, facts)
        for way in on:
            yield from steps_in(way, facts)


def sequences(facts):
    """Each sequence with its steps (steps_in)."""
    if 'steps-of-sequences' not in facts.notes:
        facts.notes['steps-of-sequences'] = [(s, list(steps_in(s.items[1:], facts))) for s in facts.notes.get('sequences', [])]
    return facts.notes['steps-of-sequences']


CELLS.append(lambda facts: [(node, 'die Stelle eines Ablaufs') for node in facts.notes.get('sequences', [])])    # STEP-04
```

![[STEP-03]]

![[STEP-04]]

Das Modell geht durch den Ablauf, so wie er dasteht. Es merkt sich nur, in welchen Schritten er steht, je mit der Zeit seit ihrem Beginn, dazu die Namen, die er hält, und die Runden, die einem `repeat :times` noch bleiben. `through` geht an den Schritten entlang: Im ersten Tick kommt der Ablauf beim ersten an; sonst sucht es den, in dem er steht, und geht von dort weiter. Endet ein Schritt, gibt er einen `Past` zurück, mit der Zeit, die seit seinem Ende bis zu diesem Tick verging ([[STEP-10]]), und seiner Antwort; bleibt der Ablauf in ihm stehen, ein `Stands` mit dem Wert, den der Schritt ihm gibt.

```python
PLACE = '(sequence)'      # the cell of a sequence that has begun: RUNNING_ON, and once it has ended how long that was before its tick
RUNNING_ON = 'läuft'
STANDS = '(stands)'       # the cell of a step a sequence stands in: the time since the step began
LEFT = '(left)'           # the cell of a repeat with :times: how many rounds come after this one
LATEST = '(latest)'       # the cell of a together: how long ago the last of the parts that have ended did
FROM = '(from)'           # what a step that lasts tells its sequence in the tick in which it begins: how long before the tick (STEP-28)


@dataclass(frozen=True)
class Past:
    """A step has ended: how long before the tick, in units of show time (STEP-10), and its answer."""
    ago: int
    answer: object = UNIT


@dataclass(frozen=True)
class Stands:
    """The sequence stands in a step: the value the step gives it in this tick."""
    value: object = UNIT


@functools.lru_cache(maxsize=32)
def roles(trees):
    """For the run: ('role', the place of a step) -> its role, and for one that lasts the place of its sequence."""
    if not any(is_call(n) and n.items[0].text == 'sequence' for tree in trees for n in nodes_in(tree)):
        return {}
    facts = facts_of(trees)
    return {('role', written_at(node, facts)): (what, lasting(node, facts) if what == 'lasts' else None)
            for s, steps in sequences(facts) for what, node in steps}


TYPED.append(roles)


@form('sequence')
def eval_sequence(node, env, run):
    cell = (node.path, PLACE)
    before = run.cells.get(cell)
    if before not in (None, RUNNING_ON):                  # STEP-19
        return UNIT
    end = through(node.items[1:], run.fresh.pop((node.path, FROM), 0) if before is None else None, env, run)
    run.fresh[cell] = end.ago if isinstance(end, Past) else RUNNING_ON
    return UNIT if isinstance(end, Past) else end.value


def through(steps, ago, env, run):
    """These steps one after the other: from the first, where the sequence comes to it in this tick, `ago` before it;
    where it stands in one of them since an earlier tick, `ago` is None, and it goes on from that one."""
    for s in steps:
        if ago is None and not still_in(s, run):
            continue
        end = go(s, ago, env, run)
        if isinstance(end, Stands):
            return end
        ago = end.ago
    return Past(ago)


def still_in(node, run):
    """Does the sequence stand in this node since an earlier tick?"""
    return any(name == STANDS and lies_in(place, node.path) for place, name in run.cells)


def go(step, ago, env, run):
    """One step, or what a form asks: the sequence comes to it, `ago` before the tick, or stands in it (`ago` None)."""
    what, sequence = run.types.get(('role', written(step.path)), (None, None))
    if ago is not None:
        run = begun(step.path, run)
    if what == 'lasts':
        end = go_on(step, step.path[:len(step.path) - len(written(step.path))] + sequence, ago, env, run)
    else:
        end = GOES.get(what, act)(step, ago, env, run)
    if isinstance(end, Past):
        left_behind(step.path, run)
    return end
```

![[STEP-05]]

![[STEP-06]]

![[STEP-07]]

![[STEP-32]]

## Warten

![[STEP-08]]

![[STEP-09]]

![[STEP-10]]

![[STEP-11]]

![[STEP-12]]

![[STEP-13]]

![[STEP-14]]

## Werte

Ein Warteschritt hat zwei Typen: den des Werts, den er dem Ablauf gibt, solange dieser in ihm steht ([[STEP-17]]), und den seiner Antwort als Ausdruck ([[STEP-14]]). `type_step` rechnet beide.

![[STEP-15]]

![[STEP-47]]

![[STEP-16]]

![[STEP-17]]

![[STEP-40]]

```python
@typer('sequence')
def type_sequence(node, t):
    """The type of the values its waiting steps give (STEP-17); without one it only acts, and is Unit."""
    if not noted(node, 'sequences', t.facts):
        return ANY                                        # E-FORM-03 (STEP-01)
    value, stays = t.var(node.line), []
    for s in node.items[1:]:
        type_step(s, value, stays, t)
    if not stays:
        t.expect(UNIT_TYPE, value, node.line, 'der Wert des Ablaufs')
    t.unknown_beside(stays, node.line, 'die Warteschritte des Ablaufs')
    return no_function(value, node, t)


def type_step(step, value, stays, t):
    """One step, and those in it: each waiting step gives the sequence a value, and as an expression each step is Unit (STEP-40)."""
    node = written_out(step, t.facts)
    what = role(node, t.facts)
    if what == 'waits':
        got = type_waiting(node, value, stays, t)
        t.known(got, lambda: t.expect(UNIT_TYPE, got, node.line, f'{text_of(node)} ist ein Schritt, und niemand nimmt seine Antwort', 'E-TYP-08'))
    elif what == 'together':                             # what stands in it gives () (STEP-38)
        for s in node.items[1:]:
            type_step(s, UNIT_TYPE, [], t)
        gives(UNIT_TYPE, node, value, stays, t)
    elif what in ('lasts', None):
        got = type_of(step, t, 'E-TYP-08')
        t.known(got, lambda: t.expect(UNIT_TYPE, got, node.line, f'{text_of(node)} ist ein Schritt', 'E-TYP-08'))
        if what:
            gives(UNIT_TYPE, node, value, stays, t)
    else:
        type_ways(node, what, value, stays, t)
        t.types[node.path] = UNIT_TYPE


def gives(typ, node, value, stays, t):
    """While the sequence stands in this step, its value has this type."""
    stays.append(node)
    t.expect(value, typ, node.line, 'die Warteschritte des Ablaufs')


def type_ways(node, what, value, stays, t):
    """A form a sequence goes through: what it asks there has the type the form expects, and each way on has steps."""
    asked, on = ways(node, t.facts)
    for i, a in enumerate(asked):
        got = type_waiting(a, value, stays, t) if noted(a, 'waiting-steps', t.facts) and what != 'repeat' else type_of(a, t)
        if what == 'let':
            b = t.binding(node.path, i)
            if b is not None:                            # _ binds nothing (LET-09)
                t.own[b] = no_function(got, a, t, 'E-FUNKTION-02', 'gibt eine Funktion, und der Ablauf hielte sie über Ticks')
        elif what == 'match':
            type_patterns(node, got, t)
        else:
            t.expect(INT if what == 'repeat' else BOOL, got, a.line, ':times' if what == 'repeat' else f'die Bedingung von {what}')
    for way in on:
        for s in way:
            type_step(s, value, stays, t)


def type_patterns(node, got, t):
    """The patterns of a match, as in 58-match."""
    for k, (pattern, e) in enumerate(match_parts(node)[1]):
        pattern_type(pattern, got, branch_place(node, k), iter(range(len(pattern_names(pattern)))), t)
    t.known(got, lambda: covered(node, got, t))


def type_waiting(node, value, stays, t):
    """A waiting step: its times are Float, what it waits for is a Bool or an Option; its type is that of its answer."""
    first, options = waiting_parts(node)
    head = node.items[0].text
    gives(type_of(first, t) if head == 'stay' else UNIT_TYPE, first if head == 'stay' else node, value, stays, t)
    for e in [first] if head == 'wait' else [options[w] for w in (':for', ':timeout') if w in options]:
        t.expect(FLOAT, type_of(e, t), e.line, f'die Zeit von {head}')
    until = first if head == 'wait-for' else options.get(':until')
    t.types[node.path] = got = UNIT_TYPE if until is None else answer_type(until, type_of(until, t), options, t)
    return got


@typer('wait', 'wait-for', 'stay')
def type_waiting_elsewhere(node, t):
    """Outside a sequence E-ABLAUF-01 says all (STEP-03)."""
    if noted(node, 'waiting-steps', t.facts):
        t.give_up(*[type_of(e, t) for e in expressions_of(node)])
    return ANY


@typer('repeat', 'together')
def type_group_elsewhere(node, t):
    if noted(node, node.items[0].text, t.facts):
        t.give_up(*[type_of(e, t) for e in node.items[1:]])
    return ANY
```

## Namen

![[STEP-22]]

![[STEP-45]]

![[STEP-46]]

## Wiederholen und zugleich

![[STEP-24]]

![[STEP-25]]

![[STEP-26]]

![[STEP-38]]

## Anfang und Ende

![[STEP-18]]

![[STEP-37]]

![[STEP-23]]

![[STEP-19]]

![[STEP-20]]

![[STEP-21]]

## Ein Ablauf im Ablauf

![[STEP-27]]

![[STEP-28]]

![[STEP-29]]

## Ohne Wert

![[STEP-30]]

![[STEP-31]]

## Beim Swap

Die Stelle eines Ablaufs ist Zustand, und ein Swap übernimmt sie ([[69-swap]]). Ein Schritt, in dem der Ablauf stehen kann, ist dafür ein Körper für sich wie der eines Operators: Der Swap paart erst die Schritte und sucht dann in jedem Paar nach dem Zustand darin. Alles andere eines Ablaufs, seine Namen und seine Runden, liegt in dem Rest, in dem an der Stelle jedes solchen Schritts nur sein Text steht.

![[STEP-34]]

![[STEP-42]]

![[STEP-41]]

![[STEP-43]]

![[STEP-35]]

![[STEP-48]]

![[STEP-44]]

## Auf der GPU

![[STEP-36]]

## Was das Modell nicht enthält

Wo ein Ausdruck keinen Wert hat oder scheitert, hält das Modell noch an ([[STEP-30]], [[STEP-31]]); beides kommt mit dem Paket Löcher und Fehler. Nicht in diesem Paket sind das Springen auf einer Timeline, Cues und das Warten in Schlägen einer Uhr. Ein Ablauf hat keinen Namen in der Show; wer ihm einen geben will, schreibt ihn in einen Operator (R5 in [[ADR-0134]]).

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert (`{}` steht für einen Ausdruck, `x` ist ein Name dort). Die Muster sind ganze Abläufe, weil ein Schritt allein überall sonst nur `E-ABLAUF-01` gibt. Der Treiber `sequences.py` baut außerdem jeden kleinen Ablauf aus Schritten und vergleicht seine Wirkungen mit denen eines Programms, das ohne `sequence` dasselbe tut.

```small 4
(sequence {})
(sequence (stay {} :for 0.03) (stay {}))
(sequence (stay {} :until {}) (stay {}))
(sequence (repeat (stay {} :for 0.0) (stay {} :for 0.03)))
(sequence (let [x {}] (stay {} :for 0.03) (stay {})))
(sequence (if {} (stay {}) (stay {})))
```
