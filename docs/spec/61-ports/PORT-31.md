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

Ein Operator mit Zustand: Der Satz verlangt `E-REIN-05` am Aufruf `(zaehler)` in Zeile 3, wie [[PREV-09]] im Startwert. Ob ein Operator Zustand hat, leitet das Modell nicht ab; es hält an (Kasten `derived` in [[52-defop]]):

```fuga clean open=derived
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

Eine Wirkung: Der Satz verlangt `E-REIN-05` am inneren `send` in Zeile 3, auch wenn es an den eigenen Ausgang der Island geht. Das Modell meldet keine Wirkung als unrein und hält an ihr an (Kasten `effect-purity` in [[62-effects]]):

```fuga clean open=effect-purity
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(defisland b :tick 60 :out [(m Int :init 0)]
  (send (port a n :init (do (send 2 -> m) 0)) -> m))
(port b m)
```

## Modell

Das `:init` jedes Lesers ist für den Prüfer ein Startwert: Er sucht darin, was [[PREV-06]], [[EVERY-03]], [[ENTER-09]] und [[DEFOP-03]] im Startwert eines `prev` suchen. Eine Wirkung dort findet der Kasten `effect-purity` in [[62-effects]].

```python
def reader_inits(facts):
    """The :init at every reader, (port a n :init v) and (control c :init v)."""
    reads = [(n, 2) for n in facts.notes.get('port-reads', [])] + [(n, 1) for n in facts.notes.get('control-reads', [])]
    return [init for init in (option(read_parts(n, k)[1], ':init') for n, k in reads) if init is not None]


@rule('PORT-31')
def state_in_reader_init(facts):
    for init in reader_inits(facts):
        for p in facts.notes.get('prevs', []):
            own = p.target is None or p.target.binding is not None and lies_in(p.target.binding.place, init.path)
            if lies_in(p.place, init.path) and not p.unclear and own:
                yield Finding('E-REIN-05', p.line, 'das :init des Lesers hat eigenen Zustand: eine Zelle liegt in ihm')
        for node in facts.notes.get('every-whens', []):
            if lies_in(node.path, init.path):
                yield Finding('E-REIN-05', node.line, 'das :init des Lesers hat eigenen Zustand: den Lauf-Zustand eines every-when')
        for node in facts.notes.get('entered', []):
            if lies_in(node.path, init.path) and branch_between(init, node, facts):
                yield Finding('E-REIN-05', node.line, 'das :init des Lesers hat eigenen Zustand: das Bit eines eigenen Zweigs mit (entered?)')
        for call, defop in operator_calls(facts):
            if lies_in(call.path, init.path) and in_body(defop, state_places(facts), facts):
                not_modelled('derived', f'{defop.items[1].text} in Zeile {call.line} kann Zustand haben und steht im :init eines Lesers')
```
