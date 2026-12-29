---
type: chapter
title: "Wirkungen"
status: draft
date: 2026-12-10
needs:
  - "[[20-expressions]]"
  - "[[30-names]]"
  - "[[35-if]]"
  - "[[44-every-when]]"
  - "[[46-entered]]"
  - "[[48-for-each]]"
  - "[[50-fn]]"
  - "[[52-defop]]"
  - "[[53-purity]]"
  - "[[54-types]]"
  - "[[60-islands]]"
  - "[[61-ports]]"
---
# Wirkungen

Was eine Wirkung ist, wann sie geschieht und in welcher Folge. Ein Körper ist eine Folge von Ausdrücken; sein Wert ist der des letzten, und alle davor sind Wirkungen ([[LET-05]], [[LET-12]]). Was das für `main` heißt, sagen [[TICK-05]] und [[TICK-06]]; wie ein Tick die Nachrichten anderer Islands liest, sagt [[ISLAND-08]]. Die Sätze stehen in [[ADR-0041]].

Das Modell kennt den Typ `Unit` ([[20-expressions]]), `(nothing)`, `when`, `do`, `send`, `emit` und `output`. Ein Tick legt seine Wirkungen in der Folge ab, in der er sie rechnet, und gibt sie neben seinem Wert zurück ([[TICK-01]]). Ein `send` an einen Ausgang einer Island und an einen Ausgang von `main` rechnet es ([[61-ports]]); ein `output` und ein `send` an ein Gerät auch ([[61-ports]], [[86-devices]]); an `show` und `system` hält es an (die Kästen unten). Was ein Tick dort rechnet, zeigen Sitzungen mit `run_ticks`. Dass eine Wirkung verboten ist, wo Reinheit verlangt ist ([[PURE-06]]), meldet der Prüfer noch nicht. Im Körper eines `fn`, im Startwert eines `prev`, im `:init` eines Lesers, hinter `:key`, in einem Delegate und im Körper eines Operators, der `:pure` zusagt oder sich selbst aufruft, und in einer Methode hält das Modell an jeder Wirkung an (Kasten `effect-purity`), über den Aufruf eines Operators an ihrem Ziel; ein solches Programm bekommt so kein Urteil. Den Körper eines `for-each` rechnet es Element für Element und legt seine Wirkungen in dieser Folge ab ([[EFFECT-16]]); hat der Körper den Typ `Unit`, hat ihn auch der `for-each` ([[EFFECT-05]]).

## Wie das Modell eine Wirkung ablegt

`send` legt sein Ziel und den Wert ab, `emit` den Wert mit dem Ziel `system` ([[EFFECT-02]]); beide haben den Wert `UNIT` ([[EFFECT-19]]). Jede Wirkung trägt dazu ihre Zeile. Das Ziel ist ein Name, aber kein Name, den das Programm bindet: Der Prüfer liest ihn nicht als Namen. Hinter `->` darf auch der Eintrag eines Geräts stehen, `licht.front` ([[PORT-47]]). Steht dort etwas anderes, meldet der Prüfer `E-FORM-03` ([[PORT-13]]); fehlt `->`, sagt die Signatur von `send`, was gilt, und die kennt das Modell nicht (Kasten `signatures` in [[20-expressions]]).

Ein Ziel prüft der Prüfer, bevor gerechnet wird. Im Körper einer Island gilt, was [[61-ports]] sagt (`island_target`). Was `show` und `system` annehmen, kennt das Modell nicht (Kasten `builtin-targets`). Welche Deklaration Nachrichten nimmt und welche ein Ausgang für Bild, Ton oder Licht ist, steht bei den Köpfen (`Sink` in [[61-ports]]). Im Körper eines Operators gilt [[EFFECT-07]]. Jedes andere Ziel steht in einem Ausdruck von `main`; dort ist es eine Island des Programms ([[PORT-33]]) oder ein Ausgang von `main` ([[PORT-32]]), auch im Körper eines `fn`, der dort steht (`main_target` in [[61-ports]]).

```python
BUILTIN_TARGETS = ('show', 'system')


def declared(target, facts):
    """Is there a declaration of this name (declaring in 61-ports)?"""
    return target in declared_names(facts.top)


def in_operator(node, facts):
    """Does the node stand in the body of a defop?"""
    top = facts.top[node.path[0]]
    return is_call(top) and top.items[0].text == 'defop'


def stop_at_target(node, target, facts, scope=()):
    if island_of(scope) is not None:
        island_target(node, target, island_of(scope), facts)
    elif target in BUILTIN_TARGETS:
        leave_open(facts, 'builtin-targets', f'{target} in Zeile {node.line}')
    elif not (in_operator(node, facts) or declared(target, facts) or '.' in target or target in heads_in(facts).sinks):
        main_target(node, target, facts)


@scanner('send')
def scan_send(node, scope, owner, facts):
    if len(node.items) != 4 or text_of(node.items[2]) != '->':
        return unread(node, scope, facts, 'signatures', f'send in Zeile {node.line} ist nicht (send wert -> ziel)')
    if not (is_name(node.items[3]) or begins_with_name(node.items[3])):
        facts.malformed.append((node.line, f'hinter -> steht {text_of(node.items[3])}, kein Name eines Ziels'))
        return apart(node, node.items[1:2], scope, owner, facts)
    scan(node.items[1], scope, owner, facts)
    facts.note('sends', (node, node.items[3].text))
    facts.note('effects', node)
    stop_at_target(node, node.items[3].text, facts, scope)


@form('send')
def eval_send(node, env, run):
    run.effects.append((node.items[3].text, evaluate(node.items[1], env, run), node.line))
    return UNIT


def show_effect(effect):
    """An effect as an example writes it: the value, an arrow, the target."""
    target, value, line = effect
    return f'{show_value(value)}->{target}'
```

Rechnet man den Tick ohne den Prüfer, sieht man, was das Modell ablegt: Wirkungen in ihrer Folge, je mit Ziel, Wert und Zeile, und keine im Zweig, der nicht läuft:

```pycon
>>> run_ticks(read('(let [a 2]\n  (send a -> p)\n  (if false (send 3 -> q) (nothing))\n  (send (+ a 1) -> p)\n  a)'), 2)
[(2, [('p', 2, 2), ('p', 3, 4)]), (2, [('p', 2, 2), ('p', 3, 4)])]
>>> [show_effect(e) for e in run_ticks(read('(send 1 -> p)\n(send true -> q)\n(nothing)'), 1)[0][1]]
['1->p', 'true->q']
```

Ein deklariertes Ziel ist kein Ausgang von `main` ([[PORT-32]]). An einer Deklaration, deren Kopf das Modell nicht kennt, hält es an. Hier ist `pult` deklariert und `p` nicht, und `p` ist ein Ausgang von `main`; `(Pause)` deklariert keinen Namen, und `Osc` ist der Kopf der Deklaration, nicht ihr Name:

```pycon
>>> facts = gather(read('(Pause)\n(Osc pult)\n(send 1 -> pult)\n(send 2 -> p)'))
>>> [declared(t, facts) for t in ('pult', 'p', 'Osc')]
[True, False, False]
>>> [q.split(':')[0] for q in facts.undetermined]
['library', 'library']
```

Auch im Körper eines `fn`, der in `main` steht, ist ein solches Ziel ein Ausgang von `main`; an der Wirkung dort hält das Modell an (Kasten `effect-purity`):

```fuga clean open=effect-purity
(let [f (fn [x] (send x -> p))]
  (f 1)
  2)
```

Fehlt `->` oder steht hinter dem Ziel noch etwas, hält das Modell an und liest nichts unter dem `send` ([[FIND-02]]). Steht hinter `->` kein Name, ist es `E-FORM-03` ([[PORT-13]]):

```fuga clean open=signatures
(send 1 p)
```

```fuga clean open=signatures
(send 1 -> p q)
```

```fuga clean open=signatures
(send 1 ->)
```

Hinter dem ersten `->` steht das Ziel, auch wenn es selbst `->` heißt:

```fuga clean value=(),(),() effects=1->->,1->->,1->->
(send 1 -> ->)
```

```fuga finding=E-FORM-03@1
(send 1 -> (+ 1 1))
```

Den Wert liest er wie jeden anderen Ausdruck an dieser Stelle, hier ein `prev` ohne Namen ([[PREV-05]]):

```fuga finding=W-ZUSTAND-03@1 value=(),() effects=0->p,2->p
(send (prev (+ 1 1) 0) -> p)
```

## Was eine Wirkung ist

![[EFFECT-01]]

![[EFFECT-19]]

![[EFFECT-02]]

![[EFFECT-03]]

![[EFFECT-04]]

## Wirkungen in Formen

![[EFFECT-05]]

![[EFFECT-18]]

![[NR-66]]

![[EFFECT-21]]

![[EFFECT-06]]

![[EFFECT-07]]

![[NR-65]]

![[EFFECT-20]]

## Wann eine Wirkung geschieht

![[EFFECT-08]]

![[EFFECT-09]]

![[EFFECT-10]]

![[EFFECT-11]]

![[NR-67]]

![[EFFECT-22]]

![[EFFECT-12]]

![[EFFECT-13]]

## Die Folge der Wirkungen

Die Wirkungen eines Ticks einer Island bilden eine Folge (P6 in [[ADR-0041]]). Bei jeder Wiederholung ergibt ein Tick dieselben Wirkungen in derselben Folge ([[ZS-10]]).

![[EFFECT-14]]

![[EFFECT-15]]

![[EFFECT-16]]

![[EFFECT-17]]

## Was sicher `Unit` ist

[[LET-12]] braucht von jedem Ausdruck vor dem letzten eines Körpers, ob er sicher den Typ `Unit` hat, sicher einen anderen, oder ob der Prüfer es nicht sagen kann. Was die Formen dieses und der früheren Kapitel dazu sagen, trägt dieses Kapitel ein: `(nothing)`, `send`, `emit`, `output` und `when` sind `Unit` ([[EFFECT-03]], [[EFFECT-18]], [[EFFECT-19]]); ein `fn` ist eine Funktion und `(entered?)` ein `Bool`. Ein `if` hat den Typ seiner Zweige, wenn beide ihn sicher haben ([[IF-01]]), ein `do`, ein `reset-when` und ein `every-when` den ihres letzten Ausdrucks ([[LET-14]]). Bei einem `prev` sagt der Prüfer es nicht: Ob die Zelle den Typ ihres Startwerts hat, wenn der Name einen anderen hat, fragt [[NR-45]]. Ein Aufruf hat den Typ, den der aufgerufene `defop` nennt, und der Aufruf eines `fn`, den ein `let` bindet, den des letzten Ausdrucks seines Körpers; ein Parameter eines `defop` hat den Typ, den er nennt. Von Typen sagt das Modell nur, was es von `Int`, `Float`, `Bool` und `Unit` weiß ([[DEFOP-02]]).

```python
@typer('nothing', 'emit')
def type_effect(node, t):
    """(nothing) takes nothing and emit one value (EFFECT-02, EFFECT-03); both have the type Unit (EFFECT-19)."""
    args = [type_of(item, t) for item in node.items[1:]]
    if len(args) != (1 if node.items[0].text == 'emit' else 0):
        t.miscalled(node, f'{node.items[0].text} mit {len(args)} Argumenten')
    return UNIT_TYPE


@typer('send')
def type_send(node, t):
    """send has the type Unit (EFFECT-19); its value has the type of the port at an own output of an island (PORT-17),
    at an output of main the type of the sends before it, and any type at another target."""
    if any(s is node for s, target in t.facts.notes.get('sends', [])):
        got = type_of(node.items[1], t)
        main_port_type(node, got, t)
        own_port_type(node, got, t)
        if not any(n is node for n, head in t.facts.notes.get('own-sends', [])):
            given_type(node.items[3].text, node.items[1], got, node, t)
    return UNIT_TYPE


GIVEN_TYPES = []          # functions(target, value, its type, form, typing) told what a program gives a device or an output (86-devices)


def given_type(target, value, got, node, t):
    for told in GIVEN_TYPES:
        told(target, value, got, node, t)


@typer('output')
def type_output(node, t):
    """output has the type Unit (EFFECT-19); what its value may be, its output says (86-devices)."""
    if any(n is node for n in t.facts.notes.get('outputs', [])):
        given_type(text_of(node.items[1]), node.items[2], type_of(node.items[2], t), node, t)
    return UNIT_TYPE


@typer('when')
def type_when_effect(node, t):
    """when: its condition is a Bool and its effect has the type Unit, like (if c k (nothing)) (EFFECT-18)."""
    args = [type_of(item, t) for item in node.items[1:]]
    if len(args) != 2:
        t.miscalled(node, f'when mit {len(args)} Argumenten')
        return UNIT_TYPE
    condition_type(args[0], node.items[1], 'die Bedingung von when', t)
    t.expect(UNIT_TYPE, args[1], node.items[2], 'die Wirkung von when')
    return UNIT_TYPE
```

```fuga finding=E-TYP-08@2,E-TYP-08@3,E-TYP-08@4
(let [a 1]
  (entered?)
  (if true 1 2)
  (every-when true 1)
  (when true (nothing)))
```

Die Bedingung eines `when` ist ein `Bool` wie die eines `if`; der Fehler steht in ihrer Zeile. Was `send` sendet und was `output` zeigt, prüft der Prüfer wie jeden anderen Ausdruck; an einem eigenen Ausgang einer Island hat der Wert den Typ des Ports ([[PORT-17]]). Neben dem Fehler ist `p` ein Ausgang von `main` ([[PORT-32]]):

```pycon
>>> facts = gather(read('(let [a 2]\n  (when\n    1\n    (send a -> p))\n  a)'))
>>> list(typing(facts).found), facts.undetermined
([('E-TYP-09', 3)], [])
>>> facts = gather(read('(let [a 2]\n  (send (+ a true) -> p)\n  a)'))
>>> list(typing(facts).found), facts.undetermined
([('E-TYP-09', 2)], [])
>>> facts = gather(read('(let [a 2]\n  (output main (+ a true))\n  a)'))
>>> list(typing(facts).found), facts.undetermined
([('E-TYP-09', 2)], [])
```

Ein `do` hat den Typ seines letzten Ausdrucks, hier `Int` in Zeile 2 und `Unit` in Zeile 3:

```fuga finding=E-TYP-08@2
(let [a 1]
  (do 2)
  (do (nothing))
  a)
```

Haben die Zweige eines `if` verschiedene Typen, ist das ein Fehler nach [[IF-01]], `E-TYP-09` am `if`; einen zweiten Befund nach [[LET-12]] gibt es dort nicht:

```fuga finding=E-TYP-09@2
(let [a 1]
  (if true (nothing) 2)
  a)
```

Ein `every-when` hat den Typ seines letzten Ausdrucks, hier `Unit`. Der Fehler steht in seinem Körper, in Zeile 2 an der `2`, nicht am `every-when`:

```fuga finding=E-TYP-08@2
(let [a 1]
  (every-when true 2 (nothing))
  a)
```

Ruft ein `defop` einen seiner Parameter auf, nimmt der Prüfer den Typ des Aufrufs aus der Signatur ([[TYPE-05]]): `(g 1)` hat den Typ `Unit`, und die Regel aus [[LET-12]] meldet nichts:

```pycon
>>> list(unit_before_last(gather(read('(defop h [(g (Fn [Int] Unit))] -> Unit\n  (g 1)\n  (nothing))'))))
[]
```

Ruft ein Ausdruck vor dem letzten etwas auf, dessen Kopf kein Name ist, sagt der Prüfer den Typ nicht, und das Programm ist nicht bestimmt; das Modell hält dort auch an, weil es solche Aufrufe noch nicht kennt (Kasten `values` in [[20-expressions]]):

```fuga clean open=values
(let [a 1]
  ((fn [x] x) (nothing))
  a)
```

Ein `fn` vor dem letzten Ausdruck ist ebenso ein Fehler, ob er dort steht oder ein Name, den ein `let` an ihn bindet. Weil nichts die Parameter der beiden `fn` festlegt, kommt dazu `E-TYP-01` ([[TYPE-13]]); die Sitzung zeigt nur die Befunde der Regel aus [[LET-12]]:

```pycon
>>> [(f.code, f.line) for f in unit_before_last(gather(read('(let [f (fn [x] x)]\n  (fn [y] y)\n  f\n  1)')))]
[('E-TYP-08', 2), ('E-TYP-08', 3)]
```

Ein Parameter eines `defop` hat den Typ, den er nennt, auch `Unit`:

```fuga clean value=1,1
(defop h [(u Unit)] -> Int u 1)
(h (nothing))
```

```fuga finding=E-TYP-08@4
(defop eins [] -> Int 1)
(defop nichts [] -> Unit (nothing))
(let [g (fn [] (nothing))]
  (eins)
  (nichts)
  (g)
  (reset-when false (nothing))
  (if true (nothing) (nothing))
  1)
```

Wo der Prüfer den Typ nicht sieht, ist das Programm nicht bestimmt: beim Parameter eines `fn`, bei einem `prev` und bei einem Typ, den das Modell nicht kennt, wie `Block`.

```fuga clean value=1
(let [f (fn [x] x 1)]
  (f (nothing)))
```

```fuga finding=E-TYP-08@2
(let [x (prev x 0)]
  x
  1)
```

```fuga clean open=library
(defop f [(x Float)] -> Float x)
(defop g [(v Block)] -> Unit v (nothing))
(f 1.0)
```

`Vec2` kennt der Prüfer ([[LIB-30]]), und vor dem letzten Ausdruck ist `v` ein Fehler:

```fuga finding=E-TYP-08@2
(defop f [(x Float)] -> Float x)
(defop g [(v Vec2)] -> Unit v (nothing))
(f 1.0)
```

## Was das Modell noch nicht enthält

> [!missing] builtin-targets
> Was `show` und `system` als Nachricht annehmen. Nach NE Abschnitt 9 Punkt 6 sind die Meldungen an `system` `Info` und `Warn`; die Ports von `system` und ihre Typen gibt kern 10.3 NG, und was `show` annimmt, sagt kein Text. Ein `send` an `show` oder `system` und jedes `emit` halten hier an.

```fuga clean open=builtin-targets
(emit 1)
```

```fuga clean open=builtin-targets
(send 0.5 -> show)
```

> [!missing] emit-hint
> Der Hinweis bei `emit` aus NE Abschnitt 9 Punkt 6 (`brainstorming/ne-abschluss.md`, entschieden am 03.12.2026): "`check` gibt einen Hinweis bei `emit` an einem Ort, der in jedem Tick läuft: Dafür gibt es das Ansehen und `hud`." Welche Orte in jedem Tick laufen und welchen Code der Hinweis hat, sagt das Modell nicht. An jedem `emit` hält es hier an, auch in einem Zweig, der nicht in jedem Tick läuft.

```fuga clean open=emit-hint
(emit 1)
```

```fuga clean open=emit-hint
(let [an false]
  (when an (emit 1)))
```

## Ausgeben

`(output a x)` gibt `x` an den Ausgang `a` für Bild, Ton oder Licht aus ([[DEVICE-62]]). Danach darf stehen, wie ein Bild auf den Ausgang passt, `:fit :stretch`, `:contain` oder `:cover` ([[RASTER-27]]). Der Prüfer liest `x` wie jeden Ausdruck und `a` nicht: `a` ist kein Name, den ein `let` bindet, sondern ein Ausgang ([[PORT-49]]), auch die Lampe eines Geräts, `licht.front` ([[PORT-47]]). Ein `output` legt seinen Wert mit seinem Ziel unter die Wirkungen des Ticks und hat den Wert `UNIT` ([[EFFECT-19]]). Was der Ausgang damit tut, steht in [[86-devices]].

```python
FITS = (':stretch', ':contain', ':cover')


@scanner('output')
def scan_output(node, scope, owner, facts):
    items = node.items
    if len(items) not in (3, 5) or is_keyword(items[2]) or not (is_name(items[1]) or begins_with_name(items[1])) or len(items) == 5 and not (
            text_of(items[3]) == ':fit' and text_of(items[4]) in FITS):
        leave_open(facts, 'signatures', f'output in Zeile {node.line} ist nicht (output ziel wert) oder (output ziel wert :fit art)')
        facts.note('unread-outputs', node)
        return                                           # what stands under it is not read
    facts.note('outputs', node)
    facts.note('effects', node)
    scan(items[2], scope, owner, facts)


@form('output')
def eval_output(node, env, run):
    run.effects.append((Shown(node.items[1].text), evaluate(node.items[2], env, run), node.line))
    return UNIT
```

```fuga clean value=() effects=0.5->licht.front
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(output licht.front 0.5)
```

Den Wert liest der Prüfer wie jeden Ausdruck, hier ein `prev` ohne Namen ([[PREV-05]]):

```fuga finding=W-ZUSTAND-03@2
(DmxOut licht :universe 1 :in [(front Int :at 1)])
(output licht.front (prev (+ 1 1) 0))
```

Anders geschrieben kennt das Modell `output` nicht: ohne Wert, mit einem Ausdruck als Ziel oder mit einer anderen Angabe:

```fuga clean open=signatures
(output main)
```

```fuga clean open=signatures
(output 1 2)
```

```fuga clean open=signatures
(output main 1.0 (+ 1 2) (+ 3 4))
```

```fuga clean open=signatures
(output :gain 2)
```

```fuga clean open=signatures size=2x1
(output main (generate (rel 1.0) (fn [p] 1.0)) :gain 0.5)
```

```fuga clean open=signatures size=2x1
(output main (generate (rel 1.0) (fn [p] 1.0)) :fit :mitte)
```

```fuga clean open=signatures size=2x1
(output main :fit :cover)
```

> [!missing] effect-purity
> Eine Wirkung, wo Reinheit verlangt ist ([[PURE-06]]): im Körper eines `fn` und in einem Delegate `E-REIN-02` ([[FN-02]], [[COLL-30]]), hinter `:key` `E-REIN-02` ([[COLL-58]]), im Startwert eines `prev` und im `:init` eines Lesers `E-REIN-05` ([[PREV-10]], [[PORT-31]]), im Körper eines Operators unter `:pure` `E-REIN-06` ([[PURE-19]]), in einem rekursiven Operator `E-REKURSION-01` ([[PURE-27]]), in einer Methode `E-FREI-01` ([[PURE-21]]). Das Modell meldet keine Wirkung als unrein. An jedem `send`, `emit` und `output` an diesen Stellen hält es hier an, im Körper einer Island auch an einem `send` an den eigenen Ausgang. Ein `when` dort meldet der Prüfer mit diesen Codes, auch ohne Wirkung darin ([[EFFECT-21]]). Steht die Wirkung in einem Operator, den eine dieser Stellen aufruft, hält es an ihrem Ziel an (die Kästen oben), oder der Prüfer meldet ein Ziel, das es für den Operator nicht gibt, mit `E-PORT-04` ([[EFFECT-20]]).

```python
def no_effect_may_stand(node, facts):
    """Does the node lie where no effect may stand (PURE-06): in a fn, a delegate, behind :key, in a start value or a reader's :init,
    in a defop that promises :pure or calls itself (chapter 53), or in an instance (chapter 59, PURE-21)?"""
    places = [f.path for f, _ in facts.notes.get('fns', [])] + facts.notes.get('delegates', [])
    places += [each_parts(e)[1][':key'].path for e in facts.notes.get('for-eachs', []) if ':key' in each_parts(e)[1]]
    places += [init.path for init in reader_inits(facts)] + [i.path for i in facts.notes.get('instance-forms', [])]
    return (any(lies_in(node.path, place) for place in places)
            or any(in_start_of(node.path, p) for p in facts.notes.get('prevs', []))
            or any(lies_in(node.path, d.path) and (':pure' in options_of(d) or recursive_calls(d, facts))
                   for d, _ in facts.notes.get('defops', [])))


def may_act(hole, facts):
    """May this hole become an effect? At the head of a call it becomes an operator (HOLE-03), and where a call asks for
    something in the text, a number, a text, a type or a word (HOLE-05)."""
    call = tree_at(facts, hole.path[:-1]) if len(hole.path) > 1 else None
    if call is not None and is_call(call) and (hole is call.items[0] or hole.path in unwritten(call)):
        return False
    return not no_effect_may_stand(hole, facts)


def may_show(hole, facts):
    """May an output come with this hole: one that is written there, or one in the operator that is missing at the head of a call
    or as a step of a chain and that the program still defines (FIND-17)? A send in it would be none of main (PORT-32)."""
    call = tree_at(facts, hole.path[:-1]) if len(hole.path) > 1 else None
    names = call is not None and is_call(call) and (hole is call.items[0] or call.items[0].text == '|>' and hole is not call.items[1])
    return may_act(call if names else hole, facts)


def acts_in_main(hole, facts):
    """May this hole become an effect in an expression of main?"""
    return any(hole.path[:1] == tree.path for tree in expressions(facts.top)) and may_act(hole, facts)


ACTING.append(acts_in_main)


def effect_where_no_effect(facts):
    for node in facts.notes.get('effects', []):
        if no_effect_may_stand(node, facts):
            leave_open(facts, 'effect-purity', f'{node.items[0].text} in Zeile {node.line} steht, wo keine Wirkung stehen darf')


AFTER.append(effect_where_no_effect)
```

[[FN-02]] verlangt `E-REIN-02` am `send` in Zeile 1, [[PREV-10]] `E-REIN-05` am `emit` in Zeile 1:

```fuga clean open=effect-purity
(let [f (fn [x] (send x -> p))]
  (f 1))
```

```fuga clean open=effect-purity
(let [a (prev a (do (emit 1) 0))]
  a)
```

Beide Delegates von `iterate-until` und der von `iterate-all`, auch wo ein `let` sie erst liefert:

```fuga clean open=effect-purity
(iterate-until 1 (let [u (send 1 -> aus)] (fn [x i] x)) (fn [x] true) :max 2)
```

```fuga clean open=effect-purity
(iterate-until 1 (fn [x i] x) (let [u (send 1 -> aus)] (fn [x] true)) :max 2)
```

```fuga clean open=effect-purity
(iterate-all 1 2 (let [u (send 1 -> aus)] (fn [x i] x)))
```

Ebenso ein `output` im Körper eines `fn`:

```fuga clean open=effect-purity size=2x1
(let [f (fn [x] (output main (generate (rel 1.0) (fn [p] x))))]
  (f 1.0))
```

Hinter `:key` verlangt [[COLL-58]] `E-REIN-02` am `send` in Zeile 1, im Delegate [[COLL-30]] `E-REIN-02` am `send` in Zeile 1, auch wenn der Delegate kein `fn` ist:

```fuga finding=W-HINWEIS-01@1 open=effect-purity
(for-each [x [1 2] :key (do (send x -> p) x)]
  x)
```

```fuga clean open=effect-purity
(fold 0 [1 2] (let [u (send 1 -> p)] +))
```

Ebenso im Delegate am `:init` eines Pools ([[COLL-14]]), auch wo er ein `let` ist, das einen `fn` liefert ([[FN-29]]):

```fuga clean open=effect-purity
(let [f (fn [i] i)]
  (pool Int :capacity 2 :init (let [u (send 1 -> p)] f) :domain :cpu))
```

Im Körper einer Island ist der eigene Ausgang ein Ziel ([[PORT-13]]); im `fn` verlangt [[FN-02]] trotzdem `E-REIN-02` am `send` in Zeile 2:

```fuga clean open=effect-purity
(defisland takt :tick 120 :out [(e Int :init 0)]
  (let [f (fn [x] (send x -> e))]
    (f 1)))
```

Ebenso im Körper eines Operators, der `:pure` zusagt ([[PURE-19]] verlangt `E-REIN-06` am `send` in Zeile 1), und eines Operators, der sich selbst aufruft ([[PURE-27]] verlangt `E-REKURSION-01` am `send` in Zeile 1):

```fuga clean open=effect-purity
(defop p [(x Int)] -> Int :pure (do (send x -> show) x))
(p 1)
```

```fuga clean open=effect-purity
(defop r [(n Int)] -> Int (if (< n 1) 0 (do (send n -> show) (r (- n 1)))))
(r 2)
```

Ebenso in einer Methode ([[PURE-21]] verlangt `E-FREI-01` am `emit` in Zeile 2, in der Instanz):

```fuga clean open=effect-purity
(definterface Melde [t] (melde [(x t)] -> t))
(instance Melde Int (melde [x] (do (emit x) x)))
(melde 1)
```

Im Körper eines Operators, den ein `fn` aufruft, hält das Modell am Ziel an, hier an `system` und am `emit`; im Körper eines `let` auf oberster Ebene darf die Wirkung stehen:

```pycon
>>> facts = gather(read('(defop warne [(x Int)] -> Unit (emit x))\n(let [f (fn [x] (warne x))]\n  (output main 1)\n  (f 1))'))
>>> [q.split(':')[0] for q in facts.undetermined]
['emit-hint', 'builtin-targets']
```

> [!missing] effect-ids
> Die Kennung einer Wirkung nach außen ([[EFFECT-17]]): Die Runtime gibt jeder Wirkung eine Kennung, deren Nummer ihre Stelle in der Folge der Wirkungen ihres Ticks ist. Kennungen kennt das Modell nicht; die Folge gibt `run_ticks` zurück ([[TICK-01]]).

> [!missing] dry-run
> Ein Probelauf ([[EFFECT-13]]): Er rechnet ein Programm, ohne dass eine seiner Wirkungen hinausgeht und ohne den Zustand des laufenden Programms zu schreiben. Das Modell kennt keinen Probelauf; was ein Tick an Wirkungen ablegt, gibt `run_ticks` als Daten zurück und führt nichts aus.

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert, nach [[ADR-0061]] nur in Programmen bis 5 Knoten (`{}` steht für einen Ausdruck). `send`, `emit` und `output` bekommen noch keine Muster: An `emit` hält das Modell an (Kasten `emit-hint`), `output` braucht einen Ausgang, den ein Raster oder eine Deklaration mitbringt, und Muster mit einem `send` an einen Ausgang von `main` ([[PORT-32]]) wären ein eigener Vorschlag an die Werkzeuge nach [[ADR-0061]].

```small 5
(nothing)
(when {} {})
```
