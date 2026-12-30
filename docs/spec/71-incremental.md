---
type: chapter
title: "Inkrementelles Rechnen"
status: draft
date: 2026-12-17
needs:
  - "[[30-names]]"
  - "[[61-ports]]"
  - "[[62-effects]]"
  - "[[63-transitions]]"
  - "[[64-collections]]"
  - "[[65-stored]]"
  - "[[66-gpu]]"
  - "[[69-swap]]"
---
# Inkrementelles Rechnen

Das Kapitel bringt die Regeln des Pakets Inkrementelles Rechnen ([[ADR-0085]]) zu `kern.md` 7 Nr. 13 bis 18: was in einem Tick gerechnet wird, was stehen bleibt, was klein ist, wem das gehört, was steht, und was mit Zustand und Fehlern geschieht. Gerechnet wird nur, was in diesem Tick gebraucht wird ([[INCR-01]]); das setzt das Modell um, denn es ändert, wo ein Fehler existiert. Was stehen bleibt, ändert keinen Wert, keinen Zustand, keinen Fehler und keine Wirkung ([[ZS-30]]); das Modell rechnet deshalb alles, was gebraucht wird, und zeigt in einem Bericht, was die Runtime stehen lassen muss und was sie stehen lassen darf.

## Der Bericht

`report(text, ticks=4, size=None)` rechnet ein Programm wie `run_session` in [[65-stored]], auch über einen Swap oder Neustart, und schreibt dabei je Ausdruck, der nicht klein ist, und je Kontext eine Zeile: ein Zeichen je Tick, dann den Ausdruck, dann, wo er in einem Element oder in einem Aufruf steht, den Kontext. `L` heißt, er läuft; `S`, er steht und gibt den Wert vom letzten Mal; `D`, er darf laufen oder stehen; `-`, niemand braucht ihn. Die Zeilen folgen der Stelle des Ausdrucks im Programm. Wo ein Ausdruck läuft, steht, darf oder nicht gebraucht wird, sagen die Regeln dieses Kapitels; der Bericht schreibt es nur auf.

Der Bericht sieht `main` rechnen: Er hängt sich an jede Form, die über eine Sammlung läuft oder eine Liste baut ([[INCR-17]]), an jedes Listenliteral, an jede Form, die liest, was kein Name des Programms hält, an `now`, `wall-clock`, `tick-dt` und `tick-rate` und an das, was `READ` in [[20-expressions]] weitergibt ([[INCR-09]]), an jeden Aufruf eines Operators, einer Methode und einer Funktion, an jede Bindung, die wartet ([[LET-05]]), an den Beginn jedes Ticks von `main` und an jeden Neustart ([[65-stored]]); danach ist das Modell wieder, wie es war. Jeder Ausdruck merkt sich seine Eingänge von der Auswertung, nach der er zuletzt lief. Nach einem Swap ist ein Ausdruck derselbe, wenn der Swap ihn wiederfindet ([[INCR-40]]); seine Zeile geht dann weiter, geschrieben wie in der neuen Fassung. Nach einem Neustart steht nichts mehr ([[STORE-21]]), und beginnt mit ihm ein anderes Programm, bekommt jeder Ausdruck eine neue Zeile. Mit `told`, den Zeichen eines Berichts davor, lässt der Bericht stehen, was dort steht oder stehen darf, und gibt dafür den Wert vom letzten Mal; so rechnet `both_runs` den zweiten Lauf, den [[ZS-30]] mit dem ersten vergleicht.

```python
START = 'start'               # what a prev reads where its cell holds nothing yet


def node_at(trees, path):
    """The node of the program at this written place."""
    node = trees[path[0]]
    for i in path[1:]:
        node = node.items[i]
    return node


def ended(path):
    """Is this the place of an element, which begins anew when it ends (EACH-16)?"""
    return isinstance(path[-1], tuple)


PART = 'part'                # the step from a mix to a call of an instance in it: (PART, the how manieth of that instance)


@dataclass
class Seen:
    """One expression that is not small, in one context: its letter in each tick, and the tick and inputs of the last
    evaluation after which it ran."""
    node: object
    where: str
    letters: dict = field(default_factory=dict)
    anchor: tuple = None      # (tick, inputs, whether an input changed and came back since then, INCR-08)


@functools.lru_cache(maxsize=1024)
def small_form(trees, path, gpu):
    """Is the form at this place small, since its work on the GPU is fixed (INCR-15)?"""
    return not not_small(node_at(trees, path), facts_of(trees), gpu)


class Report:
    """What stands: for each expression, by the version and the place at which main first computed it, what the report
    says of it (seen) and its last value (held); by its place in the version of now, which expression it is (now); and
    what the cells held in each tick, by the cell of the version of now (given). A version is named by the tick before it."""
    def __init__(self, told=None):
        self.told, self.held, self.seen, self.now, self.given = told, {}, {}, {}, {}
        self.tick, self.begun, self.run, self.trees = 0, 0, None, None
        self.contexts, self.frames, self.operators, self.reads, self.lacks = [], [], [], [], []

    def defined(self, trees):
        """The program of this tick; in a new version, what the swap finds is the same expression (INCR-40). parts: the methods
        each mix of it called so far, by its place."""
        if trees is self.trees:
            return
        self.over()
        if self.tick == self.begun:
            self.now, self.given = {}, {}
        else:
            self.now, self.given = swapped(self, trees)
        self.trees, self.version, self.parts = trees, self.tick, {}

    def restarted(self):
        """After a restart nothing stands (STORE-21, INCR-19); a program that begins with it finds nothing."""
        for s in self.seen.values():
            s.anchor = None
        self.begun = self.tick

    def over(self):
        """The tick before is over: what its cells held, and what ended in it (INCR-19)."""
        if self.run is not None:
            self.given[self.tick] = held_in(self, self.run)
            ended_with(self, self.run.anew)
            self.run = None

    def entered(self, turn, env, run, enter):
        if turn.name == 'main':
            self.over()
            self.tick, self.run = self.tick + 1, run
        return enter(turn, env, run)

    def occurrence(self, node, run, compute, inputs):
        """An expression that is not small: computed, its letter written down; in the second run, what stands or may
        stand gives the value it gave when it last computed."""
        if self.frames[-1:] == ['quiet'] or run.island is None or run.island.name != 'main':
            return compute()
        place = (tuple(self.contexts), node.path)
        key = self.now.setdefault(place, (self.version,) + place)
        if self.told is not None:
            if self.told.get(key, {}).get(self.tick) in ('S', 'D') and key in self.held:
                return self.held[key]
            value, _, lacks = self.within(node, compute)
            self.held[key] = value
            if lacks:
                del self.held[key]                        # INCR-25
            return all_of([value])[0]
        value, reads, lacks = self.within(node, compute)
        s = self.seen.setdefault(key, Seen(node, where(self, place)))
        s.node, s.where = node, where(self, place)        # after a swap, as it is written now
        before = s.letters.get(self.tick, 'S')             # behind :key it computes for each element (EACH-12), and a step may
        letter(self, s, node, run, {**inputs(), 'reads': reads})    # end and begin anew in one tick (chapter 91)
        s.letters[self.tick] = min(before, s.letters[self.tick], key='LDS'.index)
        if lacks:
            s.letters[self.tick], s.anchor = 'L', None    # INCR-25
        return all_of([value])[0]

    def quiet(self, compute):
        """Computes where nothing stands (INCR-21)."""
        self.frames.append('quiet')
        try:
            return compute()
        finally:
            self.frames.pop()

    def within(self, node, compute):
        """Computes the expression: its value or NoValue, what it read from outside, in the order in which it read it, and
        what in it had no value."""
        self.frames.append(node)
        self.reads.append([])
        self.lacks.append([])
        try:
            return tried(compute), self.reads.pop(), self.lacks.pop()
        finally:
            self.frames.pop()

    def lacked(self, run):
        """An expression has no value in this tick: so say all around it, also where it is caught (INCR-25)."""
        for lacks in self.lacks:
            lacks.append(NoValue)

    def read(self, evaluate):
        """A form that reads what no name of the program holds: a port, a control, a Stored, the bit of a context; or a
        name the island gives: what it gives is read by each expression it computes in (INCR-09). A picture of a file counts
        by what was read for it (READ), as whatever is small on the GPU does (INCR-33)."""
        def watched(*args):
            value = evaluate(*args)
            for reads in self.reads if not isinstance(value, Raster) else ():
                reads.append(value_of(self, value, self.run))
            return value
        return watched

    def waits(self, begin):
        """A binding that waits keeps where its let stands: the calls and expressions around it; and what it reads."""
        def init(w, *args):
            begin(w, *args)
            w.read = []
            w.around = tuple(list(a) for a in (self.contexts, self.frames, self.operators, self.reads, self.lacks))
        return init

    def binding(self, w, compute):
        """A binding that waits computes where its let stands, not where someone first needs it (LET-05, INCR-19)."""
        saved = self.contexts, self.frames, self.operators, self.reads, self.lacks
        self.contexts, self.frames, self.operators, self.reads, self.lacks = (list(a) for a in w.around)
        self.reads.append(w.read)
        try:
            return compute()
        finally:
            self.contexts, self.frames, self.operators, self.reads, self.lacks = saved

    def form(self, evaluate_form):
        """A form that runs over a collection or builds a list, or a list literal; a list literal written directly in
        another is one expression with it (INCR-06)."""
        def watched(node, env, run):
            if is_call(node) and small_form(self.trees, written(node.path), self.per_element(node.path)):
                return evaluate_form(node, env, run)
            outer = self.frames[-1] if self.frames and self.frames[-1] != 'quiet' else None
            if node.open == '[' and outer is not None and outer.open == '[' and outer.path == node.path[:-1]:
                return evaluate_form(node, env, run)
            return self.occurrence(node, run, lambda: evaluate_form(node, env, run), lambda: inputs(self, node, env, run))
        return watched

    def per_element(self, path):
        """Does this place of the run compute in a GPU body: does it, or a call or an element on the way there, stand in one?"""
        ways = [written(way[:i]) for way in (*self.contexts, path) for i, step in enumerate((*way, AT)) if step == AT]
        return any(written_on_the_gpu(tuple(k for k in way if not isinstance(k, tuple)), facts_of(self.trees)) for way in ways)

    def runs(self, call):
        """Is this a form that runs a function, not a call of a function that hides its name?"""
        return is_call(call) and built_in(node_at(self.trees, written(call.path)), facts_of(self.trees)) in LOOPS

    def called(self, call, compute):
        """A fn computes where it is called (INCR-20); where a form calls it, nothing stands in its runs (INCR-21)."""
        if self.runs(call):
            return self.quiet(compute)
        self.contexts.append(call.path)
        try:
            return compute()
        finally:
            self.contexts.pop()

    def operator(self, defop, args, run, call, compute):
        """A call of a defop: in a call that closes a circle of calls nothing stands (INCR-21); a written call that is
        not small is an expression of its own (INCR-18), with the code of the defop as an input (INCR-12). An instance
        with which the library mixes is part of that mix (mix)."""
        facts = facts_of(self.trees)
        if self.closes_circle(defop, facts):
            return self.quiet(compute)
        self.operators.append(defop)
        try:
            head = written(call.path) + (0,)
            if not any(u.path == head and u.binding is not None for u in uses_leading_to(defop, facts)) or not large(defop, facts, self.per_element(call.path)):
                return compute()
            return self.occurrence(call, run, compute, lambda: {'code': code_of(self.trees, call.path),
                                                                 'args': [value_of(self, a, run) for a in args]})
        finally:
            self.operators.pop()

    def closes_circle(self, defop, facts):
        """Does a call of it lie in a call that it leads back to?"""
        return any(a.path == defop.path or comes_back(defop, a, facts) for a in self.operators)

    def method(self, form, args, run, call, compute):
        """A method computes like a defop; where a form calls it, nothing stands in its runs (INCR-21)."""
        if self.runs(call):
            return self.quiet(compute)
        if call.path not in self.parts:
            return self.operator(form, args, run, call, compute)
        self.parts[call.path].append(form.path)           # a mix calls it once for each part of its type, each call a context (INCR-19)
        self.contexts.append(call.path + ((PART, self.parts[call.path].count(form.path)),))
        try:
            return self.operator(form, args, run, call, compute)
        finally:
            self.contexts.pop()


    def mix(self, node, typ, values, run, compute):
        """What the library mixes with instances that are not small is one expression too, in a circle of calls as in one of
        them; what it mixes and how much of each are its inputs."""
        self.parts[node.path] = []
        facts = typing(facts_of(self.trees)).facts
        taken = instances_at('Lerp', typ, facts.notes['instance-of'], facts.notes['fields'])
        if any(self.closes_circle(method, facts) for inst in taken for method in inst.items[3:]):
            return self.quiet(compute)
        if small_form(self.trees, written(node.path), self.per_element(node.path)):
            return compute()
        return self.occurrence(node, run, compute, lambda: {'code': code_of(self.trees, node.path),
                                                            'args': [value_of(self, v, run) for v in values]})


def where(report, key):
    """The context of an expression, in words: the elements and the calls it lies in (INCR-19, INCR-20); of a mix that calls
    an instance more than once, also the how manieth call (often)."""
    words, often = [], {path[:-1]: path[-1][1] for path in key[0] if isinstance(path[-1], tuple)}
    for path in [p for p in key[0] if not isinstance(p[-1], tuple)] + [key[1]]:
        for i, step in enumerate(path):
            if step == AT and not isinstance(path[i - 1], tuple):          # an instance; after an element, its body
                words.append(f'im Aufruf {text_of(node_at(report.trees, written(path[:i])))}'
                             + (f' zum {often[path[:i]]}. Mal' if often.get(path[:i], 1) > 1 else ''))
            if isinstance(step, tuple) and step[:1] == (EACH,):
                keyed = ':key' in each_parts(node_at(report.trees, written(path[:i])))[1]
                words.append(f'beim Schlüssel {show_value(step[1])}' if keyed else f'im Element {step[1]}')
        if path in key[0]:
            words.append(f'im Aufruf {text_of(node_at(report.trees, written(path)))}')
    return ', '.join(dict.fromkeys(words))


def watching(report, text, ticks, size):
    """What main gives over the versions of the text (run_session), while the report watches."""
    saved = (dict(FORMS), BRACKETS['['], Function.__call__, Bare.__call__, Operator.__call__, Turn.enter, Waiting.__init__,
             Waiting.needed, list(DEFINED), list(RESTARTED), dict(NAMES), list(LACKING), Bound.__call__, MIXED[0], READ[0])
    function, bare, operator, enter, begin, needed = saved[2:8]
    for head in READING:
        FORMS[head] = report.read(saved[0][head])
    for head in LOOPS:
        FORMS[head] = report.form(FORMS[head])            # count runs over a list or reads a folder
    for name in READ_NAMES:
        NAMES[name] = report.read(saved[10][name])
    READ[0] = report.read(READ[0])
    BRACKETS['['] = (saved[1][0], report.form(saved[1][1]))
    Function.__call__ = lambda f, args, run, call: report.called(call, lambda: function(f, args, run, call))
    Bare.__call__ = lambda b, args, run, call: report.called(call, lambda: bare(b, args, run, call))
    Operator.__call__ = lambda o, args, run, call: report.operator(o.node, args, run, call, lambda: operator(o, args, run, call))
    Bound.__call__ = lambda b, args, run, call: report.method(b.method, args, run, call, lambda: saved[12](b, args, run, call))
    MIXED[0] = report.mix
    Turn.enter = lambda t, env, run: report.entered(t, env, run, enter)
    Waiting.__init__ = report.waits(begin)
    Waiting.needed = lambda w: report.binding(w, lambda: needed(w))
    DEFINED.append(lambda trees, env: report.defined(trees))
    RESTARTED.append(report.restarted)
    LACKING.append(report.lacked)
    try:
        return run_session(text, ticks, size)
    finally:
        FORMS.update(saved[0])
        NAMES.update(saved[10])
        BRACKETS['['] = saved[1]
        Function.__call__, Bare.__call__, Operator.__call__, Turn.enter, Waiting.__init__, Waiting.needed = saved[2:8]
        DEFINED[:], RESTARTED[:], LACKING[:] = saved[8], saved[9], saved[11]
        Bound.__call__, MIXED[0], READ[0] = saved[12:]


def report(text, ticks=4, size=None):
    """For each expression that is not small and each context, one line: a letter per tick, the expression, and
    where it stands."""
    r = Report()
    watching(r, text, ticks, size)
    for key, s in sorted(r.seen.items(), key=lambda kv: written(kv[1].node.path)):
        where_ = f'  ({s.where})' if s.where else ''
        print(' '.join(s.letters.get(t, '-') for t in range(1, r.tick + 1)) + '  ' + text_of(s.node) + where_)


def both_runs(text, ticks=4, size=None):
    """What main gives in each tick, its value and its effects: once computing all that is needed, once letting stand
    what the report of the first run says stands or may stand."""
    naive = Report()
    first = watching(naive, text, ticks, size)
    holding = Report({key: s.letters for key, s in naive.seen.items()})
    return first, watching(holding, text, ticks, size)
```

Der Zähler läuft in jedem Tick; der `fold` über die Liste läuft einmal und steht danach, die Liste ebenso:

```pycon
>>> report('(let [n (+ (prev n 0) 1)] (+ n (fold 0 [1 2 3] (fn [a x] (+ a x)))))')
L S S S  (fold 0 [1 2 3] (fn [a x] (+ a x)))
L S S S  [1 2 3]
>>> both_runs('(let [n (+ (prev n 0) 1)] (+ n (fold 0 [1 2 3] (fn [a x] (+ a x)))))')
([(7, []), (8, []), (9, []), (10, [])], [(7, []), (8, []), (9, []), (10, [])])
```

Nach dem Bericht ist das Modell wieder, wie es war, auch wo er `now` gelesen hat; die Liste liest es und läuft deshalb in jedem Tick ([[INCR-13]]):

```pycon
>>> vorher = dict(NAMES), dict(FORMS)
>>> report('(count [(seconds now)])')
L L L L  (count [(seconds now)])
L L L L  [(seconds now)]
>>> (dict(NAMES), dict(FORMS)) == vorher
True
```

Ein Neustart beginnt `main` wie beim ersten Start ([[STORE-21]]), und was stand, endet mit seinem Kontext ([[INCR-19]]); was gebraucht wird, läuft wie beim ersten Mal, auch wo der Neustart mit einem anderen Programm beginnt:

```pycon
>>> report('(let [n (+ (prev n 0) 1)] (+ n (count [1 2])))\n;; === restart 2')
L S L S  (count [1 2])
L S L S  [1 2]
>>> report('(count [1 2])\n;; === restart 2\n(+ 0 (count [1 2]))')
L S - -  (count [1 2])
L S - -  [1 2]
- - L S  (count [1 2])
- - L S  [1 2]
```

Was eine andere Island rechnet, zeigt der Bericht nicht; er sieht nur `main`:

```pycon
>>> report('(defisland a :tick 30 :out [(n Int :init 0)] (send (count [1 2]) -> n))\n(fold 0 [3] (fn [a x] (+ a x)))', ticks=2)
L S  (fold 0 [3] (fn [a x] (+ a x)))
L S  [3]
```

## Gebraucht

![[INCR-01]]

![[INCR-02]]

![[INCR-03]]

![[INCR-04]]

![[INCR-05]]

![[INCR-32]]

## Rechnen nur bei Änderung

![[INCR-06]]

![[INCR-07]]

![[INCR-08]]

![[INCR-09]]

![[INCR-10]]

![[INCR-41]]

![[INCR-11]]

![[INCR-12]]

![[INCR-13]]

## Klein

![[INCR-14]]

![[INCR-15]]

![[INCR-16]]

![[INCR-17]]

![[INCR-18]]

![[INCR-42]]

![[INCR-33]]

![[INCR-34]]

## Je Kontext

![[INCR-19]]

![[INCR-20]]

![[INCR-21]]

![[INCR-22]]

![[INCR-40]]

## Zustand und Fehler

![[INCR-23]]

![[INCR-24]]

![[INCR-25]]

![[INCR-27]]

## Was `explain` zeigt

![[INCR-26]]

## Hinweise zu den Kosten

![[INCR-28]]

![[INCR-29]]

![[INCR-30]]

![[INCR-31]]

![[INCR-35]]

![[NR-130]]

![[INCR-36]]

![[INCR-37]]

![[INCR-38]]

![[INCR-39]]

![[NR-131]]

![[INCR-43]]

![[NR-255]]

## Was das Modell noch nicht enthält

> [!missing] memory
> Was steht, belegt Speicher, und stehende Raster zählen ins Budget ([[INCR-26]]). Das Modell kennt keinen Speicher und kein Budget; es zeigt, was steht, aber nicht, seit wann es mit wie viel Speicher steht.

> [!missing] small-instances
> „Klein“ gilt je Ausprägung (kern 9.4): Ob im Körper eines Operators oder eines `for-each` etwas steht, das nicht klein ist, kann an der Funktion hängen, die ein Aufruf als Argument gibt. Das Modell leitet „klein“ je Definition ab und je Seite, auf der sie rechnet ([[INCR-15]]). Wo es fragt, ob der Körper eines Operators oder eines `for-each` etwas rechnet, das nicht klein ist, und der Körper eine Funktion aufruft, die ein Parameter, ein Binder oder ein anderer Wert nennt als ein `fn` oder ein Operator, den ein `let` an den Namen bindet, hält es an ([[INCR-18]]), und auch, wo er eine Methode aufruft, von deren Instanzen eine klein ist und eine andere nicht. Ebenso, wo [[COLL-56]] fragt, ob im Körper eines `for-each` etwas je Element stehen bleibt, und der `for-each` im Körper eines `fn` oder eines Operators steht, der als Wert weitergeht: an einen Parameter, an einen anderen Namen oder an etwas anderes als eine Form über eine Sammlung.

> [!missing] gpu-work
> „Klein“ ist „auf der GPU feste Arbeit je Texel oder je Element“ ([[INCR-15]]). Das Modell erkennt feste Arbeit im Delegate von `generate`, an `for-each` und `filter` über einen Pool auf der GPU und in einem GPU-Körper an jeder Schleife, die Schritte zählt oder über eine Liste läuft ([[INCR-43]]). Steht im Körper des `for-each` über einen Pool Zustand (`nf-abschluss.md` Abschnitt 5, Punkt 4 nennt nur einen Pool „ohne Zustand“) oder in einem GPU-Körper eine andere Form, die auf der CPU nicht klein wäre, etwa ein Aggregat über einen Pool oder ein Raster, weiß es nicht, ob die Arbeit fest ist, und hält an, wo es darauf ankommt.

```fuga clean open=gpu-work size=2x1
(let [ps (pool Float :capacity 4 :init (fn [i] 1.5))]
  (generate (rel 1.0) (fn [p] (+ (seconds now) (sum ps)))))
```

```fuga clean open=gpu-work
(let [ps (pool Float :capacity 2 :init (fn [i] 1.5))]
  (for-each [p ps] (+ (prev p 0.0) (seconds now))))
```

> [!missing] rates
> Die Raten leitet das Modell je Name und je Seite ab, nicht je Ausprägung ([[INCR-28]]): Einem Parameter gibt es die Raten aller Argumente, mit denen seine Funktion auf dieser Seite aufgerufen wird, und `(entered?)` und dem Zustand in ihrem Körper die Raten der Kontexte und Resets um alle ihre Aufrufe ([[INCR-38]], [[INCR-39]]). Hat etwas, das nicht klein ist, eine Rate nur darüber, und läuft seine Funktion an einer Stelle im Körper eines `every-when` und an einer anderen außerhalb, weiß es nicht, ob die Rate zu einem Aufruf außerhalb gehört. Rufen `pool`, `retain`, `draw` oder `draw-strokes` die Funktion auf, gibt es jedem Parameter die Raten aller Argumente, mehr als nötig. Geht die Funktion als Wert weiter, an einen Parameter oder an etwas anderes als einen Aufruf, weiß es nicht, wo sie läuft und was sie bekommt; ebenso bei einem Namen, dessen Wert es nicht herleitet, und im Körper einer Methode bei deren Parametern. Wo davon abhängt, ob etwas, das nicht klein ist, die Rate „in jedem Tick“ hat, hält es an, und die Meldung nennt den Ausdruck. Hier rechnet `g` mit `now` nur im Körper des `every-when`:

```fuga clean open=rates
(defop g [(k Int)] -> Int (count [k]))
(+ (g 1) (every-when true (g (round-int (seconds now)))))
```

```pycon
>>> facts = gather(read('(defop g [(k Int)] -> Int (count [k]))\n(+ (g 1) (every-when true (g (round-int (seconds now)))))'))
>>> list(every_tick(facts)), facts.undetermined
([], ['rates: ob (count [k]) in Zeile 1 in jedem Tick läuft', 'rates: ob [k] in Zeile 1 in jedem Tick läuft'])
```

Im `:key` eines `retain` ist `x` ein Element der Sammlung, aber das Modell gibt ihm auch die Rate der Zeit hinter `:for`:

```fuga finding=W-KOSTEN-02@1 open=rates
(retain [1 2] :key (fn [x] (count [x])) :for (seconds now))
```

Hat keines der Argumente eine Rate, hat auch der Parameter keine:

```fuga clean
(+ (round-int (seconds now)) (count (retain [1 2] :key (fn [x] (count [x])) :for 1.0)))
```

Hier geht ein `fn` als Wert an `ruf`, und hier rechnet eine Methode mit ihrem Parameter:

```fuga clean open=rates
(defop ruf [(f (Fn [Int] Int))] -> Int (f 1))
(+ (round-int (seconds now)) (ruf (fn [k] (count [k]))))
```

```fuga clean open=rates
(definterface Groesse [t] (groesse [(x t)] -> Int))
(instance Groesse Int (groesse [x] (count [x])))
(+ (round-int (seconds now)) (groesse 3))
```

Ebenso hält es an, wo eine Instanz ihre Parameter weiter mischt und die Instanz dafür nicht klein ist:

```fuga clean open=rates
(defrecord S (n Float))
(defrecord T (m Float))
(instance Lerp T (lerp [a b w] (T :m (sum [1.0 2.0]))))
(instance Lerp S (lerp [a b w] (let [q (mix (T :m a.n) (T :m b.n) w)] (S :n q.m))))
(let [m (mix (S :n 1.0) (S :n 1.0) 0.5)] (+ (seconds now) m.n))
```

Eine Methode liest nur ihre Parameter. Hat keins der Argumente eine Rate, hat auch ihr Aufruf keine, und die Liste ebenso wenig:

```fuga clean
(definterface Groesse [t] (groesse [(x t)] -> Int))
(instance Groesse Int (groesse [x] x))
(+ (round-int (seconds now)) (count [(groesse 3)]))
```

Hier rechnet der `fold` im Körper der Methode, und ob ihn nur der Körper des `every-when` aufruft, sieht das Modell nicht:

```fuga clean open=rates
(definterface Groesse [t] (groesse [(x t)] -> Float))
(instance Groesse Int (groesse [x] (fold 0.0 [1.0] (fn [a y] (+ a (* y (float x)))))))
(every-when true (groesse (round-int (seconds now))))
```


> [!missing] uploads
> Eine Sammlung oder ein Bild, das von der CPU auf die GPU geht, wird nur hochgeladen, wenn es sich geändert hat ([[INCR-07]], `kern.md` 6.4 Nr. 1). Ein Hochladen als eigenen Schritt kennt das Modell nicht, auch nicht für eine Liste, die ein GPU-Körper liest ([[GPU-41]]).
