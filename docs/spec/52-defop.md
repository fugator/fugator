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

Zwischen dem Typ des Ergebnisses und dem Körper können Angaben stehen (kern 2 Nr. 2: „Angaben: `:where [(Lerp t)]`, `:pure`, `:gpu`“). Als mögliche Angaben nimmt der Prüfer die Keywords vor dem ersten Ausdruck, der keines ist; nach `:where` gehört der Vektor dazu. Das Modell kennt von den Angaben die, die ein späteres Kapitel nennt: `:pure` ([[PURE-16]]) ohne Wert und `:where` ([[IFACE-03]]) mit dem Vektor danach. An `:gpu` hält der Prüfer an (Kasten `options` unten). Jedes Keyword dort ist eine Angabe ([[DEFOP-21]], [[ADR-0068]]). Steht dort ein anderes Keyword, eines zweimal oder folgt kein Ausdruck, ist der `defop` nicht so geschrieben, wie dieses Kapitel es nennt, und der Prüfer meldet `E-FORM-03` in der Zeile dieser Angabe ([[FORM-01]]). Den Körper liest er dann nicht, ebenso wenig wie an `:gpu`.

```python
OPTIONS = []              # the options the model knows: words with no value between the result type and the body (chapter 53)
VALUED = []               # the options the model knows that carry a value: the item after the word (chapter 59)
LISTED = (':where', ':pure', ':gpu')      # the options kern 2 Nr. 2 names


def leading_keywords(body):
    """The keywords in front of the first expression of the body that is none, each with the value after it where
    it carries one: (the keywords, how many items of the body they take)."""
    options, k = [], 0
    while k < len(body) and is_keyword(body[k]):
        options.append(body[k])
        k += 2 if body[k].text in VALUED else 1
    return options, k


def split_options(body):
    """(the options, the body after them); None where the checker stops at them or they break the notation (DEFOP-21):
    an option the model does not know, a word twice, or no expression after them."""
    options, k = leading_keywords(body)
    words = [o.text for o in options]
    if k >= len(body) or len(set(words)) < len(words) or any(w not in OPTIONS + VALUED for w in words):
        return None
    return body[:k], body[k:]


def options_of(defop):
    """The words of the options of a defop on the top level; none where the checker stops at them."""
    body = defop_parts(defop)[3]
    return [] if split_options(body) is None else [o.text for o in leading_keywords(body)[0]]


def option_value(defop, word):
    """The value of an option that carries one; None where the defop does not have it."""
    body = defop_parts(defop)[3]
    k = leading_keywords(body)[1]
    at = [i for i, o in enumerate(body[:k]) if is_keyword(o) and o.text == word]
    return body[at[0] + 1] if at and split_options(body) is not None else None
```

```python
def param_parts(params):
    """The positional parameters and the named ones, each with its keyword: ([p], [(keyword, p)]); None where they are
    not written so. A named one is the keyword of its name before its parenthesis (TYPE-10), with :default and a value
    after its type or nothing (K1 Regel 6)."""
    positional, named, k = [], [], 0
    while k < len(params):
        p = params[k]
        if not is_keyword(p) and len(p.items) == 2:
            positional.append(p)
            k += 1
            continue
        q = params[k + 1] if is_keyword(p) and k + 1 < len(params) else None
        if not isinstance(q, Seq) or text_of(q.items[0]) != p.text[1:] or len(q.items) not in (2, 4):
            return None
        if len(q.items) == 4 and text_of(q.items[2]) != ':default':
            return None
        named.append((p, q))
        k += 2
    return positional, named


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
    if param_parts(params) is None:
        facts.malformed.append((node.line, f'die Parameter von {name.text} sind nicht als (p Typ) oder :p (p Typ :default wert) geschrieben'))
        return
    if split_options(body) is None:
        leave_open(facts, 'options', f'defop {name.text} in Zeile {node.line} hat Angaben, die das Modell nicht kennt')
        return
    frame = Frame([Binding(p.items[0].text, p.line, node.path, i) for i, p in enumerate(params) if not is_keyword(p)], len(params))
    facts.bindings.extend(frame.bindings)
    facts.note('defop-bodies', node)
    for word, p in param_parts(params)[1]:
        for default in p.items[3:]:
            scan(default, scope, None, facts)
    for e in split_options(body)[1]:
        scan(e, scope + (frame,), None, facts)
```

![[DEFOP-21]]

![[NR-70]]

![[DEFOP-10]]

![[DEFOP-34]]

![[NR-87]]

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

## Positionelle und benannte Parameter

![[DEFOP-22]]

![[DEFOP-35]]

![[DEFOP-23]]

![[TYPE-12]]

![[DEFOP-30]]

![[DEFOP-33]]

![[DEFOP-24]]

![[DEFOP-25]]

![[DEFOP-26]]

![[DEFOP-27]]

![[DEFOP-28]]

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

## Der bloße Name als Funktionswert

Der bloße Name eines Operators, anders als am Kopf eines Aufrufs, ist ein Funktionswert (kern 3 Nr. 4, [[FN-05]]): Er steht für den `fn`, der den Operator an diesem Ort aufruft, und liest dort, wo der Name steht ([[FN-16]]). Der Lauf legt die Instanz deshalb an den Ort des Namens, nicht an den Ort, an dem der Wert aufgerufen wird. Hat der Operator Zustand, ist der Name `E-REIN-01` ([[FN-15]]); hat er eine Wirkung, hält das Modell an (Kasten `effect-purity` in [[62-effects]]). Ruft der Wert, den ein `let` an den Namen bindet, ihn in einem anderen Kontext auf, als der Name steht, gibt `check` den Hinweis aus [[FN-17]] ([[FN-16]]); ebenso am Aufruf eines `defop`, der eine Funktion übergibt, die er in einem anderen Kontext aufruft ([[FN-24]]). Als Aufruf und als Funktionswert zählt der Name auch für einen Kreis ([[PURE-25]]).

```python
def operator_names(facts):
    """Each use of the name of a defop on the top level, at the head of a call or as a function value: (use, the defop)."""
    defops = {id(b): node for node, b in facts.notes.get('defops', [])}
    return [(use, defops[id(use.binding)]) for use in facts.uses if id(use.binding) in defops]


def bare_operator_names(facts):
    """The uses of the name of a defop that are no head of a call: function values (kern 3 Nr. 4)."""
    heads = {id(head) for head in facts.notes.get('called', [])}
    return [(use, defop) for use, defop in operator_names(facts) if id(use) not in heads]


@dataclass
class Bare:
    """The bare name of a defop: the fn that calls the operator at the place of the name (FN-16)."""
    operator: object
    name: object

    def __call__(self, args, run, call):
        return self.operator(args, run, self.name)


def bare(value, node, called, run):
    if not isinstance(value, Operator) or called:
        return value
    top_level_runs(run)                                  # like a fn: the instance may read the bit of the top level in a later tick
    return Bare(value, node)


MEANINGS.append(bare)


@rule('FN-15')
def stateful_name_as_value(facts):
    """E-REIN-01 at the bare name of a defop that has state; at one with an effect, the model stops (effect-purity)."""
    effects = [e.path for e in facts.notes.get('effects', [])]
    for use, defop in bare_operator_names(facts):
        cell = way_to_cell(defop, facts)
        if cell is not None:
            yield Finding('E-REIN-01', use.line, f'der Name {use.name} steht als Funktionswert für einen Operator mit Zustand: {cell}')
        elif way_to_element_bit(defop, facts) is not None:
            leave_open(facts, 'NR-57', f'ob {use.name} als Funktionswert in Zeile {use.line} Zustand hat: {way_to_element_bit(defop, facts)}')
        if in_body(defop, effects, facts):
            leave_open(facts, 'effect-purity', f'{use.name} in Zeile {use.line} steht als Funktionswert für einen Operator mit Wirkung')


@rule('FN-16')
def hint_at_bound_name(facts):
    """W-HINWEIS-03 where a name, whose expression in a let holds the bare name of a defop that reads at its call, is called
    in another context than the bare name stands (FN-16, FN-17), as for a fn (hint_elsewhere)."""
    for use, defop in bare_operator_names(facts):
        what, owner = reads_at_call(defop, facts), use.owner
        if what is None or owner is None:                # owner: the name of a let whose expression holds the bare name
            continue
        for call, head in facts.notes.get('calls', []):
            if head.binding is owner and any(not lies_in(use.path, k.path) for k in contexts_between(facts.top[call.path[0]], call, facts)):
                yield Finding('W-HINWEIS-03', call.line, f'der Name {use.name} aus Zeile {use.line} liest {what} dort, wo er steht, nicht hier')


def passed(call, defop):
    """The arguments of the call by the parameter they go to: (the name of the parameter, the argument)."""
    positional, named = param_parts(defop_parts(defop)[1])
    args = call.items[1:]
    pairs = [(p.items[0].text, a) for p, a in zip(positional, args)]
    words = {w.text: p.items[0].text for w, p in named}
    rest = args[len(positional):]
    return pairs + [(words[w.text], a) for w, a in zip(rest[::2], rest[1::2]) if is_keyword(w) and w.text in words]


def called_elsewhere(defop, name, facts, seen=()):
    """Where the defop calls its parameter of this name in another context than its body, or passes it on to a defop that
    does: the way, as a text; None if nowhere."""
    if id(defop) in seen:
        return None
    own = defop.items[1].text
    for call, head in facts.notes.get('calls', []):
        if head.name == name and head.binding is not None and head.binding.place == defop.path and contexts_between(defop, call, facts):
            return f'{own} ruft {name} in Zeile {call.line} in einem anderen Kontext auf'
    uses = {u.path: u for u in facts.uses}
    for call, callee in operator_calls(facts):
        if lies_in(call.path, defop.path) and defop_parts(callee) is not None and param_parts(defop_parts(callee)[1]) is not None:
            for param, arg in passed(call, callee):
                use = uses.get(arg.path)
                if use is not None and use.binding is not None and use.binding.place == defop.path and use.name == name:
                    if contexts_between(defop, call, facts):
                        return f'{own} übergibt {name} in Zeile {call.line} in einem anderen Kontext an {callee.items[1].text}'
                    rest = called_elsewhere(callee, param, facts, seen + (id(defop),))
                    if rest is not None:
                        return f'{own} übergibt {name} in Zeile {call.line} an {callee.items[1].text}, {rest}'
    return None


@rule('FN-24')
def hint_at_passing_call(facts):
    """W-HINWEIS-03 at the call of a defop that passes a function which reads where it stands, a fn or the bare name of a
    defop, to a parameter the defop calls in another context (FN-24); the hint names the way."""
    fns = {id(fn): fn for fn, owner in facts.notes.get('fns', [])}
    bare = {use.path: defop for use, defop in bare_operator_names(facts)}
    for call, defop in operator_calls(facts):
        if defop_parts(defop) is None or param_parts(defop_parts(defop)[1]) is None:
            continue
        for param, arg in passed(call, defop):
            what = (reads_where_it_stands(arg, facts) if id(arg) in fns
                    else reads_at_call(bare[arg.path], facts) if arg.path in bare else None)
            way = called_elsewhere(defop, param, facts) if what is not None else None
            if way is not None:
                yield Finding('W-HINWEIS-03', call.line, f'die Funktion aus Zeile {arg.line} liest {what} dort, wo sie steht; {way}')
```

## Die Pipe

`|>` ist eine Umschreibung (kern 1.2, K2): Der Prüfer liest und der Lauf rechnet den Aufruf, für den sie steht.

![[DEFOP-29]]

![[DEFOP-31]]

![[DEFOP-32]]

## Die beantworteten Fragen

![[NR-23]]

![[NR-28]]

![[NR-34]]

![[NR-35]]

![[NR-36]]

## Was das Modell noch nicht enthält

> [!missing] options
> Die Angabe `:gpu` nach dem Typ des Ergebnisses (kern 2 Nr. 2, kern 3 Nr. 2); sie gehört zum Paket Raster und GPU. Das Modell kennt `:pure` ([[PURE-16]] bis [[PURE-20]]) und `:where` ([[IFACE-03]]). Es hält an jedem `defop` an, vor dessen Körper `:gpu` steht, und liest seinen Körper dann nicht. Ein anderes Keyword an dieser Stelle ist `E-FORM-03` ([[DEFOP-21]]).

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
