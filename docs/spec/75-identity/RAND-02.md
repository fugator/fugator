---
type: rule
id: RAND-02
title: "Die Aufrufstelle"
status: decided
decisions:
  - "[[ADR-0092]]"
---
# RAND-02 Die Aufrufstelle

> Die Aufrufstelle ist der Weg zum Aufruf: Modul, Island oder Definition, von außen nach innen die Namen der `let`-Bindungen und die Zweige, und die Nummer des Aufrufs unter denen derselben Art unter dem innersten Namen oder Zweig; in einem Operator steht die Aufrufstelle des Operators davor.

Satz N46 ([[ADR-0092]]), die Antwort auf F7. Als Text, wie [[RAND-04]] ihn braucht (P13): das Modul, ohne Modul leer, dann je mit `/` davor die Island oder Definition, die Namen der Bindungen und die Zweige (`then` und `else` eines `if`, beim `match` `case:` und der Name des Falls), dann `#` und die Nummer, ab 0 in der Folge des Texts. `random`, `random2` und `random3` sind eine Art, `new-id` ist eine, und der Aufruf eines Operators ist eine Art je Operator. Ein `when` ist der Dann-Zweig des `if`, für das er steht ([[EFFECT-18]]); `_` bindet nichts ([[LET-09]]) und gibt keinen Namen. Was ein `bypass` schreibt, zählt nicht zum Weg ([[BYPASS-05]]).

Zwei Namen sind zwei Aufrufstellen, und unter demselben Namen zählt die Nummer, auch über zwei Ausdrücke von `main` hinweg:

```fuga clean value=false
(let [a (random 1) b (random 1)] (= a b))
```

```pycon
>>> site_texts('(let [a (random 1) b (random 1)] (= a b))')
[(1, '/main/a#0'), (1, '/main/b#0')]
>>> site_texts('(let [a [(random 1) (random 1)]] (= (first a) (last a)))')
[(1, '/main/a#0'), (1, '/main/a#1')]
>>> site_texts('(let [a (if true (random 1) (random 1))]\n  (let [_ (new-id) c (random2)] a))')
[(1, '/main/a/then#0'), (1, '/main/a/else#0'), (2, '/main#0'), (2, '/main/c#0')]
>>> site_texts('(random)\n(random)')
[(1, '/main#0'), (2, '/main#1')]
>>> site_texts('(defenum M (A) (B))\n(let [x (match (A) ((A) (random)) ((B) (random)))] x)')
[(2, '/main/x/case:A#0'), (2, '/main/x/case:B#0')]
```

Darum gibt `(random 1)` unter `a` an zwei Stellen zwei Zahlen. Die Liste ist nicht klein und hat die Rate „in jedem Tick“, und `check` gibt dazu den Hinweis `W-KOSTEN-02` ([[INCR-28]]); gerechnet:

```fuga finding=W-KOSTEN-02@1
(let [a [(random 1) (random 1)]] a)
```

```pycon
>>> [show_value(v) for v, effects in run_ticks(read('(let [a [(random 1) (random 1)]] a)'), 1)]
['[0.8528565764427185|0.7350612878799438]']
```

Steht unter demselben Namen ein Aufruf davor, hat `(random 1)` die Nummer 1 (F7):

```pycon
>>> site_texts('(let [a (+ (random 2) (random 1))] a)')
[(1, '/main/a#0'), (1, '/main/a#1')]
```

Die Folge des Texts ist die des Ausdrucks, den ein `|>` ausschreibt ([[DEFOP-31]]): `(|> 1 (random) (random))` ist `(random (random 1))`, und der äußere Aufruf hat die Nummer 0, obwohl er im Text hinten steht. So gibt eine Fassung mit `|>` dieselben Zahlen wie die verschachtelte, wie [[ZS-26]] es für einen Swap zwischen beiden verlangt:

```fuga clean value=0.9350914359092712
(random (random 1))
```

```fuga clean value=0.9350914359092712
(|> 1 (random) (random))
```

```fuga clean value=0.846477210521698
(|> 1 (random) (+ (random 2)))
```

```fuga clean value=0.846477210521698
(+ (random 1) (random 2))
```

Ein Element eines `for-each` gehört nicht dazu (F7): Ohne Salz geben alle Elemente dieselbe Zahl, mit dem Index als Salz verschiedene.

```fuga finding=W-KOSTEN-02@1
(for-each [i (range 3)] (random))
```

```pycon
>>> [show_value(v) for v, effects in run_ticks(read('(for-each [i (range 3)] (random))'), 1)]
['[0.6952683329582214|0.6952683329582214|0.6952683329582214]']
>>> [show_value(v) for v, effects in run_ticks(read('(for-each [i (range 3)] (random i))'), 1)]
['[0.6064758896827698|0.6306046843528748|0.1399427056312561]']
```

In einem Operator steht die Aufrufstelle des Operators davor; zwei Aufrufe von `f` sind zwei Aufrufstellen:

```pycon
>>> site_texts('(defop f [] -> Float (random 1))\n(let [x (f) y (f)] (= x y))')
[(1, '/f#0'), (2, '/main/x#0'), (2, '/main/y#0')]
```

```fuga clean value=0.000777125358581543
(defop f [] -> Float (random 1))
(let [x (f) y (f)] x)
```

```fuga clean value=0.8173460364341736
(defop f [] -> Float (random 1))
(let [x (f) y (f)] y)
```

Als Text steht die Aufrufstelle des Operators vor der in ihm, ohne Trenner dazwischen außer dem `/` vor `f`:

```fuga clean value=true
(defop f [] -> Float (random 1))
(let [x (f)] (= x (hash-float 0 (hash "/main/x#0/f#0") 0 0 1)))
```

Ein `fn` liest dort, wo er steht ([[FN-20]]): Zweimal aufgerufen, gibt er dieselbe Zahl, und `check` gibt an beiden Aufrufen den Hinweis `W-HINWEIS-03` ([[FN-21]]):

```fuga finding=W-HINWEIS-03@2,W-HINWEIS-03@2 value=true
(let [r (fn [] (random 1))]
  (= (r) (r)))
```

Ein `when` ist der Dann-Zweig; seine Bedingung liegt davor ([[EFFECT-18]]):

```pycon
>>> site_texts('(defisland a :tick 60 :out [(n Float :init 0.0)] (when (< (random 1) 0.5) (send (random 2) -> n)))\n(port a n)')
[(1, '/a#0'), (1, '/a/then#0')]
```

Ein `bypass` kommt im Weg nicht vor ([[BYPASS-05]]), und gezählt wird, wie es dasteht: erst die Bedingung, dann der Aufruf mit seinem ersten Eingang. Darunter dasselbe mit dem `let` und dem `if`, für die es steht:

```pycon
>>> site_texts('(let [a (bypass (< (random 1) 0.5) (+ (random 2) (random 3)))] a)')
[(1, '/main/a#0'), (1, '/main/a#1'), (1, '/main/a#2')]
>>> site_texts('(let [a (let [x (random 2)] (if (< (random 1) 0.5) x (+ x (random 3))))] a)')
[(1, '/main/a/x#0'), (1, '/main/a#0'), (1, '/main/a/else#0')]
```

In einer anderen Definition als einem `defop` oder einer Island kennt das Modell die Aufrufstelle nicht: N46 nennt „Island oder Definition“, aber nicht, wie eine andere Definition im Weg steht. In der Methode einer `instance` fragt kein Lauf danach, denn dort ist `random` der Fehler `E-FREI-01` ([[PURE-22]], [[RAND-07]]).

> [!missing] call-sites
> Die Aufrufstelle, wo ein Operator über seinen bloßen Namen läuft: Der Name steht für den `fn`, der den Operator dort aufruft ([[FN-05]]), aber N46 sagt nicht, ob er unter den Aufrufen derselben Art mitzählt. Das Modell hält an, wenn in einem solchen Operator `random` oder `new-id` rechnet, ebenso in jeder Definition, die kein `defop` und keine Island ist.

```fuga clean open=call-sites
(defop wuerfel [(y Int)] -> Float (random y))
(let [g wuerfel] (g 3))
```

## Modell

Der Prüfer rechnet für jede Stelle, wie sie geschrieben steht, ihren Text (`sites_in`); im Lauf setzt `call_site` die Texte über die Instanzen zusammen. Ein Ort im Lauf ist der Ort des Aufrufs, dann `AT`, dann der geschriebene Ort ([[20-expressions]]); ein Element liegt unter dem `for-each` mit seinem Schritt dazwischen ([[EACH-12]]). Die Schritte der Elemente gibt `call_site` für [[ID-03]] mit.

```python
import functools


def labels_of(path, facts):
    """The names of the let bindings and the branches on the way to this written place, from outside in; not those a
    bypass writes (BYPASS-05)."""
    node, out, around = facts.top[path[0]], (), None
    for i, k in enumerate(path[1:], 1):
        head = None if is_hull(node) or is_hull(around) else built_in(node, facts)
        if head == 'let' and k == 1 and let_parts(node) is not None and path[i + 1] % 2:     # a place in the bindings lies deeper
            name = node.items[1].items[path[i + 1] - 1]
            out += () if is_blank(name) else (written_name(name.text),)
        elif head == 'if' and k in (2, 3) or head == 'when' and k == 2:
            out += ('then' if k == 2 else 'else',)
        elif head == 'match' and k >= 2 and match_parts(node) is not None:
            out += ('case:' + case_of(node.items[k].items[0]),)
        node, around = node.items[k], node
    return out


def frame_of(top, facts):
    """The module and the island or definition a form on the top level is, as a text; None for another definition."""
    module = facts.modules and module_of(top, facts).name or ''
    if is_call(top) and top.items[0].text in ('defop', 'defisland'):
        return f'{module}/{written_name(top.items[1].text)}'
    return None if definition(top) else f'{module}/main'


def text_order(facts):
    """The written places in the order of the text, each |> read as the nested calls it stands for (DEFOP-31, ZS-26),
    each bypass as it is written (BYPASS-05)."""
    pipes = {node.path: whole for node, whole in facts.notes.get('pipes', [])}
    order = []
    def walk(node):
        node = pipes.get(node.path, node)
        order.append(node.path)
        for item in node.items if isinstance(node, Seq) else ():
            walk(item)
    for top in facts.top:
        walk(as_written(top))
    return {path: k for k, path in enumerate(order)}


@functools.lru_cache(maxsize=32)
def sites_in(trees):
    """For the run: the call site of each call of random, random2, random3, new-id and of an operator the program
    defines, by its written place, as a text."""
    facts = gather(trees)
    kinds = {node.path: SITES[built_in(node, facts)] for node in calls_of(facts, lambda head: head in SITES)}
    kinds.update({call.path: ('op', defop.items[1].text) for call, defop in operator_calls(facts)})
    counted, out, order = {}, {}, text_order(facts)
    for path in sorted(kinds, key=order.__getitem__):
        frame = frame_of(facts.top[path[0]], facts)
        if frame is not None:
            labels = labels_of(path, facts)
            n = counted[(frame, labels, kinds[path])] = counted.get((frame, labels, kinds[path]), -1) + 1
            out[path] = frame + ''.join('/' + x for x in labels) + f'#{n}'
    return out


def call_site(node, env):
    """The call site of a call in this tick as a text, and the steps of the elements on the way."""
    sites, parts = sites_in(env.values[PROGRAM]), [[]]
    for step in node.path:
        parts.append([]) if step == AT else parts[-1].append(step)
    text, keys = '', ()
    while parts:
        written = tuple(parts.pop())
        if written not in sites:
            not_modelled('call-sites', f'die Aufrufstelle in Zeile {node.line}')
        text = sites[written] + text
        while parts and parts[-1] and isinstance(parts[-1][-1], tuple):
            keys = (parts.pop()[-1],) + keys            # an element: its for-each lies in the same part as its body
    return text, keys


def site_texts(text):
    """The call sites a program writes: (line, text), in the order of the text; for the examples."""
    trees = read(text)
    lines = {n.path: n.line for t in trees for n in inside(t)}
    return [(lines[path], site) for path, site in sites_in(trees).items()]


def at_place(facts, path):
    """The node of the program at this place; None where none stands."""
    if 'places' not in facts.notes:
        facts.notes['places'] = {n.path: n for t in facts.top for n in inside(t)}
    return facts.notes['places'].get(path)
```
