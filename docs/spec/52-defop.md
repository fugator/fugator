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

Jeder `defop` auf oberster Ebene definiert einen Namen, der im ganzen Programm gilt, auch vor seiner Definition ([[DEFOP-07]]). Der Prüfer legt diese Namen um jede Form der obersten Ebene, auch um die Definitionen selbst; kein `let` bindet sie, deshalb übergeht `lookup_let` sie. Bindet ein `let` oder ein Parameter denselben Namen, verdeckt die Bindung den `defop` ([[DEFOP-09]], [[DEFOP-13]]); deshalb sucht `lookup_defop` erst nach `lookup_let`. Heißt ein `defop` wie ein eingebauter Name, ein Name der Bibliothek oder der Kopf einer Umschreibung, meint der Name überall den `defop` ([[DEFOP-08]]), mit dem Vorsatz eines Moduls der Bibliothek aber weiter deren Namen ([[MOD-21]]); heißt er wie eine Kernform, ist das ein Fehler ([[LET-10]]). Ein `defop`, der `_` heißt, definiert keinen Namen ([[DEFOP-37]]): Der Prüfer legt ihn auf die oberste Ebene wie jeden anderen, aber `_` ist kein Name ([[READ-08]]), und nichts sucht ihn dort.

```python
@dataclass
class TopLevel(Frame):
    defined: list = field(default_factory=list)     # one Binding per defop that names something; its place is the defop


def top_level(trees):
    """The names the defops on the top level define, around every tree."""
    found = [Binding(node.items[1].text, node.items[1].line, node.path, None) for node in definitions(trees, 'defop')]
    return (TopLevel([], defined=found),) if found else ()    # its only name, in no vector; the binding stands at the name


AROUND.append(top_level)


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

Der Prüfer liest den Körper eines `defop` auf oberster Ebene mit den Parametern als innerster Ebene, alle von Anfang an mit Wert. Um den Körper liegt nur die oberste Ebene, nicht der Ort eines Aufrufs. Einen Vorgabewert liest er mit den Parametern in Sicht, aber keinem davon mit Wert: Ein Name dort, der einen Parameter meint, ist ungesehen und `E-NAME-01` ([[DEFOP-39]]). Ein Parameter `_` bindet nichts ([[DEFOP-36]]): Der Prüfer legt ihn unter die Parameter wie jeden anderen, aber `_` ist kein Name ([[READ-08]]), und nichts sucht ihn dort. Heißt ein Parameter wie eine der siebzehn Kernformen, meldet der Prüfer `E-NAME-04` ([[LET-10]]):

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
        if not isinstance(q, Seq):
            return None
        word = p.text.partition('/')[2] if isinstance(q.items[0], Prefixed) else p.text[1:]    # MOD-24 reports it
        if text_of(q.items[0]).partition('{')[0] != word or len(q.items) not in (2, 4):
            return None
        if len(q.items) == 4 and text_of(q.items[2]) != ':default':
            return None
        named.append((p, q))
        k += 2
    return positional, named


DEFOP_FAULTS = []         # functions(defop, facts) -> True where a later chapter finds that it is not written as it must be, which they note (chapter 59)


@scanner('defop')
def scan_defop(node, scope, owner, facts):
    binding = next((b for frame in scope if isinstance(frame, TopLevel) for b in frame.defined if b.place == node.path), None)
    if binding is not None:
        facts.bindings.append(binding)
        facts.note('defop-names', (node, binding))
    if len(node.path) > 1:
        facts.note('nested-defops', node)
        return nameless(node, scope, facts)
    parts = defop_parts(node)
    if parts is None:
        facts.malformed.append((node.line, 'defop ist nicht als (defop name [(p Typ) …] -> Typ körper) geschrieben'))
        return nameless(node, scope, facts)
    name, params, result, body = parts
    if options_fault(body) is not None:
        line, text = options_fault(body)
        facts.malformed.append((line, f'defop {name.text}: {text}'))
        return nameless(node, scope, facts)
    if param_parts(params) is None:
        facts.malformed.append((node.line, f'die Parameter von {name.text} sind nicht als (p Typ) oder :p (p Typ :default wert) geschrieben'))
        return nameless(node, scope, facts)
    if any(fault(node, facts) for fault in DEFOP_FAULTS):
        return nameless(node, scope, facts)
    facts.note('defops', (node, binding or Binding(name.text, name.line, node.path, None)))    # a defop named _ too, whose binding no use finds (DEFOP-37)
    if split_options(body) is None:
        return unread(node, scope, facts, 'options', f'defop {name.text} in Zeile {node.line} hat Angaben, die das Modell nicht kennt')
    frame = Frame([bound_as(p.items[0], node.path, i) for i, p in enumerate(params) if not is_keyword(p)], len(params))
    facts.bindings.extend(frame.bindings)
    facts.note('defop-bodies', node)
    hidden = Frame(frame.bindings)                       # a default does not see the parameters (DEFOP-39)
    for word, p in param_parts(params)[1]:
        for default in p.items[3:]:
            start = len(facts.uses)
            scan(default, scope + (hidden,), None, facts)
            for use in facts.uses[start:]:
                if any(use.binding is b for b in frame.bindings):
                    use.how = 'unseen'
    for e in split_options(body)[1]:
        scan(e, scope + (frame,), None, facts)
```

![[DEFOP-21]]

![[NR-70]]

![[DEFOP-10]]

![[DEFOP-34]]

![[DEFOP-42]]

![[DEFOP-43]]

![[NR-87]]

![[DEFOP-38]]

![[DEFOP-39]]

![[NR-48]]

![[DEFOP-36]]

![[DEFOP-37]]

Für die Regeln unten sammelt der Prüfer die Aufrufe eines `defop` und die Orte im Programm, an denen eine Zelle entsteht oder der Kontext gelesen wird: `prev`, `every-when` und `(entered?)`. Ob ein solcher Ort im Körper eines `defop` liegt, fragt er auch durch die Aufrufe im Körper hindurch und durch die bloßen Namen dort, die für einen Aufruf stehen ([[FN-05]]). Was sonst liest, etwa `tick-rate` und `(control x)`, kennen erst spätere Kapitel; sie hängen es an `READERS` an ([[PORT-22]]).

```python
def meant_operators(facts):
    """The defop that a use of a name means, by the binding of the use. A name that is like a hole means none (FIND-12)."""
    return {id(b): node for node, b in facts.notes.get('defops', []) if b.name not in facts.notes.get('like-holes', ())}


def operator_calls(facts):
    """The calls of a defop on the top level: (call, the defop)."""
    defops = meant_operators(facts)
    return [(call, defops[id(head.binding)]) for call, head in facts.notes.get('calls', []) if id(head.binding) in defops]


def state_places(facts):
    """Where a cell arises or the context is read (kern 3 Nr. 1, 4.4 Nr. 1); a prev over a hole makes none (HOLE-04)."""
    return ([p.place for p in facts.notes.get('prevs', []) if not is_blank(p.of)] + [n.path for n in facts.notes.get('every-whens', [])]
            + [n.path for n in facts.notes.get('entered', [])] + [n.path for n, what in library_cells(facts)])


READERS = []              # functions(facts) -> [(line, path, what)]: where the program reads something other than (entered?) (chapter 61)


def readings(facts):
    """Each place where the program reads something other than (entered?): (line, path, what it reads)."""
    return [entry for reads in READERS for entry in reads(facts)]


def in_body(defop, places, facts):
    """Does one of these places lie in the body of the defop or in the body of a defop it calls or names as a value (FN-05)?"""
    todo, seen = [defop], set()
    while todo:
        node = todo.pop()
        if id(node) in seen:
            continue
        seen.add(id(node))
        if any(lies_in(place, node.path) for place in places):
            return True
        todo += [callee for use, callee in operator_names(facts) if lies_in(use.path, node.path)]
    return False
```

## Der Name und der Aufruf

Ein eigenes Rechenzeichen, ein `defop` mit dem Namen `+`, `-`, `*` oder `/` für einen Typ des Programms, ist kein Name ([[SIGN-02]]). Der Leser gibt ihm einen Namen, den kein Text schreiben kann, sein Zeichen mit den Typen seiner Parameter ([[84-own-signs]]); an der Klammer darin erkennen es die Regeln, die es ausnehmen.

```python
def is_sign(name):
    """The name the reader gives an own sign, such as *(Matrix Vektor) (84-own-signs): no word of a text holds a bracket (READ-01)."""
    return '(' in name
```

Bevor eine Instanz rechnet, fragt der Operator die späteren Kapitel, ob das Modell anhalten muss ([[DEFOP-02]]); [[53-purity]] zählt dort die Tiefe der Rekursion.

```python
CALLING = []              # functions(instance, env, run) -> the run in which an instance computes (chapter 53)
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

![[DEFOP-40]]

## Parameter und `let` im Körper

![[DEFOP-13]]

![[DEFOP-09]]

![[DEFOP-14]]

## Eine Instanz je Aufrufstelle

![[DEFOP-03]]

![[DEFOP-04]]

## Wann ein Operator Zustand hat

Ob ein Operator Zustand hat und was er an der Stelle seines Aufrufs liest, leitet der Prüfer am Text ab, durch die Aufrufe im Körper hindurch ([[DEFOP-19]], [[DEFOP-17]]). An jedem Aufruf gibt er beides mit dem Weg dorthin an die Regeln weiter, die es brauchen (`DERIVED` in [[20-expressions]]): an den `fn` ([[FN-12]], [[FN-13]], [[FN-17]]), an den Startwert ([[PREV-09]], [[DEFOP-18]]), an das `:init` eines Lesers ([[PORT-31]]), an das im Kopf einer Island ([[PORT-22]]) und an [[53-purity]].

Was ein Operator liest und ob er wirkt, sucht das Modell an diesen Stellen in seinem Körper und in den Operatoren, die er aufruft: im `:init` im Kopf einer Island, wo der Prüfer `E-FREI-01` meldet, wenn einer von ihnen liest, auch den Kontext mit `(entered?)`, oder wirkt ([[PORT-22]]), im `:default`, in den Grenzen und im `:slew` eines `Control`, wo der Prüfer `E-FREI-01` meldet ([[PORT-37]] bis [[PORT-39]]), im Vorgabewert eines benannten Parameters, wo er ebenso `E-FREI-01` meldet ([[DEFOP-38]]), im Körper eines `every-when`, wo Events zu lesen `E-TAKT-01` ist ([[EVERY-11]]) und ein `output` den Hinweis am Aufruf gibt ([[EFFECT-22]]), wo es bestimmt, welche Island einen Leser rechnet ([[ISLAND-34]], [[PORT-23]]), und in einem `fn`, der `tick-dt` oder `tick-rate` liest ([[FN-19]] in [[60-islands]]).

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

## Was ein Körper erreicht

Zum Körper einer Form gehören für manche Regeln auch die Operatoren, die er aufruft, und die Funktionen, deren Namen er liest, mit den Namen, die sie binden: für die zwei Hinweise eines Cues ([[RESET-05]], [[EVERY-15]] in [[63-transitions]]) und für die Wege von Events über die Grenze eines `every-when` ([[61-ports]], [[60-islands]]). Das weiß der Prüfer erst in diesem Kapitel, wenn der Gang fertig ist (`AFTER` in [[20-expressions]]).

```python
def reached(places, facts, but=()):
    """These places and the bodies of the defop they call or name and of the fn whose names they read, also through those;
    what stands at one of the places of but calls nothing."""
    named = [(node, owner) for node, owner in facts.notes.get('fns', []) if owner is not None]
    todo, seen = list(places), []
    while todo:
        p = todo.pop()
        if p not in seen:
            seen.append(p)
            todo += [defop.path for call, defop in calls_and_names(facts) if lies_in(call.path, p) and not any(lies_in(call.path, b) for b in but)]
            todo += [node.path for node, owner in named for u in facts.uses if u.binding is owner and lies_in(u.path, p)]
    return seen
```

## Der bloße Name als Funktionswert

Der bloße Name eines Operators, anders als am Kopf eines Aufrufs, ist ein Funktionswert (kern 3 Nr. 4, [[FN-05]]): Er steht für den `fn`, der den Operator an diesem Ort aufruft, und liest dort, wo der Name steht ([[FN-16]]). Der Lauf legt die Instanz deshalb an den Ort des Namens, nicht an den Ort, an dem der Wert aufgerufen wird. Hat der Operator Zustand, ist der Name `E-REIN-01` ([[FN-15]]); hat er eine Wirkung, hält das Modell an (Kasten `effect-purity` in [[62-effects]]). Ruft der Wert, den ein `let` an den Namen bindet, ihn in einem anderen Kontext auf, als der Name steht, gibt `check` den Hinweis aus [[FN-17]] ([[FN-16]]); ebenso am Aufruf eines `defop`, der eine Funktion übergibt, die er in einem anderen Kontext aufruft ([[FN-24]]). Als Aufruf und als Funktionswert zählt der Name auch für einen Kreis ([[PURE-25]]).

Wie ein `fn` schreibt der bloße Name das Bit der obersten Ebene, wenn er ausgewertet wird ([[FN-03]]): Seine Instanz kann es in einem späteren Tick lesen. Hier ruft `spaeter` den Operator `frisch` erst im zweiten Tick auf. Die Instanz liegt am Ort des Namens auf oberster Ebene, und ihr `(entered?)` ist dort nach dem ersten Tick nicht mehr wahr ([[ENTER-03]]); wer das Bit erst beim ersten Aufruf schriebe, bekäme im zweiten Tick `true`. Den Hinweis gibt [[FN-24]]:

```fuga finding=W-HINWEIS-03@5 value=false,false,false
(defop frisch [] -> Bool (entered?))
(defop spaeter [(g (Fn [] Bool)) (k Int)] -> Bool
  (if (> k 1) (g) false))
(let [n (+ (prev n 0) 1)]
  (spaeter frisch n))
```

```python
def operator_names(facts):
    """Each use of the name of a defop on the top level, at the head of a call or as a function value: (use, the defop)."""
    defops = meant_operators(facts)
    return [(use, defops[id(use.binding)]) for use in facts.uses if id(use.binding) in defops]


def bare_operator_names(facts):
    """The uses of the name of a defop that are no head of a call: function values (kern 3 Nr. 4)."""
    heads = {id(head) for head in facts.notes.get('called', [])}
    return [(use, defop) for use, defop in operator_names(facts) if id(use) not in heads]


def calls_and_names(facts):
    """The calls of operators, and their bare names, each of which stands for a fn that calls the operator there (FN-05)."""
    key = 'calls-and-names', len(facts.uses), *(len(facts.notes.get(k, ())) for k in ('calls', 'called', 'defops', 'like-holes'))
    if key not in facts.notes:                            # once for as many uses and calls as there are: what follows calls asks at each step
        facts.notes[key] = operator_calls(facts) + bare_operator_names(facts)
    return facts.notes[key]


@dataclass
class Bare:
    """The bare name of a defop: the fn that calls the operator at the place of the name (FN-16)."""
    operator: object
    name: object

    @property
    def unread(self):
        return self.operator.unread

    def __call__(self, args, run, call):
        return self.operator.__call__(args, run, self.name)    # not self.operator(…): a C call for Python (PURE-59)


def bare(value, node, called, run):
    if not isinstance(value, Operator) or called:
        return value
    top_level_runs(run)                                  # like a fn: the instance may read the bit of the top level in a later tick
    return Bare(value, node)


MEANINGS.append(bare)


UNBOUND_STATE = []        # functions(use) -> what to say of the bare name of an operator of the library that has state, None where nothing is (chapter 73)


@rule('FN-15')
def stateful_name_as_value(facts):
    """E-REIN-01 at the bare name of a defop that has state; at one with an effect, the model stops (effect-purity)."""
    effects = [e.path for e in facts.notes.get('effects', [])]
    for use, defop in bare_operator_names(facts):
        cell = way_to_cell(defop, facts)
        if cell is not None and not any(lies_in(use.path, fn.path) for fn, owner in facts.notes.get('fns', [])):    # in a fn FN-13 reports it
            yield Finding('E-REIN-01', use.line, f'der Name {use.name} steht als Funktionswert für einen Operator mit Zustand: {cell}')
        if in_body(defop, effects, facts):
            leave_open(facts, 'effect-purity', f'{use.name} in Zeile {use.line} steht als Funktionswert für einen Operator mit Wirkung')
    for use in facts.uses:
        if use.binding is None and not any(use is head for head in facts.notes.get('called', [])):
            yield from (Finding('E-REIN-01', use.line, said) for said in (state(use) for state in UNBOUND_STATE) if said is not None)


def bit_it_reads(part, facts):
    """The (entered?) that a fn, or the bare name of this defop, reads where it stands, as a text; None if it reads none."""
    return (reads_at_call if part.items[0].text == 'defop' else reads_where_it_stands)(part, facts)


def hints_at_names(facts, reads, between):
    """W-HINWEIS-03 where a name, whose expression in a let holds the bare name of a defop that reads at its call, or a
    further name of it, is called in another context than the bare name stands (FN-16, FN-17), as for a fn (hints_at_calls)."""
    for use, defop in bare_operator_names(facts):
        what = reads(defop)
        for call in calls_through(use.path, facts) if what is not None else ():
            if away_from(use, call, facts, between):
                yield call.path, use.path, hint(call, use, what, f'der Name {use.name}')


@rule('FN-16')
def hint_at_bound_name(facts):
    return [found for *_, found in hints_at_names(facts, lambda defop: bit_it_reads(defop, facts), contexts_between)]


def passed(call, defop):
    """The arguments of the call by the parameter they go to: (the name of the parameter, the argument)."""
    positional, named = param_parts(defop_parts(defop)[1])
    args = call.items[1:]
    pairs = [(p.items[0].text, a) for p, a in zip(positional, args)]
    words = {w.text: p.items[0].text for w, p in named}
    rest = args[len(positional):]
    return pairs + [(words[w.text], a) for w, a in zip(rest[::2], rest[1::2]) if is_keyword(w) and w.text in words]


METHOD_CALLS = []         # functions(facts) -> [(call, the methods it may run)] for the calls of methods (59-interfaces)


def uses_behind(head, facts):
    """The use of a name at the head of a call and, where a let binds that name to another one, the use of that one, and so on."""
    if 'standing' not in facts.notes:
        facts.notes['standing'] = {value_place(u.path, facts): u for u in facts.uses}       # the name that gives a place its value
    standing, uses = facts.notes['standing'], [head]
    for use in uses:
        bound = [b.place + (1, 2 * b.index + 1) for frame in facts.notes.get('lets', []) for b in frame.bindings if b is use.binding]
        uses += [standing[place] for place in bound if place in standing and standing[place] not in uses]
    return uses


def meant_by(head, facts):
    """The defop or the fn that the name at the head of a call stands for, also a second name; None where it is something else."""
    last = uses_behind(head, facts)[-1].binding
    fns = [fn for fn, owner in facts.notes.get('fns', []) if last is not None and let_binding(value_place(fn.path, facts), facts) is last]
    return fns[0] if fns else meant_operators(facts).get(id(last))


def named_calls(facts):
    """The calls of a defop under any name: (call, the defop)."""
    return [(call, form) for call, head in facts.notes.get('calls', []) for form in [meant_by(head, facts)] if form is not None and form.items[0].text == 'defop']


def operators_written(facts):
    """The defops and the methods of the instances, each as its form."""
    return [node for node, b in facts.notes.get('defops', [])] + [m for node in facts.notes.get('instance-forms', []) for m in node.items[3:]]


def forms_run(call, facts):
    """The defop, the fn or the methods whose body this call may run, under any name; none where it calls anything else."""
    form = next((meant_by(head, facts) for c, head in facts.notes.get('calls', []) if c is call), None)
    return [form] if form is not None else [m for find in METHOD_CALLS for c, methods in find(facts) if c is call for m in methods]


def calls_into(form, facts):
    """The calls that run the body of this defop, this fn or this method, under any name."""
    return ([call for call, head in facts.notes.get('calls', []) if meant_by(head, facts) is form]
            + [call for find in METHOD_CALLS for call, methods in find(facts) if any(form is m for m in methods)])


def parameters_given(path, facts):
    """The call that gets the expression at this path as an argument, and the parameter it goes to, where the call is one
    of a defop or of a fn a let binds, or one for each method that the call of a method may run (IFACE-42)."""
    call, head, at = next(((call, head, k) for call, head in facts.notes.get('calls', [])    # a stage of a chain with what the chain puts in (DEFOP-31)
                           for k, e in enumerate(call.items[1:]) if e.path == path), (None, None, None))
    if call is None:
        return None, []
    node = meant_by(head, facts)
    if node is not None and node.items[0].text == 'defop':
        name = next((p for p, a in passed(call, node) if a.path == path), None)
        return call, [b for b in facts.bindings if b.place == node.path and b.name == name and b.index is not None]
    if node is not None:
        return call, [b for b in facts.bindings if b.place == node.path and b.index == at]
    forms = [m for find in METHOD_CALLS for c, methods in find(facts) if c.path == call.path for m in methods]
    return call if forms else None, [b for m in forms for b in facts.bindings if b.place == m.path and b.index == at]


def body_end(param, facts):
    """The place whose value a call of the defop or the fn with this parameter gives."""
    return node_at(facts, param.place).items[-1].path


def gives_back(path, facts):
    """The call that gives back the argument at this path: the value of its parameter arrives at the end of the body."""
    call, params = parameters_given(path, facts)
    known = facts.notes.setdefault('given-back', {})      # asked once for each parameter
    for param in params:
        if id(param) not in known:
            known[id(param)] = False                      # an operator that calls itself on the way to the end gives nothing back
            known[id(param)] = any(body_end(param, facts) in way_of(u.path, facts) for u in uses_of([param], facts))
    return call if any(known[id(param)] for param in params) else None


GIVES_BACK.append(gives_back)


def names_definition(b, facts):
    """Is this the name of a defop, a record, a case or a method? Such a name reads nothing."""
    return b.index is None or text_of(node_at(facts, b.place).items[0]) in ('defenum', 'definterface')


def says_nothing(b, facts):
    """Is this the name of a definition that is like a hole (FIND-12, TYPE-33), and none that a let or a parameter gives?"""
    return b.name in facts.notes.get('like-holes', ()) and names_definition(b, facts)


def loose_uses(facts):
    """The uses of the names that are like a hole, or of one that is so at this place (chapter 70)."""
    holes = facts.notes.get('like-holes', ())
    return [use for use in facts.uses if (use.name in holes or use.path in holes) and (use.binding is None or names_definition(use.binding, facts))]


def not_chosen(path, facts):
    """May this form call what it gets, or leave it be (FIND-17)? One that is written wrong itself (FIND-12), and a call whose
    operator is not chosen yet: with a hole at its head, with what is like one, with what such a call gives, or with a name
    there that a let binds to one of them."""
    apart = facts.notes.get('apart', {})
    places = [*(hole.path for hole in facts.notes.get('holes', [])), *apart, *(use.path for use in loose_uses(facts))]
    for place in places:
        named = let_binding(value_place(place, facts), facts)
        places += [use.path for use in facts.uses if use.binding is named is not None and use.path not in places]
        if place[1:] and place[-1] == 0 and is_call(node_at(facts, place[:-1])):
            places.append(place[:-1])                     # nor is what it gives
    return path in places


def functions_around(path, facts):
    """The fns and the defops that this place stands in."""
    return [form for form in (node_at(facts, path[:i]) for i in range(1, len(path))) if is_call(form) and form.items[0].text in ('fn', 'defop')]


def only_written(hole, facts):
    """Does the call around this hole want something written in the text there (HOLE-05), and so no name and no call?"""
    call = node_at(facts, hole.path[:-1]) if len(hole.path) > 1 else None
    return is_call(call) and hole.path in unwritten(call)


def naming_holes(function, facts):
    """The holes whose content may name this function: a defop or a method from anywhere, a fn by the name that a let binds to it,
    in that let, and by the parameter it is given to, in the body that has it, also where that gives it on."""
    places, scopes = [function.path], [] if function.items[0].text == 'fn' else [()]
    for place in places if not scopes else ():
        there = [b for b in (let_binding(place, facts), *parameters_given(place, facts)[1]) if b is not None]
        scopes += [b.place for b in there]
        places += [use.path for use in uses_of(there, facts) if use.path not in places]
    return [hole for hole in facts.notes.get('holes', []) if any(lies_in(hole.path, scope) for scope in scopes) and not only_written(hole, facts)]


def calling_holes(function, facts, through=()):
    """The holes whose content may call this function (FIND-17) from outside. A hole in one of the functions through which that
    call would go on calls none of them first."""
    return [hole for hole in naming_holes(function, facts) if not any(lies_in(hole.path, p) for p in (function.path, *through))]


def called_by_holes(function, facts, through=()):
    """May a hole call this defop or this method that no other name calls, not even one with two definitions (loose_uses)?"""
    return bool(calling_holes(function, facts, through)) and all(use.name != text_of(function.items[1]) for use in loose_uses(facts))


def called_elsewhere(param, facts, between, away, seen=()):
    """The way on which this parameter is called in another context than the body it belongs to, through the names a let
    binds to it and the defops and the fns it is passed on to, as a text; None if there is none. An operator of the
    library, or what else gets it, counts as calling it there (FN-23), but what only gives it back calls it nowhere.
    away: the way here went through another context."""
    if (id(param), away) in seen:
        return None
    node = node_at(facts, param.place)
    head = node.items[0].text
    own = node.items[1].text if head == 'defop' else f'{"der fn" if head == "fn" else "die Methode"} in Zeile {node.line}'
    calls = {id(head): call for call, head in facts.notes.get('calls', [])}
    for use in uses_of([param], facts):
        for place in way_of(use.path, facts):
            if let_binding(place, facts) is not None or place == body_end(param, facts) or not_chosen(place[:-1], facts):
                continue
            to, its = parameters_given(place, facts)
            if to is not None and not its:                # a parameter _, or one of a defop whose body the checker does not read
                continue
            call = to if its else calls.get(id(use), use)
            there = ' in einem anderen Kontext' if between(node, call, facts) else ''
            if its:
                rests = [called_elsewhere(p, facts, between, away or there != '', seen + ((id(param), away),)) for p in its]
                rest = next((r for r in rests if r is not None), None)
                if rest is not None:
                    return f'{own} übergibt {param.name} in Zeile {call.line}{there} an {to.items[0].text}, {rest}'
            elif away or there:
                return f'{own} {"ruft" if id(use) in calls else "gibt"} {param.name} in Zeile {call.line}{there} {"auf" if id(use) in calls else "weiter"}'
    return None


def hints_at_passing(facts, reads, between):
    """W-HINWEIS-03 at the call of a defop or a method that passes a function which reads where it stands, a fn or the bare name of a
    defop, itself or under a name a let binds to it, to a parameter the defop calls in another context (FN-24); the hint
    names the way."""
    parts = [(fn, fn) for fn, owner in facts.notes.get('fns', [])] + bare_operator_names(facts)
    parts = [(at, what, arrivals(at.path, facts)) for at, part in parts for what in [reads(part)] if what is not None]
    for call in [call for find in [named_calls, *METHOD_CALLS] for call, _ in find(facts)] if parts else ():
        for arg in call.items[1:]:
            params = parameters_given(arg.path, facts)[1]
            ways = [(at, what, called_elsewhere(param, facts, between, away_from(at, call, facts, between)))
                    for at, what, places in parts if arg.path in places for param in params]
            ways = [w for w in ways if w[2] is not None]
            if ways:
                at, what, way = ways[0]
                yield call.path, at.path, Finding('W-HINWEIS-03', call.line, f'die Funktion aus Zeile {at.line} liest {what} dort, wo sie steht; {way}')
                break                                     # one hint for the call, also where it passes several (FIND-06)


@rule('FN-24')
def hint_at_passing_call(facts):
    return [found for *_, found in hints_at_passing(facts, lambda part: bit_it_reads(part, facts), contexts_between)]
```

## Die Pipe

`|>` ist eine Umschreibung (kern 1.2, K2): Der Leser setzt den Aufruf, für den sie steht, an ihre Stelle, bevor ein Prüfer den Text sieht (`modules_read` in [[70-modules]]). Eine Pipe, die anders geschrieben ist, bleibt stehen, und der Prüfer meldet sie.

![[DEFOP-29]]

![[DEFOP-31]]

![[DEFOP-32]]

![[DEFOP-41]]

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

Auch einen Hinweis, der vom Körper abhängt, gibt es dann nicht, hier `W-HINWEIS-03` ([[FN-24]]):

```fuga clean open=options
(defop wende [(g (Fn [] Bool))] -> Bool :gpu (if true (g) false))
(wende (fn [] (entered?)))
```

```fuga clean open=options
(defop eins [(g (Fn [] Bool))] -> Int :gpu 1)
(defop weiter [(h (Fn [] Bool))] -> Int
  (if true (eins h) 0))
(weiter (fn [] (entered?)))
```

> [!missing] instances
> "Derselbe Operator mit Zustand in mehreren Zweigen sind mehrere Instanzen; `check` warnt (S5, W01)." (kern 4.5 Nr. 5; im Fehlerkorpus `W-ZUSTAND-01`) Mehrere Instanzen hat das Modell schon ([[DEFOP-03]]); die Warnung gibt es nicht. Es hält an, wo ein `defop`, der Zustand hat ([[DEFOP-19]]), an mehr als einer Stelle aufgerufen wird und eine davon in einem Zweig steht ([[DEFOP-04]]); ebenso bei den Operatoren mit Zustand aus [[83-state-operators]] und an `delay` ([[89-native]]).

`defop-` und `defprocess` sind keine Formen des Modells: `defop-` gehört zur Sichtbarkeit in der offenen Gruppe NH, und für `defprocess` im Korpus steht heute ein `defop` mit einem Ablauf ([[91-sequences]]). Einen `defnative` liest der Prüfer als `defop` mit fremdem Körper ([[89-native]]). An den beiden anderen hält er an wie an jedem Kopf, den er nicht kennt (Kasten `library` in [[20-expressions]]), und den Namen, den sie definieren, kennt er nicht:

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
