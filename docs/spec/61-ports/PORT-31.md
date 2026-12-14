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

Einen Operator ohne Zustand darf ein `:init` am Leser aufrufen wie ein Startwert ([[PREV-09]]), und das Modell rechnet ihn:

```fuga clean value=5,1,1
(defop fuenf [] -> Int 5)
(defisland a :tick 60 :out [(n Int)] (send 1 -> n))
(port a n :init (fuenf))
```

Eine Wirkung: Der Satz verlangt `E-REIN-05` am inneren `send` in Zeile 3, auch wenn es an den eigenen Ausgang der Island geht. Das Modell meldet keine Wirkung als unrein und hält an ihr an (Kasten `effect-purity` in [[62-effects]]):

```fuga clean open=effect-purity
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(defisland b :tick 60 :out [(m Int :init 0)]
  (send (port a n :init (do (send 2 -> m) 0)) -> m))
(port b m)
```

## Modell

Das `:init` jedes Lesers ist für den Prüfer ein Startwert: Er sucht darin, was [[PREV-06]], [[EVERY-03]], [[ENTER-09]] und [[PREV-09]] im Startwert eines `prev` suchen; ob ein Operator Zustand hat, leitet [[DEFOP-19]] ab. Liegt die Stelle in zwei `:init`, eines im anderen, gibt er den Befund einmal und hält an [[NR-72]] an, wie bei einem Startwert in einem Startwert ([[40-state]]). Eine Wirkung dort findet der Kasten `effect-purity` in [[62-effects]].

```python
def reader_inits(facts):
    """The :init at every reader, (port a n :init v) and (control c :init v)."""
    reads = [(n, 2) for n in facts.notes.get('port-reads', [])] + [(n, 1) for n in facts.notes.get('control-reads', [])]
    return [init for init in (option(read_parts(n, k)[1], ':init') for n, k in reads) if init is not None]


@rule('PORT-31')
def state_in_reader_init(facts):
    inits = reader_inits(facts)
    for p in facts.notes.get('prevs', []):
        own = [init for init in inits if lies_in(p.place, init.path)
               and (p.target is None or p.target.binding is not None and lies_in(p.target.binding.place, init.path))]
        if not p.unclear:
            yield from once(facts, own, p.line, 'E-REIN-05', 'das :init des Lesers hat eigenen Zustand: eine Zelle liegt in ihm')
    for node in facts.notes.get('every-whens', []):
        yield from once(facts, [init for init in inits if lies_in(node.path, init.path)], node.line, 'E-REIN-05',
                        'das :init des Lesers hat eigenen Zustand: den Lauf-Zustand eines every-when')
    for node in facts.notes.get('entered', []):
        yield from once(facts, [init for init in inits if lies_in(node.path, init.path) and branch_between(init, node, facts)], node.line,
                        'E-REIN-05', 'das :init des Lesers hat eigenen Zustand: das Bit eines eigenen Zweigs mit (entered?)')
    for call, cell, read, element in derived(facts):
        around = [init for init in inits if lies_in(call.path, init.path)]
        if cell is not None:
            yield from once(facts, around, call.line, 'E-REIN-05', f'das :init des Lesers ruft einen Operator mit Zustand auf: {cell}')
        elif element is not None and around:
            leave_open(facts, 'NR-57', f'ob der Operator, den das :init des Lesers in Zeile {call.line} aufruft, Zustand hat: {element}')
```
