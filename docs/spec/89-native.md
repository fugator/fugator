---
type: chapter
title: "Native Operatoren"
status: draft
date: 2026-12-23
needs:
  - "[[52-defop]]"
  - "[[53-purity]]"
  - "[[54-types]]"
  - "[[60-islands]]"
  - "[[65-stored]]"
  - "[[66-gpu]]"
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
    pure = [o for o in options if text_of(o) == ':pure'][:1]
    return Seq('(', (Atom('defop', tree.items[0].line), *written, *([*pure, code] if len(written) == 4 else [])), line)


def natives_apart(node, taken=frozenset()):
    """The tree with each defnative as a defop, but not where a binding hides that word."""
    if isinstance(node, Atom):
        return node
    taken = taken | names_bound(node)
    items = tuple(natives_apart(item, taken) for item in node.items)
    tree = replace(node, items=items)
    return as_defop(tree) if is_form(tree, 'defnative') and 'defnative' not in taken else tree


def natives_read(text, trees):
    return tuple(placed(natives_apart(tree), tree.path) for tree in trees) if 'defnative' in text else trees


PROGRAMS.insert(PROGRAMS.index(modules_read), natives_read)         # before chapter 70 gives the names of the modules and the places
```

Den fremden Code rechnet das Modell nicht:

> [!missing] native-code
> Was hinter `:crate` oder `:wasm` liegt, kennt das Modell nicht. Ob Fugator den Code hat und ob er zur Signatur passt, kann der Prüfer des Modells deshalb nicht sagen ([[NATIVE-37]], [[NATIVE-38]]); an jedem `defnative` bleibt offen, ob er dort `E-NATIV-01` meldet. Alles andere an einem Programm mit einem `defnative` prüft er. Rechnen lässt sich ein solches Programm im Modell nicht, und damit auch keine Instanz: nicht, was nach einem Reset, einem Swap oder einem Neustart in ihr steht, und nicht, was ein Abbruch in ihr hinterlässt ([[NATIVE-41]] bis [[NATIVE-46]]). Ob er eine Funktion, die er als Argument bekommt, je Element aufruft, sagt keine Angabe; den Hinweis dazu ([[INCR-31]]) gibt das Modell nicht.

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

![[NATIVE-32]]

![[NATIVE-35]]

![[NATIVE-36]]

### In einer exakten Island

Ob ein Aufruf einen Operator erreicht, der etwas nicht angibt, fragt der Prüfer durch die Aufrufe hindurch, auch durch die bloßen Namen, die für einen Aufruf stehen ([[FN-05]]); der Befund nennt den Weg.

```python
def way_to_code(defop, wanted, facts, seen=()):
    """The operators from this one to the first native one whose options are as wanted, as a text; None if it reaches none."""
    if defop.path in seen:
        return None
    name = defop.items[1].text
    if any(lies_in(node.path, defop.path) and wanted(native_options(node)) for node in facts.notes.get('native-codes', [])):
        return name
    for call, callee in calls_and_names(facts):
        rest = way_to_code(callee, wanted, facts, seen + (defop.path,)) if lies_in(call.path, defop.path) else None
        if rest is not None:
            return f'{name}, {rest}'
    return None


def calls_reaching(wanted, where, facts):
    """(line, way, name of the island) for each call in an island whose head is as where says, through which it reaches such an operator."""
    for island in facts.notes.get('islands', []):
        for call, callee in calls_and_names(facts) if where(island_head(island)) else ():
            way = way_to_code(callee, wanted, facts) if lies_in(call.path, island.path) else None
            if way is not None:
                yield call.line, way, text_of(island.items[1])
```

![[NATIVE-33]]

![[NATIVE-34]]

Ein Operator, der sich selbst aufruft, hat keinen anderen Weg als seine Aufrufe; erreicht er keinen nativen Code, gibt es keinen Befund:

```fuga clean open=native-code
(defnative rausche [(x Float)] -> Float
  :crate "fugator-test" :symbol "rausche")
(defop halbiere [(x Float)] -> Float
  (if (< x 1.0) x (halbiere (* 0.5 x))))
(defisland welt :tick 120 :replicate :exact
  :out [(wert Float :init 0.0)]
  (send (halbiere 8.0) -> wert))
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
