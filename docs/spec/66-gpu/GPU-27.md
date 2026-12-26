---
type: rule
id: GPU-27
title: "Schrittzahl oder Abbruch nach einem GPU-Wert"
status: decided
diagnostic: E-GPU-02
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
---
# GPU-27 Schrittzahl oder Abbruch nach einem GPU-Wert

> Eine Schrittzahl oder ein Abbruch auf oberster Ebene nach einem GPU-Wert ist ein Fehler.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Schrittzahl oder Abbruch auf oberster Ebene nach einem GPU-Wert“, mit der Quelle kern 9.2. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Zeile 2 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-GPU-02`; der Ausweg ist `readback` oder eine feste Zahl (F16, F75). Im Dokument steht `(round (* 8.0 (mean a :else 0.0)))` als Schrittzahl; `round` kennt das Modell nicht, `count` ebenso auf der GPU:

```fuga finding=E-GPU-02@2 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (iterate a (count a) (fn [t i] (* t 0.5)) :max 8))
```

Ebenso die Zahl von `range`, `bounded` und `iterate-all`:

```fuga finding=E-GPU-02@2 size=2x2
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (range (count a)))
```

```fuga finding=E-GPU-02@2 size=2x2
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (bounded [1 2 3] (count a)))
```

```fuga finding=E-GPU-02@2 size=2x2
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (iterate-all a (count a) (fn [t i] (* t 0.5)) :max 8))
```

Ein Abbruch nach einem GPU-Wert ebenso ([[GPU-47]]), auch hinter `:max`:

```fuga finding=E-GPU-02@2 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (iterate-until a (fn [t i] (* t 0.5)) (fn [t] (< (mean t :else 0.0) 0.1)) :max 8))
```

```fuga finding=E-GPU-02@2 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (iterate a 2 (fn [t i] (* t 0.5)) :max (count a)))
```

Mit `readback` erlaubt, einen Tick später: Im ersten Tick ist die Zahl der Schritte der Startwert 0, im zweiten die 4 aus dem ersten Tick:

```fuga clean value=2x2[1.0;2.0|3.0;4.0],2x2[0.0625;0.125|0.1875;0.25] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (iterate a (readback (count a) 0) (fn [t i] (* t 0.5)) :max 8))
```

Ist die Bedingung nicht als `fn` geschrieben, ist das `E-FORM-03` ([[FORM-01]]), und an ihr zeigt der Text keine Schrittzahl:

```fuga finding=E-FORM-03@1
(iterate-until 0 (fn [x i] (+ x 1)) (fn [3 x] (< 3 x)) :max 5)
```

Ist sie gar keine Funktion, ist das `E-TYP-09`, und auch an ihr zeigt der Text keine Schrittzahl:

```fuga finding=E-TYP-09@1
(iterate-until 0 (fn [x i] (+ x 1)) 5 :max 5)
```

Ein Fehler ist auch eine Bedingung, die je Bildpunkt rechnet:

```fuga finding=E-GPU-02@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (iterate-until a (fn [t i] (* t 0.5)) (fn [t] (< t 0.1)) :max 8))
```

## Modell

```python
COUNTS = {'range': 0, 'iterate': 1, 'iterate-all': 1, 'bounded': 1}    # head: the position of its number of steps


@rule('GPU-27')
def count_on_the_gpu(facts):
    """A number of steps, a :max or the condition of iterate-until on the GPU, outside a GPU body."""
    t = typing(facts)
    for node in facts.notes.get('operations', []):
        head, (args, options) = node.items[0].text, call_parts(node)
        at = [args[COUNTS[head]]] if head in COUNTS and len(args) > COUNTS[head] else []
        types = [final_type(a, t) for a in at + ([options[':max']] if ':max' in options else [])]
        types += [typ.args[-1] for typ in [final_type(a, t) for a in args[2:] if head == 'iterate-until'] if shown_fn(typ)]
        if any(shape(typ) for typ in types) and on_top(node, facts):
            yield Finding('E-GPU-02', node.line, 'eine Schrittzahl oder ein Abbruch liegt auf der CPU; ein Wert der GPU kommt nur über readback dorthin')


def shown_fn(typ):
    return isinstance(typ, Con) and typ.name == 'Fn'
```
