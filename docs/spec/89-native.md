---
type: chapter
title: "Native Operatoren"
status: draft
date: 2026-12-23
needs:
  - "[[52-defop]]"
  - "[[53-purity]]"
  - "[[54-types]]"
  - "[[59-interfaces]]"
  - "[[60-islands]]"
  - "[[61-ports]]"
  - "[[65-stored]]"
  - "[[66-gpu]]"
  - "[[67-rasters]]"
  - "[[69-swap]]"
  - "[[70-modules]]"
  - "[[71-incremental]]"
  - "[[83-state-operators]]"
---
# Native Operatoren

Ein nativer Operator ist ein Baustein, der nicht in Fuga geschrieben ist, sondern in Rust oder einer anderen Sprache. Fugator bringt den ersten mit: `delay` gibt einen Wert von früher. Mit `defnative` sagt ein Programm, wie ein solcher Operator heißt, was er nimmt und gibt, wo sein Code liegt und was er von sich angibt. Die Sätze stehen in [[ADR-0131]]; die Nummer einer Regel `NATIVE-n` ist die ihres Satzes Nn dort. Die ersten fünf standen schon in `kern.md` 4.1 Nr. 9.

Ein Operator, der sich in eigenem Speicher etwas merkt, hat an jeder Stelle, an der ihn das Programm aufruft, eine **Instanz**: diesen Speicher. Ein **Snapshot** ist ein gesicherter Stand, von dem aus man weiterrechnen kann.

## `delay`

![[NATIVE-01]]

![[NATIVE-06]]

![[NATIVE-07]]

![[NATIVE-08]]

![[NATIVE-09]]

![[NATIVE-10]]

![[NATIVE-11]]

### Die Zeit im Text oder am Regler

![[NATIVE-12]]

![[NATIVE-13]]

![[NATIVE-14]]

### Was `delay` hält

![[NATIVE-15]]

![[NATIVE-16]]

![[NATIVE-17]]

![[NATIVE-18]]

### Wo `delay` steht

![[NATIVE-19]]

![[NATIVE-20]]

![[NATIVE-21]]

`delay` hat Zustand; in einem `fn` steht es nicht ([[FN-02]]), nicht im Startwert eines `prev` ([[PREV-09]]) und nicht unter `:pure` ([[PURE-19]]):

```fuga finding=E-REIN-01@1
(let [f (fn [x] (delay x 0.05))] (f 1.0))
```

```fuga finding=E-REIN-05@1
(let [a (prev a (delay 1.0 0.05))] a)
```

```fuga finding=E-REIN-06@2
(defop f [(x Float)] -> Float :pure
  (delay x 0.05))
(f 1.0)
```

Bei einem Kreis zählt nicht, dass `delay` innen verzögert ([[DEFOP-05]]). Ein Echo mit Rückkopplung braucht ein `prev`, und das Echo kommt damit einen Tick später:

```fuga finding=E-KAUSAL-01@1
(let [y (+ 1.0 (* 0.5 (delay y 0.05)))] y)
```

```fuga clean value=64.0,0.0,0.0,0.0,32.0,0.0,0.0,0.0,16.0
(let [t (+ (prev t 0) 1)
      x (if (= t 1) 64.0 0.0)
      y (+ x (* 0.5 (delay (prev y 0.0) 0.05)))]
  y)
```

`delay` liest `tick-dt`, ohne dass der Text es zeigt; der Prüfer nennt es unter den Eingängen des Ticks ([[ISLAND-35]]):

```pycon
>>> tick_inputs(read('(delay 1.0 0.05)'))
{'main': ('tick-dt',)}
```

Als nativer Operator, der sich nicht als klein ausweist, ist es nicht klein ([[INCR-15]]). Weil es Zustand hat, läuft es in jedem Tick seines Kontexts ([[INCR-24]]):

```pycon
>>> report('(delay 1.0 0.05)')
L L L L  (delay 1.0 0.05)
```

```python
def delays(facts):
    """The calls of delay."""
    return [node for node, what in facts.notes.get('state-calls', []) if node.items[0].text == 'delay']


AT_TICK_DT.append(delays)
LOOPS.append('delay')
NATIVE.append(delays)
```

## `defnative`

![[NATIVE-22]]

![[NATIVE-23]]

![[NATIVE-24]]

![[NATIVE-25]]

Der Leser macht aus jedem `defnative` den `defop`, dessen Körper der fremde Code ist, bevor ein Prüfer den Text sieht und noch bevor er die Module liest ([[70-modules]], `PROGRAMS`): Name, Parameter und Typ bleiben, und an der Stelle des Körpers steht ein Aufruf, den kein Text schreiben kann, mit den Angaben als seinen Argumenten. So gilt für einen `defnative`, was für einen `defop` gilt ([[NATIVE-23]]), ohne dass ein Kapitel ihn kennt: Merkt er sich etwas, liegt an diesem Aufruf eine Zelle ([[NATIVE-40]]), und durch die Aufrufe hindurch erreicht ihn der Prüfer wie jeden Körper. Eine Meldung aus [[52-defop]] nennt ihn deshalb auch `defop`. Nur `:pure` steht auch als Angabe an dem `defop`, denn das prüft [[PURE-19]].

```python
CODE, SMALL_CODE = '(code)', '(small code)'     # the head of the body of a defnative, of one with :small: no word of a text holds a bracket (READ-01)


def as_defop(tree):
    """(defnative name [(p Typ) …] -> Typ angaben…) as the defop whose body is the foreign code with these options."""
    written, options, line = tree.items[1:5], tree.items[5:], tree.line
    words = [text_of(o) for o in options]
    code = Seq('(', (Atom(SMALL_CODE if ':small' in words else CODE, line), *options), line)
    pure = [o for o in options if text_of(o) == ':pure']
    return Seq('(', (Atom('defop', line), *written, *([*pure, code] if len(written) == 4 else [])), line)


def natives_apart(node, taken=frozenset(), called=True):
    """The tree with each defnative as a defop, but not where a binding hides that word, nor in brackets that are no call."""
    if isinstance(node, Atom):
        return node
    items = tuple(natives_apart(item, hiding(node, i, taken), (i,) not in no_calls(node, taken)) for i, item in enumerate(node.items))
    tree = replace(node, items=items)
    return as_defop(tree) if called and is_form(tree, 'defnative') and 'defnative' not in taken else tree


def natives_read(text, trees):
    return tuple(placed(natives_apart(tree), tree.path) for tree in trees) if 'defnative' in text else trees


PROGRAMS.insert(PROGRAMS.index(modules_read), natives_read)         # before chapter 70 gives the names of the modules and the places
```

Den fremden Code rechnet das Modell nicht:

> [!missing] native-code
> Was hinter `:crate` oder `:wasm` liegt, kennt das Modell nicht. Ob Fugator den Code hat und ob er zur Signatur passt, kann der Prüfer des Modells deshalb nicht sagen ([[NATIVE-37]], [[NATIVE-38]]); an jedem `defnative` bleibt offen, ob er dort `E-NATIV-01` meldet. Alles andere an einem Programm mit einem `defnative` prüft er. Rechnen lässt sich ein solches Programm im Modell nicht; was sonst erst ein Lauf zeigt, sieht man an ihm also nicht. Auch keine Instanz lässt sich rechnen: nicht, was nach einem Reset, einem Swap oder einem Neustart in ihr steht, und nicht, was ein Abbruch in ihr hinterlässt ([[NATIVE-41]] bis [[NATIVE-46]]). Ob er eine Funktion, die er als Argument bekommt, je Element aufruft, sagt keine Angabe; den Hinweis dazu ([[INCR-31]]) gibt das Modell nicht.

```fuga clean open=native-code
(defnative rauschen [(x Float)] -> Float
  :crate "fugator-test" :symbol "rauschen")
(rauschen 1.0)
```

> [!missing] native-variables
> Eine Typvariable in der Signatur eines `defnative`, wie `(x a)`. Ein `defop` hat sie ([[TYPE-08]]); wie sie an fremdem Code geschrieben und gebunden wird, ist nicht entschieden (Befund N25.3).

```fuga clean open=native-variables
(defnative zuletzt [(x a)] -> a
  :crate "fugator-test" :symbol "zuletzt")
(zuletzt 1.0)
```

Ebenso, wenn sie nur im Ergebnis steht:

```fuga clean open=native-variables
(defnative leer [(n Int)] -> (List a)
  :crate "fugator-test" :symbol "leer")
1
```

```python
def with_type_variables(defop, facts):
    """The box native-variables: a defnative with a type variable is left open, but well written."""
    types = [p.items[1] for p in defop.items[2].items if isinstance(p, Seq)] + [defop.items[4]]
    for name in [n for typ in types for n in lower_names(typ)] if is_call(defop.items[-1]) and defop.items[-1].items[0].text in (CODE, SMALL_CODE) else ():
        leave_open(facts, 'native-variables', f'die Typvariable {name.text} am defnative in Zeile {defop.line}')
    return False


DEFOP_FAULTS.append(with_type_variables)


def scan_code(node, scope, owner, facts):
    facts.note('native-codes', node)
    leave_open(facts, 'native-code', f'ob Fugator den Code des defnative in Zeile {node.line} hat')


def type_code(node, t):
    return ANY                                           # what it gives, the signature says


for head in (CODE, SMALL_CODE):
    SCANNERS[head], TYPERS[head] = scan_code, type_code
    FORMS[head] = lambda node, env, run: not_modelled('native-code', f'der Aufruf in Zeile {node.line}')
LOOPS.append(CODE)
NATIVE.append(lambda facts: facts.notes.get('native-codes', []))
```

### Die Angaben

Fehlt eine Angabe, gilt das Vorsichtige:

| Angabe | sagt | ohne sie |
| --- | --- | --- |
| `:state :opaque` | merkt sich etwas in eigenem Speicher | merkt sich nichts ([[NATIVE-26]]) |
| `:snapshot` | sein Zustand lässt sich sichern und wiederherstellen | geht nicht ([[NATIVE-27]]) |
| `:deterministic` | dieselben Eingaben geben dieselben Bits | gilt als nicht deterministisch ([[NATIVE-28]]) |
| `:pure` | kein Zustand, keine Wirkung | folgt aus den anderen Angaben ([[NATIVE-36]]) |
| `:total` | kann nicht scheitern | kann scheitern ([[NATIVE-29]]) |
| `:small` | klein ([[INCR-15]]) | nicht klein ([[NATIVE-30]]) |
| `:domain :gpu` | rechnet auf der GPU | rechnet auf der CPU ([[NATIVE-31]]) |

Ob der Code hält, was er angibt, nimmt [[AN-01]] an; prüfen lässt sich davon nur, ob die Angaben zueinander passen.

```python
WITH_VALUE = {':crate': is_string, ':symbol': is_string, ':wasm': is_string, ':export': is_string,    # an option -> does this node stand rightly behind it?
              ':state': lambda v: text_of(v) == ':opaque', ':domain': lambda v: text_of(v) == ':gpu'}
ALONE_THERE = (':snapshot', ':deterministic', ':pure', ':total', ':small')


def native_options(node):
    """What the options of a body of foreign code say: the words of it that are options."""
    return {text_of(o) for o in node.items[1:]} & {*WITH_VALUE, *ALONE_THERE}


def native_state(node):
    return ':state' in native_options(node)


CELLS.append(lambda facts: [(node, 'nativer Zustand') for node in facts.notes.get('native-codes', []) if native_state(node)])
```

![[NATIVE-26]]

![[NATIVE-27]]

![[NATIVE-28]]

![[NATIVE-29]]

![[NATIVE-30]]

![[NATIVE-31]]

![[NR-180]]

![[NATIVE-48]]

![[NATIVE-49]]

![[NATIVE-50]]

![[NR-181]]

![[NATIVE-32]]

![[NATIVE-35]]

![[NATIVE-36]]

### In einer exakten Island

Ob ein Aufruf einen Operator erreicht, der etwas nicht angibt, fragt der Prüfer durch die Aufrufe hindurch, auch durch die bloßen Namen, die für einen Aufruf stehen ([[FN-05]]), und durch die Methode der Instanz, die der Typ dort nimmt ([[IFACE-11]]); der Befund nennt den Weg. Auch ein Operator der Bibliothek, der ein `Lerp` verlangt, wie `mix`, `lerp`, `smooth` oder `xfade`, rechnet mit der Instanz des Programms, und wo `derive` sie schrieb, mit denen der Felder ([[IFACE-35]]). Ruft ein Operator sich selbst mit anderen Typen auf, folgt der Prüfer diesem Aufruf nicht noch einmal in ihn hinein. Hat der erreichte Operator seinen Zustand auf der GPU, ist der Aufruf in einer exakten Island auch `E-EXAKT-01` ([[GPU-65]]).

```python
def own_instances(interface, typ, t):
    """The instances of the program that a value of this type computes with: its own, or those of the fields for which derive wrote it (IFACE-35)."""
    todo, met, found = [typ], [], []
    while todo:
        typ = resolved(todo.pop())
        own = t.facts.notes['instance-of'].get((interface, show_type(typ)))
        if own is not None:
            found.append(own)
        elif typ.name in t.facts.notes['derived'].get(interface, {}) and typ not in met:
            met.append(typ)
            todo += parts_of_type(typ, t)
    return found


def leads_from(place, types, facts):
    """(line, [(form, types)]) for each call and each bare name at this place that computes a body the program writes: that
    of an operator, or of the method the type there takes (IFACE-11), also where an operator of the library asks for a Lerp.
    types: what the type variables stand for in that body; those of the body at this place are given (Z4 in ADR-0063)."""
    t = typing(facts)
    fixed, lines = facts.notes.get('instantiated', {}), {id(head): call.line for call, head in facts.notes.get('calls', [])}
    interfaces = {node.path: node.items[1].text for node in facts.notes.get('interfaces', [])}
    operators = {id(use): defop for use, defop in operator_names(facts)}
    found = []
    for use in [use for use in facts.uses if lies_in(use.path, place)]:
        here = use.path[:-1] if id(use) in lines else use.path
        at = {name: substituted(typ, types) for name, typ in choosing(use, fixed.get(here, {}), facts).items() if not open_vars(typ)}
        interface = interfaces.get(use.binding.place) if use.binding is not None else None
        if id(use) in operators:
            found.append((lines.get(id(use), use.line), [(operators[id(use)], at)]))
        elif interface is not None:
            taking = [own for typ in at.values() for own in own_instances(interface, typ, t)]
            found.append((lines.get(id(use), use.line), [(m, {}) for own in taking for m in own.items[3:] if m.items[0].text == use.name]))
    taken = [call.path for call, defop in operator_calls(facts)]
    for interface, typ, node in facts.notes.get('asked', []):
        if interface in LIBRARY_METHODS and lies_in(node.path, place) and node.path not in taken and not open_vars(typ):
            found.append((node.line, [(m, {}) for own in own_instances(interface, substituted(typ, types), t) for m in own.items[3:]]))
    return found


def way_to_code(ways, wanted, facts):
    """The names from the first of these bodies that reaches a native operator whose options are as wanted to that
    operator, as a text; None if none does. Each body is looked at once for each meaning of its type variables, and none on its own way."""
    todo, met = [((), form, types) for form, types in ways], []
    while todo:
        way, form, types = todo.pop(0)
        if form.path in [f.path for f in way] or (form.path, types) in met:
            continue
        way, met = (*way, form), [*met, (form.path, types)]
        if any(lies_in(node.path, form.path) and wanted(native_options(node)) for node in facts.notes.get('native-codes', [])):
            return ', '.join((f.items[0] if isinstance(f.items[1], Seq) else f.items[1]).text for f in way)        # a method, or a defop
        todo += [(way, *further) for line, leads in leads_from(form.path, types, facts) for further in leads]
    return None


def calls_reaching(wanted, where, facts):
    """(line, way, name of the island) for each call in an island whose head is as where says, through which it reaches such an operator."""
    for island in facts.notes.get('islands', []):
        for line, ways in leads_from(island.path, {}, facts) if where(island_head(island)) else ():
            way = way_to_code(ways, wanted, facts)
            if way is not None:
                yield line, way, text_of(island.items[1])


WHERE.append(lambda interface, typ, node, t: t.facts.note('asked', (interface, typ, node)))
EXACT_ON_GPU.append(lambda facts: calls_reaching(lambda options: {':state', ':domain'} <= options, is_exact, facts))
```

![[NATIVE-33]]

![[NATIVE-34]]

Ein Operator, der sich selbst aufruft, auch mit anderen Typen, hat keinen anderen Weg als seine Aufrufe; erreicht er keinen nativen Code, gibt es keinen Befund:

```fuga clean open=native-code
(defnative rausche [(x Float)] -> Float
  :crate "fugator-test" :symbol "rausche")
(defop halbiere [(x Float)] -> Float
  (if (< x 1.0) x (halbiere (* 0.5 x))))
(defop tiefer [(x a) (n Int)] -> Float
  (if (< n 1) 0.0 (tiefer [x] (- n 1))))
(defisland welt :tick 120 :replicate :exact
  :out [(wert Float :init 0.0)]
  (send (+ (halbiere 8.0) (tiefer 1.0 3)) -> wert))
(port welt wert)
```

Ein Aufruf, dem ein Argument fehlt, hat keinen Typ, der eine Instanz nennt, und ein Record, der sich selbst enthält, hat kein Feld mehr, das eine nennt; dort steht nur der eigene Fehler:

```fuga finding=E-AUFRUF-01@7,E-AUFRUF-01@8 open=native-code
(defnative rausche [(x Float)] -> Float
  :crate "fugator-test" :symbol "rausche")
(definterface Masse [t] (masse [(x t)] -> Float))
(instance Masse Float (masse [x] (rausche x)))
(defisland welt :tick 120 :replicate :exact
  :out [(wert Float :init 0.0)]
  (let [a (masse)
        b (mix 1.0 2.0)]
    (send 1.0 -> wert)))
(port welt wert)
```

```fuga finding=E-TYP-15@3 open=native-code
(defnative rausche [(x Float)] -> Float
  :crate "fugator-test" :symbol "rausche")
(defrecord P (a P))
(derive Lerp P)
(defop misch [(x P) (y P)] -> P (mix x y 0.5))
(defisland welt :tick 120 :replicate :exact
  :out [(wert Float :init 0.0)]
  (let [f (fn [p] (misch p p))]
    (send 1.0 -> wert)))
(port welt wert)
```

### Der Code

![[NATIVE-37]]

![[NATIVE-38]]

![[NATIVE-39]]

## Instanzen

![[NATIVE-02]]

![[NATIVE-40]]

![[NATIVE-41]]

![[NATIVE-42]]

![[NATIVE-43]]

### Swap und Neustart

![[NATIVE-44]]

![[NATIVE-45]]

![[NATIVE-46]]

![[NATIVE-47]]

![[NATIVE-03]]

### Ein Aufruf bricht ab

![[NATIVE-04]]

![[NATIVE-05]]

## Kleine Programme

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert (`{}` steht für einen Ausdruck), nach [[ADR-0061]] nur in Programmen bis 4 Knoten. 0.03 Sekunden sind zwei Ticks; an vier Ticks sieht man damit den Anfang und die Verzögerung. Einen `defnative` bringt es nicht, denn an ihm hält das Modell immer an:

```small 4
(delay {} 0.03)
(delay {} {} :max 0.03)
```
