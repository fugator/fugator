---
type: chapter
title: "Ausdrücke und der Tick"
status: draft
date: 2026-12-04
needs:
  - "[[00-foundations]]"
  - "[[10-reading]]"
---
# Ausdrücke und der Tick

Das Gerüst, in das die Kapitel der einzelnen Formen sich einhängen: wie der Prüfer durch den Baum geht und wie ein Tick einen Ausdruck auswertet. Die Formen selbst stehen in ihren Kapiteln.

## Was der Prüfer sammelt

Der Prüfer geht einmal durch den Baum und schreibt auf, was die Regeln brauchen: welche Namen gebunden werden und wo ein Name benutzt wird. Jede Regel ist dann eine kleine Funktion über diesen Aufzeichnungen.

```python
from dataclasses import field


@dataclass(eq=False)
class Binding:
    name: str
    line: int
    place: tuple          # the path of the form that binds the name; None if no form of the program does (chapter 30)
    index: int            # position among the names of that form


@dataclass(eq=False)
class Use:
    name: str
    line: int
    binding: object       # the Binding the name means; None if the model does not know the name
    how: str              # 'ready': bound before; 'forward': bound later in the same form;
                          # 'ambiguous': a later name of the same form and a name further out both fit
    in_prev: bool         # the name is what a prev looks back at
    owner: object         # the Binding whose expression contains the use, or None
    path: tuple = ()      # where the name stands


@dataclass
class Facts:
    bindings: list = field(default_factory=list)
    uses: list = field(default_factory=list)
    malformed: list = field(default_factory=list)       # (line, text)
    undetermined: list = field(default_factory=list)    # third verdicts the walk itself reaches
    notes: dict = field(default_factory=dict)           # what single chapters collect for their rules
    top: list = field(default_factory=list)             # the trees on the top level, as the reader gave them

    def note(self, key, entry):
        self.notes.setdefault(key, []).append(entry)


def leave_open(facts, question, what):
    facts.undetermined.append(f'{question}: {what}')
```

```python
LOOKUPS = []              # functions(name, scope, in_prev) -> (binding, how) or None
READINGS = []             # functions(facts) -> what binds names around the program in another reading
                          # that an open question leaves, or None (chapters 30 and 90)
AROUND = []               # functions(trees) -> frames the top level puts around every tree (chapter 52)


def scan(node, scope, owner, facts):
    """Walk one expression; forms note names their own way."""
    if is_name(node):
        facts.uses.append(resolve(node, scope, owner, False))
    elif is_call(node) and node.items[0].text in SCANNERS:
        SCANNERS[node.items[0].text](node, scope, owner, facts)
    elif is_call(node) and is_name(node.items[0]):
        text = node.items[0].text
        head = resolve(node.items[0], scope, owner, False)    # the head of a call is a name like any other
        if text not in OPERATORS and (head.binding is None or head.name != text):
            leave_open(facts, 'library', f'Operator {text} in Zeile {node.line}')
            return                                       # what stands under a head the model does not know is not read
        facts.uses.append(head)
        facts.note('called', head)
        facts.note('calls', (node, head))
        for item in node.items[1:]:
            scan(item, scope, owner, facts)
    elif isinstance(node, Seq):
        leave_open(facts, 'values', f'Klammer {node.open} in Zeile {node.line}')


def resolve(atom, scope, owner, in_prev):
    """Which binding a name means; the binding forms say how (chapter 30)."""
    name = atom.text.split('.')[0]
    for lookup in LOOKUPS:
        found = lookup(name, scope, in_prev)
        if found is not None:
            binding = found[0] if found[0].place is not None else None    # what no form of the program binds
            return Use(name, atom.line, binding, found[1], in_prev, owner, atom.path)
    return Use(name, atom.line, None, 'ready', in_prev, owner, atom.path)


def gather(trees, around=()):
    facts = Facts(top=list(trees))
    for top in AROUND:
        around = top(trees) + around
    for tree in trees:
        scan(tree, around, None, facts)
    return facts
```

Ein Name kann gelten, ohne dass das Programm ihn bindet: die eingebauten Operatoren und Werte, die kern 1.3 aufzählt, die Fälle `Ok`, `Err`, `Some` und `None` (kern 2 Nr. 4) und die Namen der Bibliothek. Als Namen der Bibliothek kennt das Modell nur die, die kern 4.4 Nr. 6 aufzählt, und die sechs Operatoren unten; rechnen kann es von ihnen nur mit den Operatoren. Was ein solcher Name meint, wo ein `let` denselben Namen erst später bindet, fragt [[NR-31]].

```python
BUILT_IN = {                # kern 1.3 and its Nachtrag, and kern 2 Nr. 4, by name; the program names the Controls and declares Stored (kern 4.2 Nr. 3)
    'fold', 'iterate', 'iterate-until', 'iterate-all', 'filter', 'merge', 'append', 'range', 'bounded',
    'neighbours', 'pool', 'with',
    'sum', 'mean', 'count', 'any', 'all', 'min-of', 'max-of',
    'generate', 'texel', 'sample', 'select', 'readback', 'draw', 'mips',
    'entered?', 'stored', 'delay', 'history',
    'now', 'tick-dt', 'tick-rate',
    'event-id', 'new-id', 'id-of', 'random', 'hash',
    'send', 'output', 'Save',
    'rel',
    'Ok', 'Err', 'Some', 'None',
}
LIBRARY = {                 # the names of the library that kern 4.4 Nr. 6 lists; the operators below belong to it too
    'first?', 'age', 'rising', 'falling', 'changed?', 'became?', 'time-true', 'added', 'removed',
}
```

![[FORM-01]]

## Werte

Dieses Kapitel kennt drei Arten von Werten: `Int`, `Float` und `Bool`.

```python
def number_of(atom):
    return float(atom.text) if '.' in atom.text else int(atom.text)


def show_value(value):
    if isinstance(value, bool):
        return 'true' if value else 'false'
    return str(value)
```

![[NR-15]]

## Operatoren

Die Operatoren gehören der Bibliothek, nicht dem Kern. Damit Beispiele rechnen können, stehen hier sechs Operatoren, jeder mit der Zahl seiner Argumente. Sie sind Gerüst und keine Regel.

```python
OPERATORS = {
    '+': (2, lambda a, b: whole(whole(a, '+') + whole(b, '+'), '+')),
    '-': (2, lambda a, b: whole(whole(a, '-') - whole(b, '-'), '-')),
    '*': (2, lambda a, b: whole(whole(a, '*') * whole(b, '*'), '*')),
    '<': (2, lambda a, b: whole(a, '<') < whole(b, '<')),
    '=': (2, lambda a, b: whole(a, '=') == whole(b, '=')),
    'not': (1, lambda a: not truth(a, 'not')),
}


def truth(value, what):
    if not isinstance(value, bool):
        not_modelled('signatures', f'{what} mit {show_value(value)}')
    return value


def apply_operator(head, args):
    count, fn = OPERATORS[head]
    if len(args) != count:
        not_modelled('signatures', f'{head} mit {len(args)} Argumenten')
    return fn(*args)
```

```fuga clean value=7,7
(+ 3 (* 2 2))
```

```fuga clean value=1
(- 3 2)
```

```fuga clean value=true
(< 1 2)
```

```fuga clean value=false
(< 2 2)
```

```fuga clean value=true
(not (= (- 5 2) 4))
```

```fuga clean value=true
(= 3 3)
```

Drei Fragen zu den Operatoren liegen noch hinter [[NR-15]]: wohin `Int` beim Teilen rundet, was es durch null ergibt und was zwei `Float` beim Vergleichen ergeben. Das Modell kennt `/` und das Format von `Float` noch nicht und hält vorher an. Der Vorschlag [[ADR-0017]] zu NR-15 lässt alle drei offen.

![[NR-24]]

![[NR-27]]

![[NR-25]]

> [!missing] library
> Der Korpus benutzt 558 verschiedene Köpfe (`abgleich.md` Abschnitt 1). Das Modell kennt die Formen seiner Kapitel und diese sechs Operatoren. Ein Programm, das etwas anderes benutzt, ist nicht bestimmt. Unter einem Kopf, den das Modell nicht kennt, liest der Prüfer nichts, auch keinen Namen ([[ADR-0010]]).

```fuga clean open=library
(smooth 3)
```

```fuga clean open=library
(+ tempo 1)
```

Nicht bestimmt ist das Programm auch, wenn der unbekannte Kopf in einem Zweig steht, der nie läuft: Der Prüfer liest beide Zweige.

```fuga clean open=library
(if (< 1 2) 1 (smooth 3))
```

Was unter dem unbekannten Kopf steht, ist für den Prüfer kein Name. In den Programmen des Korpus nennt das zweite `strokes` einen Port, und `p` in `fn` ist ein Parameter:

```fuga clean open=library
(let [strokes (port world strokes)]
  strokes)
```

```fuga clean open=library
(let [p (iterate 0 20 (fn [p i] (+ p 1)))]
  p)
```

Was außerhalb steht, prüft er weiter:

```fuga finding=W-ZUSTAND-03@2 open=library
(let [a 3]
  (prev (smooth a) 0))
```

Ein Kopf, den ein `let` bindet, ist bekannt, auch wenn er erst später gebunden wird:

```fuga finding=E-NAME-01@1
(let [a (b 1)
      b 2]
  a)
```

Dass ein Name der Bibliothek ohne Bindung gilt, sieht das Modell nur an den sechs Operatoren und an den Namen aus kern 4.4 Nr. 6. Einen anderen Namen der Bibliothek liest es, als bände ihn nur das Programm, und gibt ihm das Urteil, das die dritte Antwort auf [[NR-31]] gäbe: `(let [a (smooth 1) smooth (fn [x] x)] a)` bekommt E-NAME-01, auch wenn `smooth` ein Name der Bibliothek ist.

Ob ein unbekannter Kopf sein Argument braucht, weiß das Modell nicht. Ein Kreis durch ihn ist deshalb nicht bestimmt:

```fuga clean open=library
(let [a (foo a)]
  a)
```

Ein Feldpfad am Kopf ist kein Name, den ein `let` bindet, auch wenn sein erster Teil gebunden ist:

```fuga clean open=library
(let [p 1
      a (p.f a)]
  a)
```

Ebenso, wenn den ersten Teil ein Parameter eines `fn` bindet ([[ADR-0010]], Satz 2):

```fuga clean open=library
(let [f (fn [p] (p.x 1))]
  (f 2))
```

> [!missing] signatures
> Das Modell prüft weder Typen noch die Zahl der Argumente. Wo ein Wert die falsche Art hat oder ein Argument fehlt, ist das Programm nicht bestimmt statt falsch. Bekannter Mangel: Liegt der Fehler in einem Zweig, der nicht läuft, bemerkt das Modell ihn nicht (siehe IF-01).

```fuga clean open=signatures
(+ 1)
```

```fuga clean open=signatures
(not 3)
```

Die falsche Art hat auch der Wert eines Namens am Kopf eines Aufrufs, der keine Funktion ist:

```fuga clean open=signatures
(let [+ 1]
  (+ 2 3))
```

> [!missing] values
> Strings, Keywords, Vektoren, Maps, Records und Feldpfade kommen mit den Kapiteln ihrer Formen. Was in einem Vektor, einer Map oder einer Klammer ohne Namen am Kopf steht, liest der Prüfer bis dahin nicht ([[ADR-0010]]).

```fuga clean open=values
[1 2]
```

```fuga clean open=values
(let [p 1] p.px)
```

```fuga clean open=values
"ein String"
```

Auch hier liest der Prüfer beide Zweige:

```fuga clean open=values
(if (< 1 2) 1 [2])
```

Eine Klammer ohne Namen am Kopf liest er ebenso wenig:

```fuga clean open=values
(1 2)
```

## Der Tick

Ein Tick ist eine Funktion: Aus dem Programm und dem, was die Zellen halten, werden ein Wert und das, was die Zellen danach halten. Beobachtet wird in diesem Ausschnitt der Wert des letzten Ausdrucks; sobald das Modell Wirkungen kennt, wird stattdessen beobachtet, was der Tick sendet und ausgibt.

In welcher Reihenfolge ein Tick rechnet, ist in diesem Ausschnitt nicht zu beobachten, weil Zellen erst am Ende wechseln (TICK-02) und nichts hier eine Wirkung hat. Das Modell geht in Textreihenfolge.

Zustand kann in einem Teil des Programms neu beginnen; welche Form das tut und wann, sagt ihr Kapitel (`reset-when`). Eine Zelle liegt in einem Teil, wenn ihr Ort darin liegt. Nach einem solchen Tick hält sie nur, was der Tick in sie geschrieben hat. Welche Arten von Argumenten ein `fn` in diesem Tick bekommen hat, merkt sich der Tick für [[FN-06]]; das ist kein Zustand und keine Zelle.

```python
@dataclass
class Run:
    cells: dict           # what the cells hold from earlier ticks; never changed during a tick
    fresh: dict           # what they hold once this tick has ended
    anew: list = field(default_factory=list)      # the paths of the parts whose state begins anew in this tick
    shapes: dict = field(default_factory=dict)    # path of a fn -> the kinds of the arguments it got in this tick


def lies_in(place, part):
    """Does the place lie in the part of the program at this path?"""
    return place[:len(part)] == part


@dataclass
class Env:
    values: dict          # name -> value, for names that have their value at this point
    places: dict          # name -> path of the form that binds it; also names that come later in the same let


DEFINED = []              # functions(trees, env) that give the names the definitions on the top level define (chapter 52)
```

Ein Teil des Programms kann an mehreren Stellen rechnen: der Körper eines `defop` an jeder Stelle, die ihn aufruft ([[52-defop]]). Jede solche Instanz liegt an einem eigenen Ort, und ihre Zellen liegen in ihr. Ihr Ort ist der Ort der Stelle, dann `AT`, dann der Ort, an dem der Teil geschrieben steht. Was am geschriebenen Programm hängt und nicht an der Instanz, fragt nach dem geschriebenen Ort ([[FN-06]]).

```python
AT = 'at'                 # no child has this way: an instance lies at the place of its call, then AT, then its written place


def written(path):
    """The place as it is written: in an instance, what comes after the last AT."""
    while AT in path:
        path = path[path.index(AT) + 1:]
    return path
```

![[TICK-01]]

![[TICK-03]]

![[TICK-04]]

![[NR-33]]

![[TICK-02]]

## Auswerten

```python
def evaluate(node, env, run):
    """The value of one expression in one tick."""
    if is_number(node):
        return number_of(node)
    if is_bool(node):
        return node.text == 'true'
    if is_name(node):
        if node.text in env.values:
            return env.values[node.text]
        assert node.text not in env.places, f'{node.text} is read before it has a value; the checker must reject this'
        not_modelled('values' if '.' in node.text else 'library', f'Name {node.text}')
    if is_call(node):
        head = node.items[0].text
        if head in FORMS:
            return FORMS[head](node, env, run)
        if head in env.places:
            value = evaluate(node.items[0], env, run)
            if not callable(value):
                not_modelled('signatures', f'{head} in Zeile {node.line} ist keine Funktion')
            return value([evaluate(a, env, run) for a in node.items[1:]], run, node)
        if head in OPERATORS:
            return apply_operator(head, [evaluate(a, env, run) for a in node.items[1:]])
    not_modelled('values', f'Zeile {node.line}')
```

Der Kopf eines Aufrufs ist ein Name wie jeder andere: Bindet ein `let` oder ein Parameter ihn, wird sein Wert aufgerufen, auch wenn ein Operator so heißt. Ebenso der Name, den ein `defop` definiert ([[52-defop]]). Was das Aufrufen heißt, sagt das Kapitel der Form, die den Wert liefert ([[50-fn]], [[52-defop]]); ist der Wert keine Funktion, ist das Programm nicht bestimmt (Kasten `signatures`). Der Wert bekommt die Argumente, den Tick und den Aufruf selbst, denn an dessen Ort legt ein Operator seine Instanz.

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert (`{}` steht für einen Ausdruck):

```small
1
true
(not {})
(+ {} {})
(< {} {})
```
