---
type: rule
id: PORT-31
title: ":init am Leser gilt wie ein Startwert"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: E-REIN-05
---
# PORT-31 :init am Leser gilt wie ein Startwert

> `:init` am Leser, `(port a n :init v)`, gilt wie der Startwert eines `prev`: rein, Lesen erlaubt.

Aus P4 ([[ADR-0056]]), der erste Satz der Empfehlung; der zweite, für das `:init` im Kopf, ist N30 ([[PORT-22]]). P4 beruft sich auf `kern.md` 9.1 und dort auf die Zeile „Startwert eines `prev`; `:init` einer Sammlung | rein; Lesen ist erlaubt (E6)“. Was der Startwert eines `prev` nicht darf, darf deshalb auch ein `:init` am Leser nicht, und zwar mit dem Code des Startwerts: [[PREV-10]] gibt ihm `E-REIN-05`, „auch für einen Operator mit Zustand und für eine Wirkung“. Dass „gilt wie“ auch den Code meint, sagt P4 nicht eigens; das ist die Lesart. Dasselbe gilt am Leser eines Control, `(control c :init v)` ([[PORT-29]]).

Eigener Zustand: Der Satz verlangt `E-REIN-05` am `prev` in Zeile 2, wie [[PREV-06]] im Startwert:

```fuga finding=E-REIN-05@2
(defisland a :tick 60 :out [(n Int)] (send 1 -> n))
(port a n :init (let [x (+ (prev x 0) 1)] x))
```

Ebenso ein `prev` über einem Ausdruck ohne Namen, an dem [[PREV-05]] dazu warnt:

```fuga finding=E-REIN-05@2,W-ZUSTAND-03@2
(defisland a :tick 60 :out [(n Int)] (send 1 -> n))
(port a n :init (prev (+ 1 1) 0))
```

Über einem Loch `_` weiß das Modell nicht, ob das `prev` auf einen Namen zurückblickt ([[PREV-05]]), wie im Startwert ([[PREV-06]]):

```fuga clean open=holes
(defisland a :tick 60 :out [(n Int)] (send 1 -> n))
(port a n :init (prev _ 0))
```

Ein `every-when` ([[EVERY-03]]) und `(entered?)` in einem eigenen Zweig ([[ENTER-09]]):

```fuga finding=E-REIN-05@2
(defisland a :tick 60 :out [(n Int)] (send 1 -> n))
(port a n :init (every-when true 1))
```

```fuga finding=E-REIN-05@2
(defisland a :tick 60 :out [(n Int)] (send 1 -> n))
(port a n :init (if true (if (entered?) 1 2) 0))
```

Wo `(entered?)` in keinem eigenen Zweig des `:init` steht, liest es wie im Startwert den Kontext, in dem der Leser steht ([[ENTER-09]]), hier den von `main`: In Tick 0 ist `(entered?)` wahr, danach liest `main` die Nachrichten von `a`:

```fuga clean value=true,false,false
(defisland a :tick 60 :out [(n Bool)] (send false -> n))
(port a n :init (entered?))
```

Im Körper eines `for-each` liest `(entered?)` das Bit eines Elements ([[EACH-14]]). Ob das eigener Zustand des `:init` ist, ist offen wie im Startwert ([[NR-57]]), und das Modell hält an:

```fuga clean open=NR-57
(defisland a :tick 60 :out [(n Int)] (send 1 -> n))
(port a n :init (count (for-each [x [1 2]] (entered?))))
```

Am Leser eines Control ebenso, hier am `prev` in Zeile 2:

```fuga finding=E-REIN-05@2
(Control c :default 0.5)
(control c :init (let [x (+ (prev x 0.0) 1.0)] x))
```

Lesen ist erlaubt. `main` liest in Tick 0 sein `tick-rate`, danach die Nachrichten von `a`:

```fuga clean value=60.0,1.0,1.0
(defisland a :tick 60 :out [(n Float)] (send 1.0 -> n))
(port a n :init tick-rate)
```

Ein `prev` auf einen Namen, der außen gebunden ist, liest dessen Zelle und legt im `:init` keine an. In Tick 0 hat die Zelle von `k` noch keinen Wert, und das `prev` gibt seinen Startwert:

```fuga clean value=7,1,1
(defisland a :tick 60 :out [(n Int)] (send 1 -> n))
(let [k 5]
  (port a n :init (prev k 7)))
```

Einen Namen, den nichts bindet, kennt das Modell nicht; er kann aus der Bibliothek kommen (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(defisland a :tick 60 :out [(n Int)] (send 1 -> n))
(port a n :init (prev zz 0))
```

Ein Operator mit Zustand: Der Satz verlangt `E-REIN-05` am Aufruf `(zaehler)` in Zeile 3, wie [[PREV-09]] im Startwert:

```fuga finding=E-REIN-05@3
(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
(defisland a :tick 60 :out [(n Int)] (send 1 -> n))
(port a n :init (zaehler))
```

Einen Operator ohne Zustand darf ein `:init` am Leser aufrufen wie ein Startwert ([[PREV-09]]), und das Modell rechnet ihn:

```fuga clean value=5,1,1
(defop fuenf [] -> Int 5)
(defisland a :tick 60 :out [(n Int)] (send 1 -> n))
(port a n :init (fuenf))
```

Auch in einem eigenen Zweig des `:init`, denn er liest nichts; [[DEFOP-18]] spricht nur von einem Operator, der `(entered?)` an seiner Aufrufstelle liest:

```fuga clean value=5,1,1
(defop fuenf [] -> Int 5)
(defisland a :tick 60 :out [(n Int)] (send 1 -> n))
(port a n :init (if true (fuenf) 0))
```

Ein Operator, der `(entered?)` an seiner Aufrufstelle liest, hat keinen Zustand ([[DEFOP-17]]). Ruft ihn das `:init` außerhalb seiner eigenen Zweige auf, liest er den Kontext des Lesers, wie `(entered?)` selbst:

```fuga clean value=true,false,false
(defop frisch [] -> Bool (entered?))
(defisland a :tick 60 :out [(n Bool)] (send false -> n))
(port a n :init (frisch))
```

Ruft ihn das `:init` in einem eigenen Zweig oder Element-Körper auf, ist das Bit dieses Zweigs Zustand des `:init`, wie im Startwert ([[DEFOP-18]]); der Satz verlangt `E-REIN-05` am Aufruf in Zeile 3:

```fuga finding=E-REIN-05@3
(defop frisch [] -> Bool (entered?))
(defisland a :tick 60 :out [(n Bool)] (send false -> n))
(port a n :init (if true (frisch) false))
```

```fuga finding=E-REIN-05@3
(defop frisch [] -> Bool (entered?))
(defisland a :tick 60 :out [(n Int)] (send 1 -> n))
(port a n :init (count (for-each [x [1 2]] (frisch))))
```

Ebenso über einen `fn` im `:init`, der ihn in seinem eigenen Zweig aufruft; der `fn` bekommt dazu `E-REIN-01` ([[FN-12]]):

```fuga finding=E-REIN-01@3,E-REIN-05@3
(defop frisch [] -> Bool (entered?))
(defisland a :tick 60 :out [(n Bool)] (send false -> n))
(port a n :init (let [g (fn [] (if true (frisch) false))] (g)))
```

Steht dazwischen ein `fn` im Element-Körper, der `frisch` außerhalb seiner Zweige aufruft, liest `frisch` das Bit des Elements, wo der `fn` steht ([[FN-11]]). Ob das Zustand des `:init` ist, ist offen wie im Startwert ([[NR-57]], [[DEFOP-18]]), und das Modell hält an:

```fuga clean open=NR-57
(defop frisch [] -> Bool (entered?))
(defisland a :tick 60 :out [(n Int)] (send 1 -> n))
(port a n :init (count (for-each [x [1 2]] (let [g (fn [] (frisch))] (g)))))
```

Liest der Operator `(entered?)` im Körper eines `for-each`, ist offen, ob das Bit des Elements Zustand ist ([[NR-57]]), und das Modell hält an, wie im Startwert ([[PREV-09]]):

```fuga clean open=NR-57
(defop neu [] -> Int (count (for-each [x [1 2]] (entered?))))
(defisland a :tick 60 :out [(n Int)] (send 1 -> n))
(port a n :init (neu))
```

Steht ein Leser im `:init` eines anderen, liegt der Zustand des inneren in beiden. Ob dann jeder seinen Befund bekommt, fragt [[NR-72]]; der Prüfer gibt ihn einmal und hält an, hier am `every-when` in Zeile 3:

```pycon
>>> facts = gather(read('''(defisland a :tick 60 :out [(n Int)] (send 1 -> n))
... (port a n :init
...   (port a n :init (every-when true 1)))'''))
>>> [(x.code, x.line) for x in state_in_reader_init(facts)], facts.undetermined
([('E-REIN-05', 3)], ['NR-72: Zeile 3 liegt in 2 Stellen derselben Art, eine in der anderen'])
```

Ebenso, wo ein Leser im Startwert eines `prev` steht oder ein `prev` im `:init` eines Lesers: Den Befund gibt dann die Regel des Startwerts ([[PREV-09]]), und das Modell hält an [[NR-72]] an:

```pycon
>>> facts = gather(read('''(defop zaehler [] -> Int (let [n (+ (prev n 0) 1)] n))
... (defisland a :tick 60 :out [(n Int)] (send 1 -> n))
... (let [b (prev b (port a n :init (zaehler)))] b)'''))
>>> [(x.code, x.line) for x in state_in_reader_init(facts)], [(x.code, x.line) for x in stateful_call_in_start(facts)], facts.undetermined
([], [('E-REIN-05', 3)], ['NR-72: Zeile 3 liegt im :init eines Lesers und im Startwert eines prev, eines im anderen'])
```

Ebenso für eine Zelle, deren Name im inneren `:init` gebunden ist: Sie liegt im `:init` und im Startwert von `b`, und den Befund gibt [[PREV-06]]:

```pycon
>>> facts = gather(read('''(defisland a :tick 60 :out [(n Int)] (send 1 -> n))
... (let [b (prev b (port a n :init (let [x (+ (prev x 0) 1)] x)))] b)'''))
>>> [(x.code, x.line) for x in state_in_reader_init(facts)], [(x.code, x.line) for x in state_in_start(facts)], facts.undetermined
([], [('E-REIN-05', 2)], ['NR-72: Zeile 2 liegt im :init eines Lesers und im Startwert eines prev, eines im anderen'])
```

Ebenso für den Lauf-Zustand eines `every-when` ([[EVERY-03]]), hier mit dem `prev` im `:init` des Lesers:

```pycon
>>> facts = gather(read('''(defisland a :tick 60 :out [(n Int)] (send 1 -> n))
... (let [c 1] (port a n :init (prev c (every-when true 1))))'''))
>>> [(x.code, x.line) for x in state_in_reader_init(facts)], [(x.code, x.line) for x in every_when_in_start(facts)], facts.undetermined
([], [('E-REIN-05', 2)], ['NR-72: Zeile 2 liegt im :init eines Lesers und im Startwert eines prev, eines im anderen'])
```

für `(entered?)` in einem eigenen Zweig ([[ENTER-09]]):

```pycon
>>> facts = gather(read('''(defisland a :tick 60 :out [(n Int)] (send 1 -> n))
... (let [b (prev b (port a n :init (if true (entered?) false)))] b)'''))
>>> [(x.code, x.line) for x in state_in_reader_init(facts)], [(x.code, x.line) for x in own_branch_in_start(facts)], facts.undetermined
([], [('E-REIN-05', 2)], ['NR-72: Zeile 2 liegt im :init eines Lesers und im Startwert eines prev, eines im anderen'])
```

und für das Bit eines Operators, den dort ein eigener Zweig aufruft ([[DEFOP-18]]):

```pycon
>>> facts = gather(read('''(defop frisch [] -> Bool (entered?))
... (defisland a :tick 60 :out [(n Int)] (send 1 -> n))
... (let [b (prev b (port a n :init (if true (frisch) false)))] b)'''))
>>> [(x.code, x.line) for x in state_in_reader_init(facts)], [(x.code, x.line) for x in reading_call_in_branch_of_start(facts)], facts.undetermined
([], [('E-REIN-05', 3)], ['NR-72: Zeile 3 liegt im :init eines Lesers und im Startwert eines prev, eines im anderen'])
```

Eine Wirkung: Der Satz verlangt `E-REIN-05` am inneren `send` in Zeile 3, auch wenn es an den eigenen Ausgang der Island geht. Das Modell meldet keine Wirkung als unrein und hält an ihr an (Kasten `effect-purity` in [[62-effects]]):

```fuga clean open=effect-purity
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(defisland b :tick 60 :out [(m Int :init 0)]
  (send (port a n :init (do (send 2 -> m) 0)) -> m))
(port b m)
```

## Modell

Das `:init` jedes Lesers ist für den Prüfer ein Startwert: Er sucht darin, was [[PREV-06]], [[EVERY-03]], [[ENTER-09]], [[EACH-14]], [[PREV-09]] und [[DEFOP-18]] im Startwert eines `prev` suchen; ob ein Operator Zustand hat, leitet [[DEFOP-19]] ab. Liegt die Stelle in zwei `:init`, eines im anderen, gibt er den Befund einmal und hält an [[NR-72]] an, wie bei einem Startwert in einem Startwert ([[40-state]]). Liegt sie in einem `:init` und in einem Startwert, gibt die Regel des Startwerts den Befund, und der Prüfer hält ebenso an [[NR-72]] an. Eine Wirkung dort findet der Kasten `effect-purity` in [[62-effects]].

```python
def reader_inits(facts):
    """The :init at every reader, (port a n :init v) and (control c :init v)."""
    reads = [(n, 2) for n in facts.notes.get('port-reads', [])] + [(n, 1) for n in facts.notes.get('control-reads', [])]
    return [init for init in (option(read_parts(n, k)[1], ':init') for n, k in reads) if init is not None]


def starts_of(place, facts):
    """The prevs in whose start value the place lies (40-state)."""
    return [p for p in facts.notes.get('prevs', []) if in_start_of(place, p)]


def once_in_init(facts, inits, starts, line, code, text):
    """The finding once where the place lies in the :init of a reader. Where it lies in a start value too, the rules of the start value
    give it (40-state), and whether each gets its own is open (NR-72), as for a start value in a start value."""
    if inits and starts:
        leave_open(facts, 'NR-72', f'Zeile {line} liegt im :init eines Lesers und im Startwert eines prev, eines im anderen')
    else:
        yield from once(facts, inits, line, code, text)


@rule('PORT-31')
def state_in_reader_init(facts):
    inits = reader_inits(facts)
    for p in facts.notes.get('prevs', []):
        if p.unclear:
            continue
        mine = lambda place: p.target is None or p.target.binding is not None and lies_in(p.target.binding.place, place)
        yield from once_in_init(facts, [i for i in inits if lies_in(p.place, i.path) and mine(i.path)],
                                [q for q in starts_of(p.place, facts) if mine(q.place + (2,))], p.line,
                                'E-REIN-05', 'das :init des Lesers hat eigenen Zustand: eine Zelle liegt in ihm')
    for node in facts.notes.get('every-whens', []):
        yield from once_in_init(facts, [i for i in inits if lies_in(node.path, i.path)], starts_of(node.path, facts), node.line,
                                'E-REIN-05', 'das :init des Lesers hat eigenen Zustand: den Lauf-Zustand eines every-when')
    for node in facts.notes.get('entered', []):
        around = [i for i in inits if lies_in(node.path, i.path)]
        yield from once_in_init(facts, [i for i in around if branch_between(i, node, facts)],
                                [q for q in starts_of(node.path, facts) if branch_between(q.start, node, facts)], node.line,
                                'E-REIN-05', 'das :init des Lesers hat eigenen Zustand: das Bit eines eigenen Zweigs mit (entered?)')
        if any(not branch_between(i, node, facts) and innermost_context(i, node) == 'element' for i in around):
            leave_open(facts, 'NR-57', f'(entered?) in Zeile {node.line} liest das Bit eines Elements im :init eines Lesers')
    for call, cell, read, element in derived(facts):
        around, starts = [i for i in inits if lies_in(call.path, i.path)], starts_of(call.path, facts)
        if cell is not None:
            yield from once_in_init(facts, around, starts, call.line, 'E-REIN-05', f'das :init des Lesers ruft einen Operator mit Zustand auf: {cell}')
        elif element is not None and around:
            leave_open(facts, 'NR-57', f'ob der Operator, den das :init des Lesers in Zeile {call.line} aufruft, Zustand hat: {element}')
        if read is not None and cell is None:
            bits = [i for i in around if bit_at(i, call, facts)]
            yield from once_in_init(facts, bits, [q for q in starts if bit_at(q.start, call, facts)], call.line, 'E-REIN-05',
                                    f'das :init des Lesers hat eigenen Zustand: das Bit eines eigenen Zweigs oder Element-Körpers, über {read}')
            if any(all(i is not b for b in bits) and element_between(i, call) for i in around):
                leave_open(facts, 'NR-57', f'({call.items[0].text}) in Zeile {call.line} liest über einen fn das Bit eines Elements im :init eines Lesers')
```
