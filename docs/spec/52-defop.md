---
type: chapter
title: "defop"
status: draft
date: 2026-12-09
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
  - "[[50-fn]]"
---
# `defop`

"Es gibt eine Definitionsform für Operatoren, `defop`." (kern 3 Nr. 1) Das Kapitel bringt den Teil ins Modell, der sich heute rechnen lässt: einen `defop` auf oberster Ebene mit positionellen Parametern, seinen Aufruf und den Zustand in seinem Körper, eine Instanz je Aufrufstelle. Eine Definition auf oberster Ebene gehört nicht zu den Ausdrücken der Island `main` ([[TICK-03]]), und ein `defop` steht nur dort ([[DEFOP-06]]). Was der Compiler an einem Operator ableitet, ob er Zustand hat und was er liest, steht unter „Wann ein Operator Zustand hat“; was ein `defop` sonst kann, steht in den Kästen am Ende.

## Die Form

![[DEFOP-01]]

![[DEFOP-06]]

## Was der Prüfer an einem `defop` aufschreibt

Jeder `defop` auf oberster Ebene definiert einen Namen, der im ganzen Programm gilt, auch vor seiner Definition ([[DEFOP-07]]). Der Prüfer legt diese Namen um jede Form der obersten Ebene, auch um die Definitionen selbst; kein `let` bindet sie, deshalb übergeht `lookup_let` sie. Bindet ein `let` oder ein Parameter denselben Namen, verdeckt die Bindung den `defop` ([[DEFOP-09]], [[DEFOP-13]]); deshalb sucht `lookup_defop` erst nach `lookup_let`. Heißt ein `defop` wie ein eingebauter Name, ein Name der Bibliothek oder der Kopf einer Umschreibung, meint der Name überall den `defop` ([[DEFOP-08]]); heißt er wie eine Kernform, ist das ein Fehler ([[LET-10]]). Ein `defop` mit `_` an der Stelle seines Namens oder eines Parameters definiert keinen Namen, bis [[NR-48]] beantwortet ist; in einem Aufruf seines Namens, den nichts bindet und kein anderer `defop` definiert, liest der Prüfer nichts, außer der Name nennt eine Kernform.

```python
@dataclass
class TopLevel(Frame):
    defined: list = field(default_factory=list)     # one Binding per defop on the top level; its place is the defop
    waiting: list = field(default_factory=list)     # the names of the defops with _ in place of a name (NR-48)


def blank_name(parts):
    """Does _ stand in place of the name of the defop or of a parameter? Then the model stops (NR-48)."""
    name, params, result, body = parts
    return is_blank(name) or any(not is_keyword(p) and is_blank(p.items[0]) for p in params)


def top_level(trees):
    """The names the defops on the top level define, around every tree, and the names that wait for NR-48."""
    frame = TopLevel([])
    for tree in trees:
        if is_call(tree) and tree.items[0].text == 'defop' and defop_parts(tree) is not None:
            name = tree.items[1]
            if blank_name(defop_parts(tree)):
                frame.waiting.append(name.text)          # it defines no name until NR-48 is answered
            else:
                frame.defined.append(Binding(name.text, name.line, tree.path, None))    # its only name, in no vector; the binding stands at the name
    return (frame,) if frame.defined or frame.waiting else ()


def waits_for_nr48(name, scope):
    """Is the name one that only a defop with _ in place of a name would define?"""
    return any(isinstance(frame, TopLevel) and name in frame.waiting for frame in scope)


AROUND.append(top_level)
WAITING.append(waits_for_nr48)     # asked only where no let, no parameter and no other defop names it, and it names no core form


def lookup_defop(name, scope, in_prev):
    """(binding, how) for a name a defop on the top level defines, or None."""
    for frame in scope:
        if isinstance(frame, TopLevel):
            for b in frame.defined:
                if b.name == name:
                    return b, 'ready'
    return None


LOOKUPS.append(lookup_defop)       # after lookup_let: a let or a parameter of the same name hides the defop
```

Der Prüfer liest den Körper eines `defop` auf oberster Ebene mit den Parametern als innerster Ebene, alle von Anfang an mit Wert. Um den Körper liegt nur die oberste Ebene, nicht der Ort eines Aufrufs. Steht `_` an der Stelle des Namens oder eines Parameters, hält er an ([[NR-48]], unten) und liest nichts von diesem `defop`, auch seinen Namen nicht, und nichts in einem Aufruf dieses Namens, wenn er keine Kernform nennt. Heißt ein Parameter wie eine der siebzehn Kernformen, meldet der Prüfer `E-NAME-04` ([[LET-10]]):

```fuga finding=E-NAME-04@1
(defop f [(if Int)] -> Int if)
(f 1)
```

Mit einem anderen Namen ist das Programm bestimmt:

```fuga clean value=1
(defop f [(wenn Int)] -> Int wenn)
(f 1)
```
 Was in einem `defop` steht, der nicht auf oberster Ebene steht, liest er nicht ([[DEFOP-06]]).

Zwischen dem Typ des Ergebnisses und dem Körper können Angaben stehen (kern 2 Nr. 2: „Angaben: `:where [(Lerp t)]`, `:pure`, `:gpu`“). Als mögliche Angaben nimmt der Prüfer die Keywords vor dem ersten Ausdruck, der keines ist. Das Modell kennt von den Angaben nur die, die ein späteres Kapitel nennt: `:pure` ([[PURE-16]]). An `:where` und `:gpu` hält der Prüfer an (Kasten `options` unten). Jedes Keyword dort ist eine Angabe ([[DEFOP-21]], [[ADR-0068]]). Steht dort ein anderes Keyword, eines zweimal oder folgt kein Ausdruck, ist der `defop` nicht so geschrieben, wie dieses Kapitel es nennt, und der Prüfer meldet `E-FORM-03` in der Zeile dieser Angabe ([[FORM-01]]). Den Körper liest er dann nicht, ebenso wenig wie an `:where` und `:gpu`.

```python
OPTIONS = []              # the options the model knows: words with no value between the result type and the body (chapter 53)
LISTED = (':where', ':pure', ':gpu')      # the options kern 2 Nr. 2 names


def leading_keywords(body):
    """The keywords in front of the first expression of the body that is none."""
    k = 0
    while k < len(body) and is_keyword(body[k]):
        k += 1
    return body[:k]


def split_options(body):
    """(the options, the body after them); None where the checker stops at them or they break the notation (DEFOP-21):
    an option the model does not know, a word twice, or no expression after them."""
    words = [o.text for o in leading_keywords(body)]
    if len(words) == len(body) or len(set(words)) < len(words) or any(w not in OPTIONS for w in words):
        return None
    return body[:len(words)], body[len(words):]


def options_of(defop):
    """The words of the options of a defop on the top level; none where the checker stops at them."""
    split = split_options(defop_parts(defop)[3])
    return [] if split is None else [o.text for o in split[0]]
```

```python
@scanner('defop')
def scan_defop(node, scope, owner, facts):
    if len(node.path) > 1:
        facts.note('nested-defops', node)
        return
    parts = defop_parts(node)
    if parts is None:
        facts.malformed.append((node.line, 'defop ist nicht als (defop name [(p Typ) …] -> Typ körper) geschrieben'))
        return
    if blank_name(parts):
        leave_open(facts, 'NR-48', f'_ an der Stelle eines Namens im defop in Zeile {node.line}')
        return                                           # nothing of it is read, and top_level does not define its name
    name, params, result, body = parts
    binding = next(b for frame in scope if isinstance(frame, TopLevel) for b in frame.defined if b.place == node.path)
    facts.bindings.append(binding)
    facts.note('defops', (node, binding))
    if options_fault(body) is not None:
        line, text = options_fault(body)
        facts.malformed.append((line, f'defop {name.text}: {text}'))
        return
    if any(is_keyword(p) or len(p.items) != 2 for p in params):
        leave_open(facts, 'parameters', f'defop {name.text} in Zeile {node.line} hat benannte Parameter oder Vorgaben')
        return
    if split_options(body) is None:
        leave_open(facts, 'options', f'defop {name.text} in Zeile {node.line} hat Angaben, die das Modell nicht kennt')
        return
    frame = Frame([Binding(p.items[0].text, p.line, node.path, i) for i, p in enumerate(params)], len(params))
    facts.bindings.extend(frame.bindings)
    facts.note('bodies', list(split_options(body)[1]))
    for e in split_options(body)[1]:
        scan(e, scope + (frame,), None, facts)
```

![[DEFOP-21]]

![[NR-70]]

![[DEFOP-10]]

![[NR-48]]

Für die Regeln unten sammelt der Prüfer die Aufrufe eines `defop` und die Orte im Programm, an denen eine Zelle entsteht oder der Kontext gelesen wird: `prev`, `every-when` und `(entered?)`. Ob ein solcher Ort im Körper eines `defop` liegt, fragt er auch durch die Aufrufe im Körper hindurch.

```python
def operator_calls(facts):
    """The calls of a defop on the top level: (call, the defop)."""
    defops = {id(b): node for node, b in facts.notes.get('defops', [])}
    return [(call, defops[id(head.binding)]) for call, head in facts.notes.get('calls', []) if id(head.binding) in defops]


def state_places(facts):
    """Where a cell arises or the context is read (kern 3 Nr. 1, 4.4 Nr. 1)."""
    return ([p.place for p in facts.notes.get('prevs', [])] + [n.path for n in facts.notes.get('every-whens', [])]
            + [n.path for n in facts.notes.get('entered', [])])


def in_body(defop, places, facts):
    """Does one of these places lie in the body of the defop or in the body of a defop it calls?"""
    todo, seen = [defop], set()
    while todo:
        node = todo.pop()
        if id(node) in seen:
            continue
        seen.add(id(node))
        if any(lies_in(place, node.path) for place in places):
            return True
        todo += [callee for call, callee in operator_calls(facts) if lies_in(call.path, node.path)]
    return False
```

## Der Name und der Aufruf

Bevor eine Instanz rechnet, fragt der Operator die späteren Kapitel, ob das Modell anhalten muss ([[DEFOP-02]]); [[53-purity]] zählt dort die Tiefe der Rekursion.

```python
CALLING = []              # functions(instance, env) asked before an instance of a defop computes (chapter 53)
```

![[DEFOP-02]]

![[DEFOP-07]]

![[DEFOP-08]]

![[DEFOP-11]]

![[DEFOP-12]]

## Parameter und `let` im Körper

![[DEFOP-13]]

![[DEFOP-09]]

![[DEFOP-14]]

## Eine Instanz je Aufrufstelle

![[DEFOP-03]]

![[DEFOP-04]]

## Wann ein Operator Zustand hat

Ob ein Operator Zustand hat und was er an der Stelle seines Aufrufs liest, leitet der Prüfer am Text ab, durch die Aufrufe im Körper hindurch ([[DEFOP-19]], [[DEFOP-17]]). An jedem Aufruf gibt er beides mit dem Weg dorthin an die Regeln weiter, die es brauchen (`DERIVED` in [[20-expressions]]): an den `fn` ([[FN-12]], [[FN-13]], [[FN-17]]), an den Startwert ([[PREV-09]], [[DEFOP-18]]), an das `:init` eines Lesers ([[PORT-31]]), an das im Kopf einer Island ([[PORT-22]]) und an [[53-purity]].

Was ein Operator liest und ob er wirkt, sucht das Modell an diesen Stellen in seinem Körper und in den Operatoren, die er aufruft: im `:init` im Kopf einer Island, wo der Prüfer `E-FREI-01` meldet, wenn einer von ihnen liest, auch den Kontext mit `(entered?)`, oder wirkt ([[PORT-22]]), im `:default` eines `Control`, wo es an [[NR-73]] anhält, im Körper eines `every-when`, wo Events zu lesen `E-TAKT-01` ist ([[EVERY-11]]) und ein `output` an [[NR-67]] anhält ([[EFFECT-11]]), wo es bestimmt, welche Island einen Leser rechnet ([[ISLAND-34]], [[PORT-23]]), und in einem `fn`, der `tick-dt` oder `tick-rate` liest ([[FN-19]] in [[60-islands]]).

![[DEFOP-19]]

![[DEFOP-20]]

Ob ein `prev` auf einen Namen, den der Körper nicht bindet, eine Zelle des Operators ist, fragte:

![[NR-64]]

![[DEFOP-15]]

![[DEFOP-16]]

![[DEFOP-17]]

![[DEFOP-18]]

## Ein Kreis über einen Aufruf

![[DEFOP-05]]

![[NR-37]]

## Zwei Fallen eines Cues

Zwei Fragen an `reset-when` und `every-when` sind offen, [[NR-49]] und [[NR-50]]. Bis zur Antwort hält das Modell an beiden an. Dafür folgt es den Aufrufen eines `defop` und einer Funktion und muss wissen, welcher Name einen `defop` nennt; beides weiß es erst in diesem Kapitel, wenn der Gang fertig ist (`AFTER` in [[20-expressions]]).

An [[NR-49]] hält es, wo ein `every-when` im Körper eines `reset-when` in seiner Bedingung Zustand dieses Körpers haben kann: ein `prev` ohne Namen oder ein `every-when` in ihr, den Aufruf eines Operators, in dessen Körper, auch durch seine Aufrufe hindurch, ein `prev`, ein `every-when` oder ein `(entered?)` steht, oder einen Namen, den der Körper bindet. Ob der Operator Zustand hat ([[DEFOP-19]]), fragt das Modell dabei nicht; bis zur Antwort hält es auch an einem an, der nur liest. Steht das `every-when` in einem Operator, den der Körper aufruft, zählt jeder Name, den dieser Operator bindet, auch ein Parameter; woher das Argument kommt, verfolgt das Modell nicht.

Steht im Körper des Operators, auch durch seine Aufrufe hindurch, keine dieser Formen, hält es nicht an, auch wo er sich selbst aufruft:

```fuga clean value=1,1,1
(defop zaehl [(n Int)] -> Int (if (< n 1) 0 (zaehl (- n 1))))
(reset-when false
  (every-when (= (zaehl 2) 0) 1))
```

An [[NR-50]] hält es, wo die Bedingung eines `reset-when` im Körper eines `every-when` einen Namen lesen kann, der außerhalb dieses Körpers gebunden ist: selbst, über einen Namen, den der Körper bindet, oder über den Namen einer Funktion. Der Name eines `defop` zählt nicht. Zum Körper gehören auch die Operatoren, die er aufruft, und die Funktionen, deren Namen er liest; was sie binden, ist im Körper gebunden. Ein Parameter eines Operators oder einer Funktion zählt als Name von außerhalb.

```python
def beat(when, inside, facts):
    """Can the condition of this every-when hold state of these places (NR-49)?"""
    c = when.items[1].path
    return (any(lies_in(p.place, c) for p in facts.notes.get('prevs', []) if p.target is None)
            or any(lies_in(w.path, c) for w in facts.notes.get('every-whens', []))
            or any(lies_in(call.path, c) and in_body(defop, state_places(facts), facts) for call, defop in operator_calls(facts))
            or any(lies_in(u.path, c) and u.binding is not None and any(lies_in(u.binding.place, p) for p in inside)
                   for u in facts.uses))


def from_outside(uses, inside, facts):
    """Do these uses read a parameter or a name bound outside these places, themselves or through names bound inside them (NR-50)?"""
    names = [own for node, own in facts.notes.get('defops', [])]
    params = [node.path for node, owner in facts.notes.get('fns', []) + facts.notes.get('defops', [])]
    todo, seen = [u.binding for u in uses if u.binding is not None and u.binding not in names], []
    while todo:
        b = todo.pop()
        if b in seen:
            continue
        seen.append(b)
        if b.place in params or not any(lies_in(b.place, p) for p in inside):
            return True
        todo += [u.binding for u in facts.uses if u.owner is b and u.binding is not None and u.binding not in names]
    return False


def reached(places, facts):
    """These places and the bodies of the defop they call and of the fn whose names they read, also through those (NR-50)."""
    named = [(node, owner) for node, owner in facts.notes.get('fns', []) if owner is not None]
    todo, seen = list(places), []
    while todo:
        p = todo.pop()
        if p not in seen:
            seen.append(p)
            todo += [defop.path for call, defop in operator_calls(facts) if lies_in(call.path, p)]
            todo += [node.path for node, owner in named for u in facts.uses if u.binding is owner and lies_in(u.path, p)]
    return seen


def cue_of(reset, facts):
    """The uses in the condition of a reset-when."""
    return [u for u in facts.uses if lies_in(u.path, reset.items[1].path)]


def traps_of_a_cue(facts):
    """Where the model stops: the two traps of a cue (NR-49, NR-50)."""
    resets, whens = facts.notes.get('resets', []), facts.notes.get('every-whens', [])
    defops, calls = [node for node, own in facts.notes.get('defops', [])], operator_calls(facts)
    beating = [w.path for w in whens for d in defops if lies_in(w.path, d.path) and beat(w, [d.path], facts)]
    for r in resets:
        for e in r.items[2:]:
            if (any(lies_in(w.path, e.path) and beat(w, [e.path], facts) for w in whens)
                    or any(lies_in(call.path, e.path) and in_body(defop, beating, facts) for call, defop in calls)):
                leave_open(facts, 'NR-49', f'ein every-when im Körper des reset-when in Zeile {r.line} kann in seiner Bedingung Zustand dieses Körpers haben')
    for w in whens:
        body = reached([e.path for e in w.items[2:]], facts)
        if any(lies_in(r.path, p) and from_outside(cue_of(r, facts), body, facts) for r in resets for p in body):
            leave_open(facts, 'NR-50', f'die Bedingung eines reset-when im Körper des every-when in Zeile {w.line} kann einen Namen von außerhalb lesen')


AFTER.append(traps_of_a_cue)
```

## Die beantworteten Fragen

![[NR-23]]

![[NR-28]]

![[NR-34]]

![[NR-35]]

![[NR-36]]

## Was das Modell noch nicht enthält

> [!missing] parameters
> Benannte Parameter, ihre Vorgabewerte und Operatoren mit beliebig vielen Argumenten am Ende (kern 10.2 Nr. 1 bis 6): `:wobble (wobble Float :default 0.0)`. Der Prüfer hält an jedem `defop` an, in dessen Parametervektor ein Keyword steht oder ein Eintrag mehr hat als Namen und Typ.

```fuga clean open=parameters
(defop f [(x Int) :k (k Int)] -> Int x)
(f 1)
```

> [!missing] options
> Die Angaben `:where [(Lerp t)]` und `:gpu` nach dem Typ des Ergebnisses (kern 2 Nr. 2, kern 3 Nr. 2), dazu Typvariablen. Das Modell kennt nur `:pure` ([[PURE-16]] bis [[PURE-20]]). Es hält an jedem `defop` an, vor dessen Körper `:where` oder `:gpu` steht, und liest seinen Körper dann nicht. Ein anderes Keyword an dieser Stelle ist `E-FORM-03` ([[DEFOP-21]]); hinter dem Wert von `:where` prüft das Modell das noch nicht, denn es hält vorher an.

```fuga clean open=options
(defop f [(x Int)] -> Int :gpu x)
(f 1)
```

> [!missing] instances
> "Derselbe Operator mit Zustand in mehreren Zweigen sind mehrere Instanzen; `check` warnt (S5, W01)." (kern 4.5 Nr. 5; im Fehlerkorpus `W-ZUSTAND-01`) Mehrere Instanzen hat das Modell schon ([[DEFOP-03]]); die Warnung gibt es nicht. Es hält an, wo ein `defop`, der Zustand hat ([[DEFOP-19]]), an mehr als einer Stelle aufgerufen wird und eine davon in einem Zweig steht ([[DEFOP-04]]).

`defop-`, `defnative` und `defprocess` sind keine Formen des Modells: `defop-` gehört zur Sichtbarkeit in der offenen Gruppe NH, `defnative` ist die Gruppe NJ, und Abläufe wie `defprocess` im Korpus gehören zu NI (kern 10.3). An ihnen hält der Prüfer an wie an jedem Kopf, den er nicht kennt (Kasten `library` in [[20-expressions]]), und den Namen, den sie definieren, kennt er nicht:

```fuga clean open=library
(defop- weich [(x Int)] -> Int x)
(weich 1)
```

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert. Ein `defop` steht nur auf oberster Ebene ([[DEFOP-06]]) und gehört dort nicht zu den Ausdrücken von `main` ([[TICK-03]]). Der Treiber stellt ihn deshalb vor einen Ausdruck, der ihn aufruft: In der ersten Zeile des Blocks steht der `defop`, dessen Körper der Treiber füllt, in der zweiten der Aufruf, ein Muster, das nur der Ausdruck danach benutzt, mindestens einmal. Setzt der Treiber ein Programm noch einmal in ein `let`, kommt nur dieser Ausdruck hinein. So entsteht etwa `(defop f [(x Int)] -> Int (prev x 1)) (f (f 1))` mit zwei Aufrufstellen. Einen `defop` an einer anderen Stelle als auf oberster Ebene bauen die kleinen Programme nicht; ihn zeigen die Beispiele von [[DEFOP-06]].

```small top
(defop f [(x Int)] -> Int {})
(f {})
```
