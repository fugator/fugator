---
type: chapter
title: "Ports, Controls und der Lauf der Islands"
status: draft
date: 2026-12-11
needs:
  - "[[56-records]]"
  - "[[60-islands]]"
---
# Ports, Controls und der Lauf der Islands

Eine Island liest über Ports, was andere Islands senden, und sendet an ihre eigenen Ausgänge (kern 7 Nr. 7 und 8). Ein Control liest jede Island aus der eingebauten Island `show`. Dieses Kapitel bringt die Regeln des Pakets Islands zu Ports und Controls ([[ADR-0056]]) und rechnet die Islands eines Programms nebeneinander: Jede rechnet ihre Ticks in ihrem Takt ([[60-islands]]), jeder Tick liest, was ihm zugestellt ist, und was er sendet, geht ab, wenn er fertig ist. So rechnet das Modell auch `main`, und den Wert von `main` gibt es als Wert des Programms aus ([[TICK-01]]).

## Einträge im Kopf

Was der Prüfer an den Einträgen unter `:in` und `:out` aufschreibt, steht in [[60-islands]].

![[PORT-01]]

![[PORT-02]]

![[PORT-21]]

## Lesen

`(port q n angaben…)` liest den Ausgang `n` der Island `q`, `(control c angaben…)` das Control `c`. Danach stehen Paare aus einem Schlüsselwort und seinem Wert. Der Prüfer liest das `:init` eines Lesers dort, wo der Leser steht; `q`, `n` und `c` sind keine Namen, die ein `let` bindet, sondern nennen eine Island, ihren Ausgang und eine Deklaration.

```python
def read_parts(node, count):
    """The names and the pairs of a read, (port q n pairs…) with count 2 and (control c pairs…) with count 1;
    None if it is not written so."""
    names, rest = node.items[1:1 + count], node.items[1 + count:]
    if len(names) < count or not all(is_name(n) for n in names) or len(rest) % 2 or not all(is_keyword(k) for k in rest[0::2]):
        return None
    return names, tuple(zip(rest[0::2], rest[1::2]))


def option(pairs, word):
    return next((value for key, value in pairs if key.text == word), None)


def scan_read(node, scope, owner, facts, count, key):
    parts = read_parts(node, count)
    if parts is None:
        return unread(node, scope, facts, 'signatures', f'Zeile {node.line}: das Lesen ist nicht als (port q n angaben…) oder (control c angaben…) geschrieben')
    facts.note(key, node)
    if option(parts[1], ':init') is not None:
        scan(option(parts[1], ':init'), scope, owner, facts)
    if is_blank(option(parts[1], ':read')):
        scan(option(parts[1], ':read'), scope, owner, facts)


@scanner('port')
def scan_port(node, scope, owner, facts):
    scan_read(node, scope, owner, facts, 2, 'port-reads')


@scanner('control')
def scan_control(node, scope, owner, facts):
    scan_read(node, scope, owner, facts, 1, 'control-reads')


@typer('port', 'control')
def type_read(node, t):
    """A reader of an output of an island of the program or of a device, or of a Control: what it reads and its :init
    have the type of the port (PORT-17, PORT-43, SRC-25, SRC-29). Of main and a trigger it reads any type (box signatures in
    20-expressions), or events of any type (unseen_type), and its :init is typed like any expression; of main where a send
    leaves a type open, that of the output (open_outputs)."""
    names, pairs = read_parts(node, 2 if node.items[0].text == 'port' else 1)
    entry = island_output(names, t) if len(names) == 2 else None
    island = names[0].text if len(names) == 2 else 'show'
    events = len(names) == 2 and events_read(node, heads_of(t))
    init = option(pairs, ':init')
    open_way = is_blank(option(pairs, ':read'))           # what stands there later says whether it is a value or events (FIND-17)
    port = None                                           # nothing names the type
    if entry is not None:
        port = port_type(entry, t)
    elif island == 'show' and not events:
        port = CONTROL_TYPES[0](names[-1].text, t)
    elif island == 'main' and names[-1].text in t.facts.notes.get('open-outputs', ()):
        port = output_type(names[-1].text, t.var(node.line), t)
        unify(port, t.facts.notes.get('given-types', {}).get((island, names[-1].text), port), t.trail)    # fits_main (69-swap)
        t.facts.note('typed-like-names', node.path)       # for a cell that starts with it (PREV-07)
        if init is None and not events:                   # without an :init the reader has its finding (PORT-07)
            t.at_end.append(lambda: t.give_up(port))
    if port is None:
        start = ANY if init is None else type_of(init, t)
        return t.hole(node) if open_way else unseen_type((island, names[-1].text), lambda: start, events, t)
    if init is not None:
        init_type(port, init, f'das :init am Leser von {names[-1].text}', t)
    if open_way and (entry is not None or island == 'main') and not of_events(port):
        return t.hole(node, [port, Con('Events', (port,))])
    if entry is not None and text_of(entry.type) in LEFT_OPEN:
        return t.hole(node, LEFT_OPEN[text_of(entry.type)])
    return read_type(port, pairs)


LEFT_OPEN = {}            # the type of an output that a hole in its declaration leaves open -> the types it may become (FIND-17)
```

Ein Programm, das mit `port` von `main` oder von einem Trigger liest, liest der Prüfer ein zweites Mal mit dem Typ, den die `send` von `main` liefern ([[PORT-34]]) und den ein Trigger hat ([[SRC-19]]). Er meldet damit noch nichts; kommt dabei ein Befund oder ein Halt dazu, fällt ein Befund weg oder hat eine Zahl ohne Punkt einen anderen Typ, hält das Modell am Kasten `signatures` an ([[20-expressions]]). Dann fragt er auch die Regeln noch einmal mit diesen Typen (`said_with_types`, [[90-program]]): Sagt eine etwas anderes, hält er ebenso an, und ein Befund, den es mit ihnen nicht gibt, gilt nicht.

```python
def unseen_type(port, start, events, t):
    """The type of what a reader reads of main or a trigger,
    port being (island, name): any type, or events of any type; in a further typing (typed_readers) the type given there, or what start gives where none is: for
    merge (73-library) that of its arguments."""
    t.facts.notes.setdefault('unseen-reads', set()).add(port)
    given = t.facts.notes.get('given-types', {})
    if port not in given:
        return SOME_EVENTS if events else ANY
    seen = given[port] or start()
    return Con('Events', (seen,)) if events else seen


def output_type(name, got, t):
    """The type of an output of main, the same for whoever sends to it or reads it (PORT-34): the one that comes first in the
    round says it. Who reads it in a hole may still fix it (FIND-17), but not what a number literal in the text is."""
    if any(takes_any(hole, t.facts) for hole in t.facts.notes.get('holes', [])):
        t.at_end.append(lambda: t.holes.extend(v for v in open_vars(got) if not v.number))
    return t.facts.notes.setdefault('main-port-types', {}).setdefault(name, got)


def open_outputs(t):
    """The outputs of main that somebody reads, once the sends leave the type of one of them open, for it delivers what main
    reads of an output, or a hole stands there: in the next round their readers say it too, and every reader has the type."""
    sent = t.facts.notes.get('main-port-types', {})
    read = {n.text for n in read_of_main(t.facts.top) if n.text in sent}
    left = any(resolved(part) == ANY for name in read for part in parts_of(whole(sent[name], t)))
    return {'open-outputs': read} if left and 'open-outputs' not in t.facts.notes else {}


LEFT_OPEN_BY.append(open_outputs)


def typed_readers(facts):
    """Does what the checker says depend on the type of what main sends, a trigger fires or merge gives? It types the
    program again with these types: a finding more or less, a number literal of another type or another case a match lacks,
    and the model stops."""
    if 'given-types' in facts.notes:                      # they are given already (said_with_types)
        return
    first, heads = typing(facts), island_heads(facts.top)
    second, given = first, {}
    while (more := types_given(second, heads)) != given:  # what main sends may be what it reads at another port
        second, given = typed_again(first, {'given-types': more}), more
    if found := differs(first, second):
        leave_open(facts, 'signatures', HANGS + min(found))
    if given:
        facts.notes['other-types'] = given


def types_given(t, heads):
    """The type of each port that a reader reads without knowing it, as this typing has it: what main sends, and Unit for a
    trigger; None for merge and for what the checker finds at an island that is not there."""
    reads, sent = (t.facts.notes.get(name, ()) for name in ('unseen-reads', 'main-port-types'))
    given = {(island, name): whole(sent[name], t) if island == 'main' else UNIT_TYPE for island, name in reads
             if name in {'main': sent, 'show': heads.triggers}.get(island, ())}
    return given | {port: None for port in reads if port[0] == 'merge' or port[0] == 'main' and port not in given and output_there(heads, *port, t.facts)}


HANGS = 'an dem Typ dessen, was main sendet, ein Trigger auslöst oder merge gibt, hängt: '


def said_by_rules(trees, size=None, notes=()):
    """What is gathered of the program, with these notes, and the findings of all rules."""
    facts = gather(trees, notes)
    facts.size = size
    return facts, [finding for fn in RULES.values() for finding in fn(facts)]


def said_with_types(facts, said, again):
    """The findings of the rules, said, but for one that hangs on the type of what main sends, a trigger fires or merge
    gives: again are the facts of the program with these types, and what the rules find there. Where they say otherwise,
    the model stops."""
    other, found = again
    first, second = ({(f.code, f.line) for f in fs} for fs in (said, found))
    apart = [f'{code} in Zeile {line}' for code, line in first ^ second] + [stop for stop in other.undetermined if stop not in facts.undetermined]
    if apart and not any(stop.startswith(f'signatures: {HANGS}') for stop in facts.undetermined):
        leave_open(facts, 'signatures', HANGS + min(apart))
    return [f for f in said if (f.code, f.line) in second]


def differs(first, second):
    """What the checker says otherwise in the second typing, but for its stops (said_with_types)."""
    def kind(v):
        return INT if resolved(v) == ANY else resolved(v)     # what nothing fixes is an Int in the run (NUM-08)
    kinds = {n.path: kind(v) for n, v in second.literals}
    return ([f'{f.code} in Zeile {f.line}' for at, f in (first.found | second.found).items() if not (at in first.found and at in second.found)]
            + [f'{n.text} in Zeile {n.line}' for n, v in first.literals if kind(v) != kinds[n.path]]
            + [f'der for-each in Zeile {n.line}' for n in first.facts.notes.get('for-eachs', []) if unit_in_one(n, first, second)]
            + cases_apart(first, second))


def unit_in_one(node, first, second):
    """Has this expression the type Unit, as a for-each over effects has (EFFECT-05), in only one of the two typings?"""
    one, other = (resolved(t.types.get(node.path, ANY)) for t in (first, second))
    return one != other and UNIT_TYPE in (one, other)


def cases_apart(first, second):
    """The missing cases of a match that only one of the two typings names (HOLE-02)."""
    lacks, before = [{(node.line, *rows) for node, rows in t.facts.notes.get('missing-cases', {}).values()} for t in (second, first)]
    return [f'ein fehlender Fall in Zeile {line}' for line, *cases in lacks ^ before]


AFTER.append(typed_readers)
```

Die `1` wäre hier ein `Float`, und ohne den Typ, den `main` sendet, sieht der Prüfer das nicht; mit `1.0` ändert der Typ nichts:

```fuga clean open=signatures
(send 0.5 -> m)
(+ (port main m :init 0.5) 1)
```

```fuga clean value=1.5
(send 0.5 -> m)
(+ (port main m :init 0.5) 1.0)
```

Mit `:read :all` hat jedes Event diesen Typ, und ein Event eines Triggers ist `()`:

```fuga clean open=signatures
(send 1 -> m)
(for-each [e (port main m :read :all)] (sqrt e))
```

```fuga clean open=signatures
(Trigger los)
(for-each [e (port show los)] (+ e 1))
```

Gibt der Körper das Event weiter, hat er den Typ `Unit`, und der `for-each` hat ihn auch ([[EFFECT-05]]). Das sieht der Prüfer ohne den Typ des Events nicht; mit `1` ändert der Typ nichts:

```fuga clean open=signatures
(Trigger los)
(for-each [e (port show los)] e)
```

```fuga clean value=[],[1]
(Trigger los)
(for-each [e (port show los)] 1)
;; @ 1 los
```

Auch eine Regel, die nach dem Typ fragt, hört von ihm erst so. Den Typ von `merge` kennt der Prüfer nicht, und der Typ eines `for-each` darüber sagt `List`; mit dem Typ seiner Argumente sind es Events, und neben denen steht keine zweite Sammlung ([[COLL-21]]) und kein Zustand ([[EACH-31]]), auch wenn erst ein `filter` oder ein Aufruf sie weiterreicht:

```fuga clean open=signatures
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(for-each [x (merge (port takt e)) y [1 2]] (+ x y))
```

```fuga clean open=signatures
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(for-each [x (filter (merge (port takt e)) (fn [x] true)) y [1 2]] (+ x y))
```

```fuga clean open=signatures
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(let [f (fn [] (for-each [y (merge (port takt e))] 1))]
  (for-each [x (f) :key x] (prev x 0)))
```

In einem GPU-Körper hat ein Event, das ein `String` ist, keinen Platz ([[GPU-41]]). Events, die nur Zahlen tragen, sind dort keine Liste wechselnder Länge, und der Befund, den es ohne ihren Typ gäbe, gilt nicht:

```fuga clean open=signatures size=2x1
(send "a" -> m)
(generate (rel 1.0) (fn [p] (count (for-each [x (port main m :read :all)] x))))
```

```fuga clean open=signatures size=2x1
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(let [xs (for-each [x (merge (port takt e))] x)]
  (generate (rel 1.0) (fn [p] (count xs))))
```

Was `main` sendet, kann es selbst an einem anderen Port gelesen haben. Der Prüfer fragt so oft, bis sich kein Typ mehr ändert. Lässt ein `send` den Typ so offen, sagen ihn alle Leser und alle `send` zusammen ([[PORT-34]]), und was danach kein Typ ist, meldet er gleich: hier einen `String` im GPU-Körper und einen Typ, der mit jedem Mal wüchse:

```fuga finding=E-GPU-04@3 size=2x1
(send "a" -> m)
(send (port main m :init "") -> k)
(generate (rel 1.0) (fn [p] (count (for-each [x (port main k :read :all)] x))))
```

```fuga finding=E-TYP-09@1
(send (Some (port main m :init 0)) -> m)
```

```fuga clean value=0,0,1,1 effects=1->m;0->k,1->m;1->k,1->m;1->k,1->m;1->k ticks=4
(send 1 -> m)
(send (port main m :init 0) -> k)
(port main k :init 0)
```

Was ein Trigger auslöst, sagt ihm erst die nächste Runde:

```fuga clean open=signatures
(Trigger los)
(for-each [e (port show los)] (send e -> k))
(for-each [e (port main k :read :all)] e)
```

Auch ein Halt, den erst die Typen zeigen, zählt. `merge` hat hier Events von `Float` und von `Int` ([[73-library]]), und was `hell` gibt, ist erst eine Liste, wenn `x` eine ist ([[GPU-41]]):

```fuga clean open=signatures ticks=2
(defisland takt :tick 60 :out [(e (Events Float))] (send 0.5 -> e))
(for-each [x (port takt e)] (send x -> k))
(merge (port main k :read :all) (for-each [x (port takt e)] 1))
```

```fuga finding=W-KOSTEN-01@5 open=signatures
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell (List Int) (hell [x] x))
(send [1] -> k)
(for-each [x (port main k :read :all)]
  (let [xs (hell x) bild (generate (vox 2 1 1) (fn [p] (sum xs)))] 1))
```

Ein Loch sagt nicht, was dort steht, und daran hängt kein Halt ([[TYPE-35]]):

```fuga clean value=_ unfinished=1
(for-each [x _] (for-each [z x y [1 2]] z))
```

Ein Eingang nennt den Typ selbst ([[PORT-42]]), und ein Control hat ihn ([[SRC-25]]); neben ihnen ist nichts offen:

```fuga finding=E-TYP-09@3
(send 0.5 -> m)
(defisland a :tick 60 :in [(m Float :from main :init 0.5)] :out [(n Bool :init false)]
  (send m -> n))
(port a n)
```

```fuga clean value=2.5,1.5,1.5
(Control tempo :default 0.5)
(send 0.5 -> m)
(defisland a :tick 60 :in [(m Float :from main :init 0.5)] :out [(n Bool :init false)]
  (send (< m 1.0) -> n))
(+ (control tempo) (if (port a n) 1 2))
```

Liest ein Leser einen Ausgang einer Island des Programms, den eines Geräts, dessen Typ der Prüfer kennt, oder ein Control, haben, was er liest, und sein `:init` den Typ des Ports ([[PORT-17]], [[SRC-25]], [[SRC-29]]). Sonst liest der Prüfer der Typen das `:init` eines Lesers wie jeden Ausdruck. Ein Name, den dort nichts bindet, hält an `library`. Ein Control, das das Programm nicht deklariert, wäre `E-PORT-03` ([[PORT-18]]):

```fuga clean open=library
(Control hue)
(control hue :init (prev zz 0.0))
```

Von einem Gerät der Art `Pen` liest `port` Events, auch wenn der Prüfer nicht weiß, wovon ([[PORT-17]]), und Events sind kein `Bool`:

```fuga finding=E-TYP-06@2
(Pen stift)
(not (port stift pen))
```

Von einem anderen Gerät kennt er den Typ, und die `2` ist hier ein `Float` ([[PORT-43]] sagt dasselbe vom `:init`):

```fuga clean value=2.0,2.0
(OscIn sensor :port 9000 :out [(abstand Float)])
(* 2 (port sensor abstand :init 1))
```

Ebenso am Eintrag einer Island:

```fuga clean open=library
(defisland a :tick 60 :out [(n Int :init e)] (send 1 -> n))
(port a n)
```

Was dort nicht passt, meldet der Prüfer der Typen wie an jedem Ausdruck, hier `+` an einem `Bool` (die Signatur von `+` in [[54-types]]):

```fuga finding=E-TYP-09@1
(defisland a :tick 60 :out [(n Int :init (+ 1 true))] (send 1 -> n))
(port a n)
```

Steht ein Leser nicht so da, sagt die Signatur von `port`, was gilt, und die kennt das Modell nicht (Kasten `signatures` in [[20-expressions]]):

```fuga open=signatures
(port a)
```

Ein Leser mit zwei Angaben; vor der ersten Nachricht liest er sein `:init`:

```fuga clean value=7,1,1
(defisland a :tick 30 :out [(n Int)] (send 1 -> n))
(port a n :read :latest :init 7)
```

Das `:init` liest der Prüfer, wo der Leser steht, hier im Wert des Namens, an den das `let` den Leser bindet. Das ist ein Kreis ohne `prev` ([[CYCLE-01]]):

```fuga finding=E-KAUSAL-01@2
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(let [v (port a n :init v)]
  v)
```

Einen Leser, der nicht so geschrieben ist, liest das Modell nicht, auch wo sein Name `port` heißt oder jemand seine Events zählt:

```fuga finding=E-KAUSAL-01@1 open=library
(let [port (port x)] port)
```

```fuga open=signatures
(Pen stift)
(let [es (port stift pen 1)
      s  (+ (prev s 0) (count es))]
  s)
```

Von einer Deklaration `(Control name angaben…)` liest das Modell den Namen, `:default` ([[PORT-29]]) und die Angaben `:range`, `:slew` und `:owner` ([[72-sources]]); die Ausdrücke hinter `:default`, `:range` und `:slew` liest der Prüfer auf oberster Ebene. Liest einer, hat er Zustand oder wirkt er, meldet der Prüfer `E-FREI-01`, denn der Host wertet sie außerhalb eines Ticks aus ([[PORT-37]] bis [[PORT-39]]).

```python
@scanner('Control')
def scan_control_declaration(node, scope, owner, facts):
    parts = read_parts(node, 1)
    if parts is None or len(node.path) != 1:
        leave_open(facts, 'library', f'Control in Zeile {node.line}')
        return
    facts.note('controls', node)
    for word in (':default', ':range', ':slew'):
        if option(parts[1], word) is not None:
            scan(option(parts[1], word), scope, owner, facts)
```

Eine Deklaration, die nicht so dasteht oder nicht auf oberster Ebene steht, kennt das Modell nicht (Kasten `library`):

```fuga open=library
(Control c :default)
```

Wo das Modell anhält, weil es eine Quelle, eine Angabe oder einen Typ nicht kennt, legt es fest, wenn der Gang fertig ist: `:read :interpolated` am Kasten `library` in [[20-expressions]]. Was das Modell von einer Deklaration `Control` nicht kennt, sagt [[72-sources]]. Eine Angabe, die zweimal steht, eine, die ein Leser nicht kennt, ein `:offset`, das keine Zahl ist, und `:on` an einem Eingang sagt die Signatur von `port`, und die kennt das Modell nicht (Kasten `signatures` in [[20-expressions]]). `:read :all` an einem Control meldet die Signatur auch ([[PORT-41]]).

```python
READS = (':read', ':init', ':offset')


def twice(pairs):
    words = [key.text for key, value in pairs]
    return next((w for w in words if words.count(w) > 1), None)


def how_read(pairs, facts, what):
    """The way of reading after :read; where the model stops: :interpolated. A word it does not know is a finding (DATA-47)."""
    how = option(pairs, ':read')
    if how is None or (is_keyword(how) and how.text in (':latest', ':all')):
        return
    if text_of(how) == ':interpolated':
        leave_open(facts, 'library', f':read :interpolated an {what}')


def options_known(pairs, known, facts, what):
    word = twice(pairs) or next((key.text for key, value in pairs if key.text not in known), None)
    if word is not None:
        leave_open(facts, 'signatures', f'{word} an {what}')
    offset = option(pairs, ':offset')
    if offset is not None and not is_number(offset):
        leave_open(facts, 'signatures', f':offset {text_of(offset)} an {what}')
    how_read(pairs, facts, what)


def reading_stops(facts):
    heads = island_heads(facts.top)
    for node in facts.notes.get('islands', []):
        head = island_head(node)
        for side in (':in', ':out'):
            for e in entries(head, side):
                what = f'dem Eintrag {e.name.text} der Island {head.name.text} in Zeile {e.node.line}'
                options_known(e.options, WORDS[side], facts, what)
                source, target = (text_of(e.get(word)) if e.get(word) is not None else None for word in (':from', ':to'))
                if e.get(':on') is not None:
                    leave_open(facts, 'signatures', f':on an {what}')
                if source == 'system' or target in ('show', 'system'):
                    leave_open(facts, 'builtin-targets', what)
                if source == 'show':
                    all_from_show(e.options, facts, what, heads.outside.get(('show', e.name.text)))
    for node in facts.notes.get('port-reads', []):
        (q, n), pairs = read_parts(node, 2)
        options_known(pairs, READS, facts, f'port in Zeile {node.line}')
        if q.text == 'system':
            leave_open(facts, 'builtin-targets', f'(port system {n.text}) in Zeile {node.line}')
        elif q.text == 'show':
            all_from_show(pairs, facts, f'port in Zeile {node.line}', heads.outside.get(('show', n.text)))
    for node in facts.notes.get('control-reads', []):
        (c,), pairs = read_parts(node, 1)
        if any(key.text not in (':init', ':read') for key, value in pairs) or twice(pairs):
            leave_open(facts, 'library', f'Angaben an control in Zeile {node.line}')
        how_read(pairs, facts, f'control in Zeile {node.line}')
        if all_read(pairs):
            leave_open(facts, 'signatures', f':read :all an control in Zeile {node.line} (PORT-41)')


def all_from_show(pairs, facts, what, entry):
    """:read :all at a control, read as (port show c) or (c Typ :from show): no way to read a control (PORT-41),
    which the signatures report; a trigger gives events anyway."""
    if all_read(pairs) and entry is not None and not is_events(entry):
        leave_open(facts, 'signatures', f':read :all an {what} (PORT-41)')


AFTER.append(reading_stops)
```

Was `system` liefert und was es nimmt, auch über `:to`, kennt das Modell nicht (Kasten `builtin-targets` in [[62-effects]]):

```fuga clean open=builtin-targets
(port system x)
```

```fuga clean open=builtin-targets
(defisland a :tick 60 :out [(x (Events Int) :to system)] (send 1 -> x))
```

Eine Lese-Art, die es nicht gibt ([[DATA-47]]):

```fuga finding=E-TYP-09@2
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(port a n :read :manchmal)
```

```fuga finding=E-TYP-09@2
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(port a n :read (+ 1 2))
```

Eine Angabe zum zweiten Mal und ein `:offset`, das keine Zahl ist:

```fuga open=signatures
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(port a n :init 1 :init 2)
```

```fuga open=signatures
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defisland klang :tick 48000 :block 256 :out [(m Int :init 0)] (send (count (port takt e :offset viel)) -> m))
```

An `control` kennt das Modell nur `:init` und `:read`:

```fuga open=library
(Control c :default 0.5)
(control c :offset 1)
```

Ein Control, das das Programm nicht deklariert, ist kein Ausgang von `show`, und der Prüfer meldet es ([[PORT-18]], [[PORT-26]]):

```fuga finding=E-PORT-03@1
(control c)
```

Ein Leser liest den Ausgang einer Island. Für die Regeln unten findet der Prüfer zu jedem Leser den Eintrag, den er liest, und zu jedem Namen, was an seiner Stelle steht.

```python
def output_of(heads, island, port):
    """The entry under :out of the island with this name, or None; of main, the output a send of it gives (PORT-32);
    of show and of a device, the output 72-sources gives it."""
    if island == 'main':
        return getattr(heads, 'main', {}).get(port)
    head = heads.get(island)
    if head is None:
        return heads.outside.get((island, port))
    return next((e for e in entries(head, ':out') if e.name.text == port), None)


ACTING = []               # functions(node, facts) -> may an effect of main stand there (chapter 62)


def output_there(heads, island, port, facts):
    """output_of, but no output that a hole of main would have to bring where no effect may stand (FIND-17)."""
    entry = output_of(heads, island, port)
    known = entry is None or not is_blank(entry.node) or any(f(hole, facts) for f in ACTING for hole in facts.notes.get('holes', []))
    return entry if known else None


def loose_ports(facts):
    """Each port that reads an output nobody has: it has its finding, and what it gives is like a hole (FIND-12, TYPE-33)."""
    return [node for node in facts.notes.get('port-reads', []) if output_there(island_heads(facts.top), *(a.text for a in node.items[1:3]), facts) is None]


def input_source(heads, island, e):
    """What an input of this island reads: (sender, port, the entry of what it reads). With :from q the output of q
    named like it; without :from what the show sends to it (SRC-08); with :from a trigger its events (SRC-22)."""
    source = e.get(':from')
    if source is None:
        return 'show', (island, e.name.text), e
    if text_of(source) in heads.triggers:
        return 'show', text_of(source), heads.triggers[text_of(source)]
    return text_of(source), e.name.text, output_of(heads, text_of(source), e.name.text)


def main_outputs(trees, types=None):
    """The outputs of main by name (PORT-32): each target of a send in the expressions of main, also in a fn there, that
    is no island, no declaration and neither show nor system; not one in the body of a defop. Its type is that of
    the first send to it (PORT-34), as the typing gives it to the run; before the run the model does not need it."""
    islands, out = set(written_islands(trees)), {}
    declared = declared_names(trees)
    for node in (n for tree in expressions(trees) for n in inside(tree)):
        if is_call(node) and node.items[0].text == 'send' and len(node.items) == 4 and is_name(node.items[3]):
            target = node.items[3]
            if target.text not in islands | declared | {'show', 'system'}:
                out.setdefault(target.text, Entry(node, target, Atom((types or {}).get(node.items[1].path, '?'), target.line), ()))
    hole = next((n for tree in expressions(trees) for n in inside(tree) if is_blank(n)), None)
    for name in read_of_main(trees) if hole is not None else ():     # a send that stands there later may bring it (FIND-17)
        if name.text not in islands | declared | {'show', 'system'}:
            out.setdefault(name.text, Entry(hole, name, Atom('?', name.line), ()))
    return out


def read_of_main(trees):
    """The names behind (port main ...) and those of the inputs with :from main."""
    reads = [n.items[2] for tree in trees for n in inside(tree) if is_call(n) and len(n.items) > 2 and is_name(n.items[2]) and [text_of(x) for x in n.items[:2]] == ['port', 'main']]
    return reads + [e.name for head in map(island_head, definitions(trees, 'defisland')) if head is not None for e in entries(head, ':in') or () if e.get(':from') is not None and text_of(e.get(':from')) == 'main']


def declaring(trees):
    """The declarations among these trees that have a name (TICK-05), and what a Venue names beside its Outputs, such
    as (Surface wand …): what that is, the model does not know, and it stops at the Venue (box library), as at a kind
    with the prefix of a module of the library that no sentence places there, such as (i/Gpio knopf …)."""
    own = [t for t in trees if is_call(t) and len(t.items) > 1 and capital(t.items[0].text.rpartition('/')[2])]
    return own + [e for e in in_venues(own) if e.items[0].text != 'Output']


def in_venues(trees):
    """What the Venues among these trees name, their Outputs too."""
    return [e for t in trees if is_call(t) and t.items[0].text == 'Venue' for e in t.items[2:] if is_declaration(e) and len(e.items) > 1]


def venue_unfinished(facts):
    """Is there a hole where a Venue names its outputs? It may be the Output of any name, or this name (FIND-17)."""
    return any(is_blank(e) or [text_of(x) for x in getattr(e, 'items', ())[:2]] == ['Output', '_']
               for t in facts.top if is_call(t) and t.items[0].text == 'Venue' for e in t.items[2:])


def declared_names(trees):
    """The names the declarations among these trees declare."""
    return {t.items[1].text for t in declaring(trees) if is_name(t.items[1])}


def with_main(trees, heads):
    heads.main = main_outputs(trees)


HEAD_PARTS.append(with_main)


def tree_at(facts, path):
    node = facts.top[path[0]]
    for k in path[1:]:
        node = node.items[k]
    return node


def takes_any(hole, facts):
    """May any expression stand in this hole? At the head of a call it becomes an operator (HOLE-03), and where a call asks for
    something in the text, a number, a text, a type or a word (only_written)."""
    call = tree_at(facts, hole.path[:-1]) if len(hole.path) > 1 else None
    return not only_written(hole, facts) and (call is None or not is_call(call) or hole is not call.items[0])


def inside(node):
    """The node and everything that stands in it."""
    yield node
    for item in getattr(node, 'items', ()):
        yield from inside(item)
```

![[PORT-03]]

![[PORT-04]]

![[PORT-05]]

Events sind eine Sammlung, aber keine Liste ([[48-for-each]]). Die Aggregate wie `count` nehmen sie wie jede Sammlung (kern 5.3, [[COLL-46]]), ebenso `fold` ([[COLL-34]]), und `append` hängt ihre Elemente an eine Liste an ([[COLL-22]]):

```fuga clean value=[5],[5|1|1],[5|1|1]
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(append [5] (port takt e))
```

Was ein Leser als Events liest, hat für den Prüfer den Typ `(Events T)` ([[PORT-17]]). Ein reiner Operator der Bibliothek, der eine Liste nimmt, nimmt auch Events ([[COLL-74]]); ein Operator des Programms nimmt sie, wenn seine Signatur sie nennt, und einer für `(List Int)` nicht ([[COLL-76]]):

```fuga clean value=0,1
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(or-else (first (port takt e)) 0)
```

```fuga finding=E-TYP-09@5
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defop f [(xs (List Int))] -> Int
  (count xs))
(let [es (port takt e)]
  (f es))
```

Ebenso, wo die Events in einer Liste stecken:

```fuga finding=E-TYP-09@4
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defop f [(xs (List (List Int)))] -> Int
  (count xs))
(f [(port takt e)])
```

Wo ein Element erwartet wird, ist es der Fehler einer Sammlung ([[COLL-03]]), denn kern 5.1 führt Events unter den Sammlungen:

```fuga finding=E-TYP-06@2
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(+ (port takt e) 1)
```

Ebenso an den Zweigen eines `if`:

```fuga finding=E-TYP-06@2
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(let [n (if (< 1 2) 1.0 (port takt e))] n)
```

`for-each` und `filter` über Events geben wieder Events ([[EACH-03]], [[COLL-75]]); als Ziel von `append` und in `bounded` sind sie eine Liste ([[COLL-74]]):

```fuga clean value=[7],[1|1|7]
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(append (port takt e) [7])
```

```fuga clean value=[7],[2|2|7]
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(append (for-each [x (port takt e)] (+ x 1)) [7])
```

```fuga clean value=[],[1|1]
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(filter (port takt e) (fn [x] (< 0 x)))
```

```fuga clean value=[],[1]
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(bounded (port takt e) 1)
```

Was Events als Element einer Liste sind, sagt kein Satz, und das Modell hält am Kasten `signatures` in [[20-expressions]] an:

```fuga clean open=signatures
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(count (list (port takt e) (port takt e)))
```

Ein `prev` über Events ist ein Fehler, denn Events leben einen Tick; wo der Prüfer die Events nicht sieht, hält das Modell an ([[PORT-05]]):

![[PREV-13]]

Auch wo der Name, über dem das `prev` steht, erst danach an die Events gebunden ist, ist das der einzige Befund; der Typ der Zelle sagt nichts dazu:

```fuga finding=E-ZUSTAND-01@2
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(let [z  (prev es 0)
      es (port takt e)]
  (count es))
```

```fuga finding=E-ZUSTAND-01@3
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defisland b :tick 60 :in [(e (Events Int) :from takt)] :out [(n Int :init 0)]
  (let [z  (prev es 0)
        es e]
    (send (count es) -> n)))
```

Über allem anderen gilt an seinem Ziel der Typ der Zelle wie in einem Programm ohne Events, und ein Name ist dort gebraucht, wo er steht ([[PREV-12]], [[TYPE-03]]):

```fuga finding=E-TYP-05@6
(defisland uhr :tick 60 :out [(schlag (Events Int))]
  (send 1 -> schlag))
(let [n (count (port uhr schlag))
      x true
      y (prev
          x 0)]
  (+ y n))
```

![[NR-86]]

![[PORT-06]]

![[PORT-09]]

![[PORT-07]]

![[PORT-08]]

![[PORT-17]]

![[PORT-43]]

![[NR-136]]

![[PORT-18]]

![[PORT-19]]

![[PORT-20]]

![[PORT-42]]

![[NR-135]]

![[PORT-16]]

![[NR-76]]

![[PORT-23]]

![[PORT-22]]

![[PORT-31]]

![[PORT-40]]

![[NR-74]]

## Senden

`send` ist eine Wirkung; wie das Modell sie liest und ablegt, sagt [[62-effects]] ([[ADR-0041]]): Hinter dem Wert stehen `->` und der Name eines Ziels ([[PORT-13]]). Steht das `send` im Körper einer Island, auch in einem `fn`, der dort steht, prüft der Prüfer das Ziel mit `island_target`. Ein eigener Ausgang ist ein Ziel; was der Tick an ihn sendet, hat den Typ des Ports ([[PORT-17]]) und geht als Nachricht an die Leser des Ports, in der Folge des Sendens; `island_target` merkt sich dazu den Kopf der Island. An `show` und `system` und an einer Deklaration hält das Modell an; heißt ein eigener Ausgang wie eine Deklaration, meint das `send` den Ausgang ([[PORT-36]]). Jeder andere Name ist kein Ziel ([[PORT-15]]), auch eine Island eines anderen Moduls nicht; benutzt das Modul ein Modul, das nicht im Programm steht, kann ein solcher Name von dort kommen, und der Prüfer meldet ihn nicht ([[MOD-52]]). Ein `use` eines Moduls der Bibliothek bringt ohne `:as` keinen Namen ([[MOD-06]]) und ändert daran nichts. In einem Ausdruck von `main` ist ein Ziel, das keine Island und keine Deklaration ist, ein Ausgang von `main` ([[PORT-32]]); `main_target` merkt sich, welches `send` an einen solchen Ausgang sendet und welches an eine Island ([[PORT-33]]). Wo keine Wirkung stehen darf, im Körper eines `fn` ([[FN-02]]), im Startwert eines `prev` ([[PREV-10]]), im `:init` eines Lesers ([[PORT-31]]), hinter `:key` ([[COLL-58]]) und in einem Delegate ([[COLL-30]]), meldet das Modell ein `send` nicht als unrein ([[PURE-06]]); es hält dort an (Kasten `effect-purity` in [[62-effects]]), auch an einem `send` an den eigenen Ausgang.

```python
def island_of(scope):
    """The head of the island whose body is being read; None outside one."""
    return next((frame.island for frame in reversed(scope) if isinstance(frame, Inputs)), None)


def island_target(node, target, head, facts):
    """A target in the body of an island: an own output, show or system, a declaration, or none."""
    outputs = [e.name.text for e in entries(head, ':out')]
    declared = target in declared_names(facts.top)
    if target in ('show', 'system'):
        leave_open(facts, 'builtin-targets', f'send an {target} in Zeile {node.line}')
    elif target in outputs:                               # the own output, also where a declaration has its name (PORT-36)
        facts.note('own-sends', (node, head))
    elif not declared and '.' not in target and target not in heads_in(facts).sinks and not from_outside(node, target, facts):    # else the module may bring it (MOD-52)
        facts.note('unknown-targets', node)


def from_outside(node, name, facts):
    """Is it no finding of its own that the program does not declare the name this form has in it: a use of its module
    names a module that is not in the program (MOD-52), or the finding is E-NAME-07 already (70-modules), at the name itself
    and not at a value beside it: (Save h h), (send h -> h)."""
    words = [text_of(x) for x in node.items]
    here = next(((*node.path, i) for i, w in enumerate(words) if i and w == name and ('->' not in words or words[i - 1] == '->')), None)
    return facts.modules is not None and (any(node.path[:1] in m.places for m in facts.modules.outside)
                                          or any(place == here for code, place, word, m in facts.modules.forced))
```

Im Körper der Island, auch im Körper eines `for-each` dort, darf das `send` stehen; das Modell rechnet es, in der Folge der Elemente ([[EFFECT-16]]):

```fuga clean value=0,2,2
(defisland takt :tick 120 :out [(e Int :init 0)]
  (for-each [x [1 2]] (send x -> e)))
(port takt e)
```

Hier nennt `use` Module der Bibliothek ([[LIB-01]]); ohne `:as` bringt ein solches `use` keinen Namen ([[MOD-06]]), und `files` ist kein Ziel ([[PORT-15]]):

```fuga finding=E-PORT-04@3
(use core show files)
(defisland w :tick 60 :out [(p Float :init 0.0)]
  (send 1.0 -> files))
```

Ein `send` an eine Deklaration, hier das Gerät `qlab` aus 34-protokolle ([[DEVICE-90]]):

```fuga clean value=() ticks=1
(OscOut qlab :address "10.0.0.5" :port 53000)
(defisland a :tick 60 (send (osc "/go") -> qlab))
(nothing)
```

![[PORT-13]]

![[PORT-14]]

![[PORT-15]]

![[PORT-36]]

![[NR-58]]

![[PORT-32]]

![[PORT-33]]

![[PORT-34]]

![[PORT-35]]

![[PORT-12]]

![[PORT-10]]

![[PORT-11]]

![[PORT-53]]

![[PORT-54]]

![[PORT-55]]

## Geräte und was hinausgeht

Eine Art von Geräten kennt das Modell als `Kind`: welche Angaben eine Deklaration `(Art name angaben…)` dieser Art hat, ohne welche der Host das Gerät nicht öffnen kann, an welchen er es erkennt, was es liefert und was es annimmt. `Pen` steht in [[72-sources]], die anderen Geräte in [[86-devices]], und was aus einer Datei kommt oder in eine geht, in [[87-files]].

Wohin ein Programm außer an die Ausgänge seiner Islands etwas gibt, steht als `Sink` bei den Köpfen: Ausgänge für Bild, Ton und Licht, an die es mit `output` ausgibt, und Geräte, die Nachrichten nehmen, an die es mit `send` sendet. Ein Ziel nennt sie beim Namen, eine Lampe mit dem Gerät davor, `licht.front`. Was ein Tick ausgibt, steht mit seinem Ziel als `Shown` unter seinen Wirkungen; so ist es keine Nachricht an einen Ausgang der Island, der ebenso heißt.

```python
def delivers_nothing(tree):
    return {}


@dataclass(frozen=True)
class Kind:
    """A kind of device: the options it knows, those without which the host cannot open it, those by which the host
    tells two of them apart, with what an option left out stands for; what a declaration delivers, an entry by the
    name of each output, and what it takes, a Sink by target."""
    options: tuple = ()
    needed: tuple = ()
    known_by: tuple = (':device',)
    left_out: dict = field(default_factory=dict)
    entries: str = ''     # the option under which a declaration writes its own entries, such as :out
    words: tuple = ()     # what such an entry may say behind its type
    delivers: object = delivers_nothing
    takes: object = lambda tree: {}
    content: object = None        # of a source from a file (87-files): function(tree) -> what a line of the script says stands in it, None for an expression that the run computes; ValueError where it's not written so


DEVICES = {}              # name of a kind of device -> Kind (72-sources, 86-devices)
SOURCES = []              # functions(trees) -> {target: Sink} for what no device takes: the outputs for a picture (86-devices)


def is_device(node):
    """Does this declaration bring a device, not an Output of a Venue?"""
    return node is not None and node.items[0].text in DEVICES


def own_entries(tree):
    """The entries a declaration of a device names itself, under :out or :in; () for a kind that leaves none to it, None
    where they are missing (W5 in ADR-0124) or one is not written as an entry."""
    kind = DEVICES[tree.items[0].text]
    vector = option(read_parts(tree, 1)[1], kind.entries)
    if not kind.entries:
        return ()
    if not (isinstance(vector, Seq) and vector.open == '['):
        return None
    found = tuple(entry_of(item, kind.words) for item in vector.items)
    return None if None in found or any(is_events(e) and e.get(':init') is not None for e in found) else found


def unfinished(tree):
    return own_entries(tree) is None


def holes_in_entries(facts):
    """Notes the holes in the entries of the devices: an entry is no expression, also where its name is that of a form (HOLE-02)."""
    for hole in [h for d in facts.notes.get('devices', []) for e in own_entries(d) or () for h in holes_beside(e.node.items[1:], ())]:
        if hole not in facts.notes.get('holes', []):
            facts.note('holes', hole)


AFTER.insert(0, holes_in_entries)                     # before anything asks for the types; holes_in_declarations stops there


@dataclass(frozen=True)
class Sink:
    """What a program gives something to beside the outputs of its islands."""
    node: object          # the declaration, or the Output of a Venue
    what: str             # 'image', 'sound' and 'light' are given with output, 'messages' with send
    entry: object = None  # of a device that names its lamps, the entry of this one


class Shown(str):
    """The target of an output among the effects of a tick."""


def heads_in(facts):
    if 'island-heads' not in facts.notes:
        facts.notes['island-heads'] = island_heads(facts.top)
    return facts.notes['island-heads']


def shows(target, facts):
    """Is this an output for a picture, sound or light?"""
    return target in heads_in(facts).sinks and heads_in(facts).sinks[target].what != 'messages'


def declaration_of(name, facts):
    """The first declaration of this name (declaring)."""
    return next((t for t in declaring(facts.top) if text_of(t.items[1]) == name), None)


NO_PAIRS = []             # the kinds of declarations the model knows that are not written as pairs of a keyword and its value (95-timeline)


def of_known_kind(name, facts):
    """Does a declaration of a kind the model knows have this name, written as one or, for a Venue, with its Outputs? At
    any other it stops already (box library)."""
    found = declaration_of(name, facts)
    written = found is not None and (read_parts(found, 1) is not None or found in facts.notes.get('venues', [])
                                     or found.items[0].text in NO_PAIRS)
    return written and len(found.path) == 1 and found.items[0].text in SCANNERS and found.items[0].text not in LIBRARY_RECORDS.keys() - DEVICES.keys()


def named_targets(facts):
    """(form, target, how) for each place that names a target: a send, unless to an output of its own island (PORT-36),
    an output, and :to at an output of an island."""
    own = [id(node) for node, head in facts.notes.get('own-sends', [])]
    out = [(node, target, 'send') for node, target in facts.notes.get('sends', []) if id(node) not in own]
    out += [(node, text_of(node.items[1]), 'output') for node in facts.notes.get('outputs', [])]
    return out + [(e.node, text_of(e.get(':to')), ':to') for node in facts.notes.get('islands', [])
                  for e in entries(island_head(node), ':out') if e.get(':to') is not None]


def sends_to_none(facts, where):
    """The sends to a declaration that takes no message and is no output either: where they stand, 'defisland' for the
    body of an island, 'defop' for that of an operator, None for an expression of main."""
    for node, target, how in named_targets(facts):
        unit = text_of(facts.top[node.path[0]].items[0])
        unit = unit if unit in ('defisland', 'defop') else None
        if how == 'send' and unit == where and of_known_kind(target, facts) and target not in heads_in(facts).sinks:
            yield node, target
```

![[PORT-44]]

![[PORT-52]]

![[NR-156]]

![[PORT-45]]

![[PORT-46]]

![[PORT-47]]

![[PORT-48]]

![[PORT-49]]

![[PORT-50]]

![[PORT-51]]

## Controls und die Island `show`

![[PORT-24]]

![[PORT-27]]

![[PORT-25]]

![[PORT-26]]

![[NR-137]]

![[PORT-41]]

![[NR-75]]

![[PORT-29]]

![[PORT-37]]

![[PORT-38]]

![[PORT-39]]

Ebenso umgebungsfrei ist der Vorgabewert eines benannten Parameters ([[DEFOP-38]]); der Prüfer meldet ihn mit `E-FREI-01`, an ihm selbst, in seinen Delegates, in dem, was er aufruft, und in einem Operator, den er als Funktionswert nennt.

```python
def defaults(facts):
    """(the defop, the default) for each named parameter with a default (DEFOP-30)."""
    for node, b in facts.notes.get('defops', []):
        parts = defop_parts(node)
        both = param_parts(parts[1]) if parts is not None else None
        for word, p in (both[1] if both is not None else []):
            if len(p.items) == 4:
                yield node, p.items[3]


@rule('DEFOP-38')
def default_free(facts):
    """A default reads nothing, holds no state and does not act: not in itself and its delegates, not in what it calls
    and not in an operator it names as a function value (kern 3 Nr. 1)."""
    places = environment_places(facts)
    defops = meant_operators(facts)
    for node, default in defaults(facts):
        named = [defops[id(u.binding)] for u in facts.uses if id(u.binding) in defops and lies_in(u.path, default.path)]
        if any(lies_in(p, default.path) for p in places) or any(in_body(d, places, facts) for d in named):
            yield Finding('E-FREI-01', default.line, f'der Vorgabewert {text_of(default)} ist nicht umgebungsfrei')
```

![[NR-73]]

![[PORT-30]]

![[PORT-28]]

## Events im Körper eines `every-when`

Events im Körper eines `every-when` zu lesen ist ein Fehler ([[EVERY-09]] bis [[EVERY-11]]). Der Prüfer sucht im Körper, in den Operatoren, die er aufruft, und in den Funktionen, deren Namen er liest (`reached` in [[52-defop]]), nach einem Leser, der Events liest, und nach einem Namen, der für Events steht: einem Eingang mit Events, einem Namen, den ein `let` außen an Events bindet, und einem Namen, der für einen solchen Namen steht. Was die Art eines Ausdrucks ist, sieht das Modell zuerst an seiner Form: Ein Leser liest Events, wenn sein Port Events hat oder er `:read :all` sagt. Ein `if` und ein `match` haben Events, wenn ein Zweig sie hat, ein `let`, wenn sein Körper sie hat, ein Name eines Musters hat keine, wenn der Wert, auf den das `match` blickt, keine hat, und an jedem anderen Aufruf, der Events bekommt, sagt es sein Typ ([[54-types]]): `count` rechnet sie zu einer Zahl (kern 5.3), `first` gibt eines von ihnen ([[COLL-74]]). Wo der Prüfer den Typ nicht kennt oder die Events in einem anderen Wert stecken, wie in `(Some es)`, hält das Modell an, wenn ein `every-when` den Aufruf liest (Kasten `signatures` in [[20-expressions]]).

Einem Namen folgt er zu einem `let`, nicht zu einer Methode, die in einer Instanz `let` heißt; das Interface kennt hier nur die Bibliothek:

```fuga clean open=library
(instance L T (let [a b w] a))
1
```

```python
def all_read(pairs):
    how = option(pairs, ':read')
    return how is not None and is_keyword(how) and how.text == ':all'


def reads_port(node, facts):
    """Is this a read of a port, and no call of what a binding calls port (LET-08)?"""
    return any(node is read for read in facts.notes.get('port-reads', []))


def events_read(node, heads):
    """Does this read of a port give events?"""
    (q, n), pairs = read_parts(node, 2)
    entry = output_of(heads, q.text, n.text)
    return entry is not None and (is_events(entry) or all_read(pairs))


def either(found):
    return True if True in found else None if None in found else False


def has_events(node, facts, heads, seen=()):
    """True if the value of this expression is events, False if it is not, None if the model does not see it."""
    if unchecked(node, facts):
        return False                                     # like a hole (FIND-03, FIND-12)
    head = node.items[0].text if is_call(node) else None
    if reads_port(node, facts):
        return events_read(node, heads)
    if is_name(node):
        b = next((u.binding for u in facts.uses if u.path == node.path), None)
        found = False if b is None else bound_events(b, facts, heads, seen)
        return False if found is None and out_of_a_hole(node, b, facts, heads, seen) else found
    if head == 'if':
        return either([has_events(x, facts, heads, seen) for x in node.items[2:]])
    if head == 'match':
        return either([has_events(pair.items[1], facts, heads, seen) for pair in node.items[2:]])
    if head == 'let':
        return has_events(node.items[-1], facts, heads, seen)
    if not is_call(node) or all(has_events(x, facts, heads, seen) is False for x in node.items[1:]):
        return False
    typ, hangs = resolved(typing(facts).types.get(node.path, ANY)), typing(facts).hangs
    if node.path in hangs and (is_blank(node.items[0]) or any(
            hangs.get(x.path) is hangs[node.path] and has_events(x, facts, heads, seen) is False for x in node.items[1:])):
        return False                                     # only a hole says its type: a function there, or an argument of the same type (TYPE-35)
    if typ == ANY or not isinstance(typ, Con) or typ.name != 'Events' and '(Events' in show_type(typ):
        return None                                      # also a value with events in it, such as (Some es)
    return typ.name == 'Events'


def out_of_a_hole(node, b, facts, heads, seen):
    """Is this an element of what a for-each goes over, and nothing but a hole says of which type? It may be none that holds events."""
    owner = tree_at(facts, b.place)
    return node.path in typing(facts).hangs and is_call(owner) and owner.items[0].text == 'for-each' and all(
        has_events(c, facts, heads, seen) is False for name, c in each_parts(owner)[0])


def bound_events(b, facts, heads, seen):
    """Is the value of a name events: an input with events, a name a let binds to events, a defop that gives events?"""
    entry = next((e for i, e in facts.notes.get('inputs', []) if i is b), None)
    owner = tree_at(facts, b.place)
    if entry is not None:
        return is_events(entry) or all_read(entry.options)
    if b in seen:
        return False                                     # back on its own way, as through (prev n 0) to n: no events but what the rest gives
    if unchecked(owner, facts):
        return False                                     # like a hole (FIND-12)
    head = owner.items[0].text if is_call(owner) else None   # a branch of a match has its pattern first
    if bound_by_let(b, facts):
        return has_events(let_parts(owner)[1][b.index], facts, heads, seen + (b,))
    if head == 'defop' and b.index is None:
        return text_of(defop_parts(owner)[2]).startswith('(Events')
    looked_at = [m.items[1] for m in facts.notes.get('matches', []) if any(x.path == b.place for x in m.items[2:])]
    return False if any(has_events(x, facts, heads, seen) is False for x in looked_at) else None   # a name of a pattern


@rule('EVERY-11')
def events_in_every_when(facts):
    heads = island_heads(facts.top)
    names = [tree_at(facts, u.path) for u in facts.uses if u.binding is not None]
    fired = facts.notes.get('fired-reads', [])            # (fired? t) reads the events of a trigger (SRC-20)
    if not fired and not any(has_events(n, facts, heads) for n in facts.notes.get('port-reads', []) + names):
        return                                           # where nothing gives events, no every-when reads them
    for w in facts.notes.get('every-whens', []):
        places = reached([e.path for e in w.items[2:]], facts)
        found = [has_events(n, facts, heads) for n in facts.notes.get('port-reads', []) + names
                 if any(lies_in(n.path, p) for p in places)] + [True for n in fired if any(lies_in(n.path, p) for p in places)]
        if True in found:
            yield Finding('E-TAKT-01', w.line, 'im Körper eines every-when liest der Tick Events; sammle sie außen')
        elif None in found:
            leave_open(facts, 'signatures', f'ob der Körper des every-when in Zeile {w.line} Events liest')
```

Über Events ist jeder solche Zustand ein Fehler ([[EACH-31]], [[EACH-32]]), auch mit `:key`. Ob eine Sammlung Events sind, sagt der Text, wo der Prüfer ihm folgen kann: an einem Leser, am Namen eines Eingangs oder eines `let`, an den Zweigen eines `if` oder `match`, am letzten Ausdruck eines `let` und an der Sammlung eines `for-each` ([[EACH-03]]). An allem anderen, auch an einem Feld, sagt es der Typ ([[54-types]]), und wo der Prüfer ihn nicht kennt, hält das Modell an (Kasten `signatures` in [[20-expressions]]). Sagt ihn erst ein Ausdruck in einem Loch (`hangs` in [[54-types]]), ist das kein Fehler, und das Modell hält nicht an ([[TYPE-35]]); wo ein Aufruf aber neben dem Loch Events nimmt und nicht vom Typ eines seiner anderen Argumente ist, sieht es das nicht und hält an. Eine falsch geschriebene Form sagt es nicht und gibt keinen Befund ([[FIND-12]]). Mehrere Zustände in einer Zeile sind für jede der zwei Regeln ein Befund.

```python
def shows_events(node, facts, seen=()):
    """Are the elements of this collection events: True, False, or None where neither the text nor its type shows it?"""
    heads, head = island_heads(facts.top), node.items[0].text if is_call(node) else None
    if unchecked(node, facts):
        return False                                     # like a hole (FIND-03, FIND-12)
    if reads_port(node, facts):
        return events_read(node, heads)
    if head == 'if':
        return either([shows_events(x, facts, seen) for x in node.items[2:]])
    if head == 'match':
        return either([shows_events(b.items[-1], facts, seen) for b in node.items[2:]])
    if head == 'let':
        return shows_events(node.items[-1], facts, seen)
    if head == 'for-each':
        return either([shows_events(each_parts(e)[0][0][1], facts, seen) for e in facts.notes['for-eachs'] if e.path == node.path])
    b = next((u.binding for u in facts.uses if u.path == node.path and '.' not in node.text), None)      # a field has a type of its own
    if b is not None and bound_by_let(b, facts) and b not in seen:
        return shows_events(let_parts(tree_at(facts, b.place))[1][b.index], facts, seen + (b,))
    typ = resolved(typing(facts).types.get(node.path, ANY))
    if typ != ANY:                                       # one that nothing fixes is that of a fn nobody uses (FN-08)
        return isinstance(typ, Con) and typ.name == 'Events'
    beside = node.path in typing(facts).hangs or any(lies_in(hole.path, node.path) for hole in facts.notes.get('holes', []))
    return False if beside and has_events(node, facts, heads) is False else None      # a hole does not say it, and that is no fault (TYPE-35)


def over_events(states, facts):
    """The findings at these states, functions(for-each, facts) -> [(line, what)], in the body of a for-each over events."""
    found = {}
    for node in facts.notes.get('for-eachs', []):
        there, events = states(node, facts), either([shows_events(c, facts) for name, c in each_parts(node)[0]])
        if events:
            found.update(there)
        elif there and events is None:
            leave_open(facts, 'signatures', f'ob die Sammlung des for-each in Zeile {node.line} Events sind')
    return [Finding('E-ZUSTAND-01', line, f'Zustand im Körper eines for-each über Events: {what}. Events leben einen Tick; '
                                          'sammle sie mit fold in eine Liste im prev') for line, what in found.items()]


@rule('EACH-31')
def prev_over_the_events(facts):
    return over_events(lambda node, facts: state_in(node, facts)[0], facts)


@rule('EACH-32')
def state_over_the_events(facts):
    return over_events(lambda node, facts: state_in(node, facts)[1], facts)
```

`f` rechnet Events zu einer Zahl; das sagt der Typ des Aufrufs `(f es)`:

```fuga clean value=0,2,2
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(let [f (fn [x] (count x))
      es (port takt e)
      n (f es)]
  (every-when true n))
```

Ein Leser, der nicht so geschrieben ist, wie das Kapitel ihn liest, hat eine Art, die das Modell nicht sieht, auch wo ein `let` ihn an einen Namen bindet; dort hält es an wie am Leser selbst (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures
(let [s (port w)]
  s)
```

Ein Name steht für Events, wenn gibt, woran das `let` ihn bindet: ein `if` oder ein `match`, dessen Zweige Events geben ([[EVERY-11]]), oder ein `let`, dessen Wert Events sind:

```fuga finding=E-TAKT-01@3
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(let [es (if true (port takt e) (port takt e))]
  (every-when true (count es)))
```

```fuga finding=E-TAKT-01@3
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(let [es (let [k 1] (port takt e))]
  (every-when true (count es)))
```

Ein `if`, dessen Zweige keine Events geben, gibt keine, auch wenn ein Zweig einen Namen liest, den nichts bindet; ein Operator gibt Events nur, wenn sein Typ es sagt. Gelesen werden die Events hier außerhalb des `every-when`. Das Programm liest `tick-rate`, und `(count (port takt e))` ist nicht klein, hat aber keine Rate, denn `takt` sendet an `e` nur `1`; `check` gibt dort keinen Hinweis ([[INCR-28]], [[INCR-36]]), und `x` ist in jedem Tick das `tick-rate` von `main`:

```fuga clean value=60.0,60.0,60.0
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defisland zaehler :tick 60 :out [(n Int :init 0)] (send (count (port takt e)) -> n))
(let [x (if true tick-rate 1.0)]
  (every-when true x))
```

```fuga clean value=1,3,3
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defop f [] -> Int 1)
(+ (count (port takt e)) (every-when true (f)))
```

Ein Name, dessen Wert über sein `prev` auf ihn selbst zurückblickt, gibt auf diesem Weg keine Events; er gibt sie nur, wo der Rest seines Werts sie gibt. So zählt ein `every-when` die Auslösungen eines Triggers, beim ersten Lauf und in den Ticks 4 und 8 ([[EVERY-02]], [[SRC-20]]):

```fuga clean value=1,1,1,2,2,2,2,3
(Trigger tap)
(every-when (fired? tap)
  (let [n (+ (prev n 0) 1)] n))
;; @ 4 tap
;; @ 12 tap
```

Die Typen der Parameter liest der Prüfer nicht (Kasten `signatures`). Ob `x` Events trägt, weiß er also nicht, auch nicht in einem Zweig eines `if`:

```fuga clean open=signatures
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defop g [(x Int)] -> Int
  (let [y (if true x 0)] (every-when true y)))
(+ (count (port takt e)) (g 1))
```

Ein Leser, der nicht so geschrieben ist, wie das Kapitel ihn liest, gilt wie ein Loch ([[FIND-12]]); über ihm meldet der Prüfer weder Zustand aus Nachrichten noch Zustand über Events:

```fuga clean open=signatures
(Pen stift)
(let [s (+ (prev s 0) (count (port stift)))]
  s)
```

```fuga clean open=signatures
(for-each [e (port takt)]
  (let [s (+ (prev s 0) 1)] s))
```

Ebenso über einen Namen, den ein `let` an ihn bindet:

```fuga clean open=signatures
(Pen stift)
(let [es (port stift pen pen)
      s (+ (prev s 0) (count es))]
  s)
```

## Zustand aus Nachrichten von außen

Logik mit Zustand über Nachrichten von außen steht auf oberster Ebene einer Island auf dem Raster (kern 7 Nr. 11); in einem Zweig oder im Bildtakt gibt `check` einen Hinweis ([[ISLAND-37]] bis [[ISLAND-39]] in [[60-islands]]). Von außen kommen die Events eines Geräts ([[72-sources]]); eine Island des Programms, `main` und `show` mit ihren Controls und Triggern sind keine Quelle von außen. Andere Deklarationen wie `WebSocket` oder `Tracker` kennt das Modell nicht und hält vorher an (Kasten `library`).

Der Prüfer sucht die Stellen, an denen Events von außen in die Rechnung kommen: einen Leser einer solchen Quelle, den Namen eines Eingangs, der von einer liest, einen Namen, den ein `let` an einen solchen Wert bindet, und einen Aufruf, dessen Operator oder Funktion eine solche Stelle erreicht (`reached` in [[52-defop]]). Ein `if` und ein `match` geben Events von außen, wenn einer ihrer Zweige es tut. Wie bei [[EVERY-11]] sieht das Modell die Art eines Ausdrucks sonst nur an seiner Form; wo ein Name an einen Aufruf gebunden ist, der Events bekommt, oder an eine andere Form um sie herum, etwa ein `let`, sieht es sie nicht. Steht eine Stelle in der Bindung eines Namens, dessen Zelle ein `prev` liest, rechnet sie Zustand aus Nachrichten von außen, und mit ihr der Aufruf jedes Operators, in dessen Körper sie steht. Den Hinweis gibt `check` an jeder solchen Stelle, die in einem Zweig steht (`branch_between` in [[ENTER-09]]) oder in einer Island im Bildtakt, also auch in `main`. Wo das Modell an einer solchen Stelle nicht sieht, ob Events von außen kommen, hält es an (Kasten `signatures` in [[20-expressions]]).

```python
def sent_from_outside(sender, heads):
    """Is this sender a source outside the program: a device it declares, and no island of it (ISLAND-38)? An island whose
    head has a fault and a name nothing declares are like holes (FIND-12)."""
    return sender in heads.devices and sender not in heads


def outside_events(node, facts, heads, seen=()):
    """True if the value of this expression is events from outside, False if not, None if the model does not see it."""
    if unchecked(node, facts):
        return False                                     # like a hole (FIND-03, FIND-12)
    head = node.items[0].text if is_call(node) else None
    if reads_port(node, facts):
        return events_read(node, heads) and sent_from_outside(read_parts(node, 2)[0][0].text, heads)
    if is_name(node):
        b = next((u.binding for u in facts.uses if u.path == node.path), None)
        return False if b is None or b in seen else bound_outside(b, facts, heads, seen + (b,))
    if head == 'if':
        return either([outside_events(x, facts, heads, seen) for x in node.items[2:]])
    if any(n is node for n in facts.notes.get('matches', [])):
        return either([outside_events(pair.items[1], facts, heads, seen) for pair in node.items[2:]])
    if head in ('count', 'control', 'fn') or not is_call(node):
        return False
    if any(outside_events(x, facts, heads, seen) is not False for x in node.items[1:]):
        return None
    return reads_outside(node, facts, heads, seen) and gives_events(node, facts)


def let_value(b, facts):
    """The expression a let binds to this name; None if another form binds it."""
    owner = tree_at(facts, b.place)
    if is_call(owner) and owner.items[0].text == 'let' and b.index is not None:
        return let_parts(owner)[1][b.index]
    return None


def bound_outside(b, facts, heads, seen):
    """Is the value of a name events from outside: an input that reads them, a name a let binds to them?"""
    entry = next((e for i, e in facts.notes.get('inputs', []) if i is b), None)
    if entry is not None:
        sender = input_source(heads, island_head(tree_at(facts, b.place)).name.text, entry)[0]
        return (is_events(entry) or all_read(entry.options)) and sent_from_outside(sender, heads)
    value = let_value(b, facts)
    return False if value is None else outside_events(value, facts, heads, seen)


def gives_events(node, facts):
    """Does this call give events: a defop whose type says so; of a fn the model does not see it."""
    defop = next((d for call, d in operator_calls(facts) if call is node), None)
    return None if defop is None else text_of(defop_parts(defop)[2]).startswith('(Events')


def event_places(facts):
    """Every reader of a port and every name that means a binding."""
    return facts.notes.get('port-reads', []) + [tree_at(facts, u.path) for u in facts.uses if u.binding is not None]


def reads_outside(node, facts, heads, seen=()):
    """Does this call reach events from outside: in the body of the defop it calls, or of the fn whose name is its head?
    None if the model does not see it."""
    use = next((u for u in facts.uses if u.path == node.items[0].path), None)
    called = [d.path for call, d in operator_calls(facts) if call is node]
    called += [fn.path for fn, owner in facts.notes.get('fns', []) if owner is not None and use is not None and use.binding is owner]
    places = reached(called, facts)
    return either([outside_events(n, facts, heads, seen) for n in event_places(facts) if any(lies_in(n.path, p) for p in places)])


def cell_bindings(facts):
    """The expressions a let binds to the names whose cell a prev reads."""
    out = []
    for p in facts.notes.get('prevs', []):
        b = p.target.binding if p.target is not None else None
        value = let_value(b, facts) if b is not None else None
        out += [value.path] if value is not None else []
    return out


NATIVE_STATE = []         # functions(facts) -> [(form, events)]: the forms of later chapters that hold state from events, with those events (87-files)


def outside_state(facts, heads):
    """(the expressions that compute state from messages from outside, those of which the model does not see it)."""
    cells = cell_bindings(facts)
    found, unclear = [], []
    for n, events in [entry for state in NATIVE_STATE for entry in state(facts)]:
        got = outside_events(events, facts, heads)
        found += [n] if got else []
        unclear += [n] if got is None else []
    for n in event_places(facts) + [call for call, head in facts.notes.get('calls', [])]:
        if any(lies_in(n.path, c) for c in cells):
            got = outside_events(n, facts, heads) if not is_call(n) or reads_port(n, facts) else reads_outside(n, facts, heads)
            found += [n] if got else []
            unclear += [n] if got is None else []
    for group in (found, unclear):
        grown = True
        while grown:
            more = [call for call, d in operator_calls(facts) if not any(call is m for m in found + unclear)
                    and any(lies_in(n.path, d.path) for n in group)]
            group += more
            grown = bool(more)
    return found, unclear


def hinted_place(node, facts):
    """Does this expression stand in a branch of an if or a match, or in an island on the display clock, main included?"""
    unit = facts.top[node.path[0]]
    if branch_between(unit, node, facts, stairs=True):
        return True
    if is_call(unit) and unit.items[0].text == 'defisland':
        return clock_written(island_head(unit).get(':tick')) == ('display',)
    return any(unit is t for t in expressions(facts.top))


@rule('ISLAND-37')
def outside_state_hint(facts):
    if not facts.notes.get('devices'):
        return                                           # only a device sends from outside (72-sources, 86-devices)
    found, unclear = outside_state(facts, island_heads(facts.top))
    for n in unclear:
        if hinted_place(n, facts):
            leave_open(facts, 'signatures', f'ob der Ausdruck in Zeile {n.line} Events von außen liest')
    for n in found:                                      # each place once, also several in a line (FIND-06)
        if hinted_place(n, facts):
            yield Finding('W-HINWEIS-20', n.line, 'Zustand aus Nachrichten von außen in einem Zweig oder im Bildtakt; er gehört auf die oberste Ebene einer Island auf dem Raster')
```

## Der Lauf der Islands

Eine Nachricht, wie der Lauf sie trägt, hat außer Sender, Tick, Nummer und Sendezeit ([[60-islands]]) einen Port, einen Wert und den Augenblick, in dem sie abgeht: das Ende des Ticks, der sie sendet ([[ISLAND-07]]). Im Modell ist es zugleich sein Beginn, wenn das Drehbuch nicht sagt, dass er eine Weile rechnet ([[LAG-34]]).

```python
@dataclass(frozen=True)
class Letter:
    message: object       # Message: sender, tick, number, send time
    port: object          # the output of the sender; of show, the control, the trigger or (island, input) (72-sources)
    value: object
    leaves: tuple         # the moment at which it leaves: when the tick that sends it ends (Clock.leaves)
```

Was das Drehbuch vom Rechner sagt, liest [[68-lag]]: wann er stillsteht, welcher Tick wie lange rechnet und wie viele Bilder seine Schirme zeigen. Wie sich der Takt einer Island damit ändert, sagt `PACED`.

```python
@dataclass
class Host:
    """What the script says of the computer, for all versions of a run (68-lag)."""
    stands: list = field(default_factory=list)      # (island, None for all, from, to): when it computes nothing
    takes: list = field(default_factory=list)       # (island, from, how long): its next tick from then on computes for so long
    screens: list = field(default_factory=list)     # (time, output, how many pictures a second its screen shows from then on)


PACED = []                # the function(islands, name, clock) that gives the clock of an island as the computer keeps up with it (68-lag)
HOST_LINES = {}           # the word by which a line of the script says something of the computer -> (function(the name before it, the rest, the program) -> the value of the line, ValueError where it is not written so; function(islands, line), told of it as a run begins) (68-lag)
```

Was die Islands eines Programms teilen, während sie laufen: das Programm, die Köpfe der Islands, die Controls, was jeder Fader tut, das Drehbuch ([[72-sources]]), was bisher gesendet ist, je Sender und Port nach der Sendezeit, welche Ticks einer Island vor einem Swap ihre Nachrichten schon gelesen haben, in welchem Tick jede Island im Lauf zuerst rechnete ([[75-identity]]), was in die `Stored` gespeichert ist und was sie beim Beginn des Laufs hielten ([[65-stored]]), und welche `every-when` nach einem Swap einmal laufen ([[69-swap]]). Welcher Tick einer Island eine Nachricht liest, sagt ihre Uhr ([[ISLAND-32]], [[ISLAND-33]]); Events an eine Island im Sample-Takt gehen ohne `:offset` eine Blocklänge später ([[ISLAND-33]]); ihren eigenen Ausgang liest sie wie mit Blöcken von einem Sample ([[ISLAND-36]]).

```python
@dataclass
class Islands:
    trees: list
    heads: dict           # name -> the head of each island written in the program
    controls: list        # the declarations (Control name …) on the top level
    faders: dict          # control -> {tick of show: value} from which on the fader stands there
    letters: dict = field(default_factory=dict)     # (sender, port) -> its letters, by their send time
    script: list = field(default_factory=list)      # the lines of the script, each with its value (72-sources)
    shown: dict = field(default_factory=dict)       # control -> the value show computed of it last (72-sources)
    held: dict = field(default_factory=dict)        # place -> the value of an expression of a declaration, computed once (72-sources)
    arrivals: dict = field(default_factory=dict)    # (letter, receiver, what is written behind :offset) -> the tick of the receiver that reads it
    offsets: dict = field(default_factory=dict)     # (receiver, sender, port) -> what its readers wrote behind :offset (own_offset)
    earlier: dict = field(default_factory=dict)     # island -> (its next Turn in the version before the swap, its first tick in this one, the time of the swap) (69-swap)
    starts: dict = field(default_factory=dict)      # (island, FIRST) -> its first tick in the run (75-identity)
    saves: list = field(default_factory=list)       # a Letter for each Save, its port the name of the Stored (65-stored)
    kept: dict = field(default_factory=dict)        # name of a Stored -> what it held when the run began (65-stored)
    forced: dict = field(default_factory=dict)      # island -> the places of each every-when that runs once after a swap, in each instance and element (69-swap)
    resized: dict = field(default_factory=dict)     # island -> {cell: its rasters of before a swap that changed the size in its start value, with the sizes there} (69-swap)
    computed: dict = field(default_factory=dict)    # island -> {cell: the tick that computed its value, by its begin and its number} (69-swap)
    walls: list = field(default_factory=list)       # (time, WallTime, time zone) for each line of the script that sets the wall clock (74-time)
    present: dict = field(default_factory=dict)     # device -> is it there when the run begins (72-sources)
    since: dict = field(default_factory=dict)       # device -> the time since which it stands in the program (65-stored, 86-devices)
    loaded: dict = field(default_factory=dict)      # source from a file -> what stood in it when the run began (72-sources, 87-files)
    went: dict = field(default_factory=dict)        # (sender, port) -> what went out there last, also before a restart (98-finite)
    late: dict = field(default_factory=dict)        # (tick of show, film or folder, picture) -> the picture that stands instead, None for none (87-files)
    given: dict = field(default_factory=dict)       # target of a Sink -> [(time, value)] for what the ticks gave it (86-devices)
    desk: object = None                             # what show holds of the cue lists (99-cues)
    host: object = field(default_factory=Host)      # what the script says of the computer (68-lag)
    busy: dict = field(default_factory=dict)        # the place of an entry in Host.takes -> (island, moment of the tick it means, when this one ends) (68-lag)
    unordered: list = field(default_factory=list)   # (time, island): from then on every other island may have to wait for this one (box lag-order)
    coming: dict = field(default_factory=dict)      # island -> Clock.swap, once the next version is known (65-stored)
    display: object = DISPLAY                       # the clock of main and of each island on the display clock (68-lag)
    now: int = 0                                    # the show time at which this version begins to run
    last: dict = field(default_factory=dict)        # island -> the time of the tick it computed last (ISLAND-27)

    def clock(self, name):
        return PACED[0](self, name, DISPLAY if name == 'main' else SHOW if name == 'show' else clock_of(self.heads[name]))

    def post(self, letter):
        there = self.letters.setdefault((letter.message.sender, letter.port), [])
        at = len(there)
        while at and there[at - 1].message.sent > letter.message.sent:
            at -= 1
        there.insert(at, letter)
        self.went[(letter.message.sender, letter.port)] = letter.value

    def arrival(self, letter, turn, offset):
        """The tick of the turn's island that reads the letter, offset being what is written behind :offset (own_offset).
        What the version before a swap has read lies as many ticks back as it did there; the first tick reads the rest."""
        key = (letter, turn.name, offset)
        if key not in self.arrivals:
            sender = letter.message.sender
            at = arrival(own_clock(turn, sender), letter.message.sent, letter.leaves, own_offset(turn, sender, offset))
            fresh = True
            if turn.name in self.earlier:
                before, first, swapped = self.earlier[turn.name]
                offset = before.islands.offset_there(letter, turn.name, offset)
                was = before.islands.arrival(letter, before, offset) if letter.leaves[1] < swapped else before.k      # no version reads what a later one sends
                fresh = was >= before.k
                at = max(at, first) if fresh else first - before.k + was
            self.arrivals[key] = turn.clock.next_run(at) if fresh else at      # what is left out reads nothing (LAG-05)
        return self.arrivals[key]

    def offset_there(self, letter, name, offset):
        """What the island of this name wrote behind :offset where it read such a letter in this version, now that the
        next one reads it with this offset: the same, or the only one there was (box offsets)."""
        there = self.offsets.get((name, letter.message.sender, letter.port), {offset})
        if offset not in there and len(there) > 1:
            raise Unspecified('offsets', f'{name} las {letter.port} vor dem Swap mit verschiedenem :offset')
        return offset if offset in there else min(there)
```

Ein Tick einer Island ist für `tick` ([[TICK-01]]) ein `Turn`: welche Island ihn rechnet, ihre Uhr, `tick-dt` in diesem Tick und was sie liest. Zu Beginn gibt er dem Körper die Namen der Eingänge ([[PORT-20]]), und am Ende schreibt er zu jeder Zelle, die er gerechnet hat, auf, dass er es war, und streicht, was der Swap sich über die Bilder in einer Zelle gemerkt hat, die neu begonnen hat; beides braucht nur der Swap ([[SWAP-67]], [[SWAP-64]]). Rechnet `main` allein, wie die Treiber es tun, hat sie keinen Eingang und bekommt keine Nachricht; ihre Ticks zählt dann niemand, und ihr `tick-dt` ist in jedem Tick die Periode der Anzeige ([[ISLAND-23]]).

```python
@dataclass
class Turn:
    name: str
    k: int                # the number of the tick; None for main alone
    clock: object
    lapse: object         # Lapse: the time since the last tick the island computed (44-every-when)
    body: object = None   # what it computes; None: the expressions on the top level
    head: object = None   # the head of its defisland; None for main
    islands: object = None

    def enter(self, env, run):
        """What the names in the body stand for: the inputs, and around them what the head and the operators see (PORT-20)."""
        inside = Env(dict(env.values), dict(env.places))
        for e in entries(self.head, ':in') if self.head else ():
            word, place = e.node.items[0].text, self.head.name.path      # the cell of an input belongs to its island (PREV-02)
            inside.values[word] = kept_in((place, word), tried(read_entry, self, e, env, run), run)
            inside.places[word] = place
        return inside

    def leave(self, run):
        if self.islands:                                  # a tick of main that runs alone keeps nothing for a swap
            tick = self.clock.begins(self.k), self.k      # the ticks of a block begin together
            self.islands.computed.setdefault(self.name, {}).update(dict.fromkeys(run.fresh, tick))
            waits = self.islands.resized.get(self.name, {})
            for cell in [c for c in waits if any(lies_in(c[0], part) for part in run.anew)]:
                del waits[cell]                           # it begins anew, and what lay there at the swap is gone (SWAP-64)


ALONE.append(Turn('main', None, DISPLAY, Lapse(*3 * [DISPLAY.time(1)])))
```

```pycon
>>> tick(read('tick-rate'), {})[0]
60.0
```

Die Islands laufen in der Zeit der Show: Zu jeder Zeit, zu der ein Tick einer Island beginnt, beginnen alle Ticks, die dann beginnen; dann rechnen sie, die Ticks eines Blocks nacheinander, und was sie senden, geht ab ([[60-islands]]). Jede Island rechnet mit ihren eigenen Zellen ([[ISLAND-19]]). `run_islands` gibt, was die Island mit dem Namen `name` in ihren ersten Ticks rechnet, je Tick ihren Wert und ihre Wirkungen: von `main` den Wert des Programms, von jeder anderen Island den Wert ihres Körpers. Was eine Island an ihre Ausgänge sendet, geht als Nachricht ab, auch was `main` an ihre Ausgänge sendet ([[PORT-32]]); das legt das Modell zudem als Wirkung ab ([[62-effects]]). Ein Ausgang von `main` hat keinen Kopf, also kein `:init`, und seine Werte haben den Typ, den die Typprüfung ihnen gibt ([[PORT-34]]). Nach jedem Tick sagt `compute` jeder Funktion in `TOLD`, was der Tick getan hat; so legt [[65-stored]] jedes `Save` ab. `next_instant` rechnet die Ticks, die zur nächsten Zeit beginnen; ein Lauf über Neustart und Swap ([[65-stored]]) rechnet mit ihm weiter.

```python
import itertools

TOLD = []                 # functions(islands, name, k, effects) told what a tick of an island did (65-stored)
SHOW_SENDS = []           # the function(islands, k) that gives what show sends in tick k: (port, value) each (72-sources)
SCRIPT_READ = []          # functions(islands) told after those of BEGUN, once the script is read, and again where a last tick before a swap is known (68-lag)
BEGUN = []                # functions(islands, text) told when the islands of a program begin, with its text where a run has it (72-sources)
SCRIPT_WORDS = {}         # a word of a line of the script that names no declaration -> (function(text) giving the value of the line, None where it writes none; function(islands, line) told of it when a run begins) (74-time)


def turn_of(islands, name, k, body):
    clock, head = islands.clock(name), islands.heads.get(name)
    return Turn(name, k, clock, lapse_of(clock, k, head, islands.last.get(name)), body, head, islands)


def input_of(islands, port):
    """The input of an island where show writes (island, input) as the port; None for any other port of show."""
    head = islands.heads.get(port[0]) if isinstance(port, tuple) else None
    return next((e for e in entries(head, ':in') if e.name.text == port[1]), None) if head else None


def compute(islands, name, k, cells, size=None):
    """Tick k of the island: its value, its cells afterwards and its effects; what it sends to its outputs leaves when it ends."""
    clock, turn = islands.clock(name), turn_of(islands, name, k, None)
    if name == 'show':
        value, effects, sent = None, [], [(port, v, None) for port, v in SHOW_SENDS[0](islands, k)]
    else:
        head = islands.heads.get(name)
        value, cells, sent = tick(islands.trees, cells, replace(turn, body=head.body if head else None), size)
        outputs, effects = {e.name.text: e for e in entries(head, ':out')} if head else islands.heads.main, []
    numbers = itertools.count()
    for port, v, line in sent:
        out = input_of(islands, port) if name == 'show' else not isinstance(port, Shown) and outputs.get(port)
        v = GUARD['sent'](turn, port, out, v) if out else v
        if v is None:                                     # nothing of it goes out (PORT-53, PORT-55)
            continue
        if name != 'show':
            effects.append((port, v, line))
        if name == 'show' or out:
            islands.post(Letter(Message(name, k, next(numbers), clock.sends(k)), port, v, clock.leaves(k)))
    for told in TOLD:
        told(islands, name, k, effects)
    islands.last[name] = clock.time(k)
    return value, cells, effects


def islands_of(trees, faders=None, text=None, **more):
    """The islands of a program at its start, the outputs of main with the types the typing gives them (PORT-34); with
    the text of the program, the script it writes (72-sources)."""
    islands = Islands(trees, island_heads(trees), [t for t in trees if is_call(t) and t.items[0].text == 'Control'], faders or {}, **more)
    islands.heads.main = main_outputs(trees, types_of(trees))
    for begun in BEGUN:
        begun(islands, text)
    for read_on in SCRIPT_READ:
        read_on(islands)
    return islands


def names_of(islands):
    """The islands that run: main, those the program writes, and show where it has controls, a script or cue lists."""
    return ['main'] + list(islands.heads) + (['show'] if islands.controls or islands.script or islands.desk else [])


def run_islands(trees, name, ticks, faders=None, size=None, text=None):
    islands = islands_of(trees, faders, text)
    names = names_of(islands)
    assert name in names, f'there is no island {name}'
    cells, done, seen = {n: {} for n in names}, {n: 0 for n in names}, []
    while len(seen) < ticks:
        seen += [(value, effects) for n, value, effects in next_instant(islands, cells, done, size) if n == name]
    return seen[:ticks]


def next_moment(islands, done, end=math.inf):
    """When the next tick of an island begins that it computes, of those due before `end` that the island knows by then (LAG-26): the time and, where several
    waited for it, when it was due (LAG-11); None if there is none. done says how many ticks each island has begun."""
    ahead = [(clock, clock.next_run(k)) for clock, k in ((islands.clock(n), k) for n, k in done.items())]
    return min((clock.moment(k) for clock, k in ahead if clock.known(k) < end), default=None)


def next_instant(islands, cells, done, size=None, end=math.inf):
    """The ticks that begin at the next time at which a tick begins, the islands in the order of their names, each
    with its cells and how many ticks it has begun: (island, value, effects) for each tick."""
    now = next_moment(islands, done, end)
    out = []
    for n in sorted(done):
        clock = islands.clock(n)
        while clock.moment(clock.next_run(done[n])) == now:
            if any(at <= now[0] and name != n for at, name in islands.unordered):
                not_modelled('lag-order', f'ob {n} nach dem Stillstand auf die übrigen Ticks einer Island wartet, die noch rechnet')
            done[n] = clock.next_run(done[n])
            value, cells[n], effects = compute(islands, n, done[n], cells[n], size if n == 'main' else None)
            out.append((n, value, effects))
            done[n] += 1
    return out


def island_values(text, name, ticks, faders=None):
    """The values of the first ticks of one island, with the faders of show and the script the text writes; the
    program is not checked."""
    return [value for value, _ in run_islands(read(text), name, ticks, faders, text=text)]


SCHEDULE.append(run_islands)
```
