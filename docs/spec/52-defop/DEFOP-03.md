---
type: rule
id: DEFOP-03
title: "Die Aufruf-Instanz"
status: proposed
source: "kern 4.1 Nr. 2 (E5)"
---
# DEFOP-03 Die Aufruf-Instanz

> Parameter, die Aufruf-Instanz;

Der Satz steht in kern 4.1 Nr. 2 nach "Der Kontext eines Namens ist der Ort seiner Definition:"; den Teil für `let` und für einen Ausdruck ohne Namen trägt [[PREV-02]]. Der Kontext eines Parameters ist die Aufruf-Instanz: Jede Stelle, die einen `defop` aufruft, hat ihre eigene Instanz, und ein `prev` auf einen Parameter liest seinen Wert beim vorigen Aufruf an derselben Stelle. Hier bekommt `x` in jedem Tick `t` mal 21:

```fuga clean value=0,21,42
(defop vorher [(x Int)] -> Int
  (prev x 0))
(let [t (+ (prev t 0) 1)]
  (vorher (* t 21)))
```

Die Zelle eines Parameters gehört der Instanz, nicht dem `prev`, das sie liest. Sie läuft, sooft die Instanz läuft, auch wenn der Leser in einem Zweig pausiert ([[PREV-03]]). Hier ruht der Zweig im zweiten Tick, und im dritten liest `(prev x 0)` die 2 aus dem zweiten:

```fuga clean value=0,0,2
(defop f [(x Int) (c Bool)] -> Int
  (if c (prev x 0) 0))
(let [t (+ (prev t 0) 1)]
  (f t (not (= t 2))))
```

Zwei Aufrufstellen sind zwei Instanzen, und jede hat ihren eigenen Zustand, auch der `let` in ihrem Körper. Teilten sie eine Zelle, ergäbe der zweite Tick nicht 202:

```fuga clean value=101,202,303
(defop summe [(x Int)] -> Int
  (let [s (+ (prev s 0) x)] s))
(+ (summe 1) (summe 100))
```

Ebenso das Bit eines eigenen Zweigs ([[ENTER-02]]): Im ersten Aufruf läuft der Zweig von Anfang an, im zweiten erst ab dem zweiten Tick, und jeder Aufruf tritt dann einmal ein.

```fuga clean value=1,12,22
(defop eintritt [(c Bool)] -> Int
  (if c (if (entered?) 1 2) 0))
(let [t (+ (prev t 0) 1)]
  (+ (eintritt true) (* 10 (eintritt (< 1 t)))))
```

Wo die Aufrufstelle in einem Kontext steht, den das Modell für einen Operator noch nicht trägt, hält es an. Ob ein Operator Zustand hat, leitet der Compiler ab (kern 3 Nr. 1); das Modell leitet es nicht ab (Kasten `derived` in [[52-defop]]). Steht in seinem Körper `prev`, `every-when` oder `(entered?)`, hält es an, wo er in einem `fn` oder im Startwert eines `prev` aufgerufen wird:

```fuga clean open=derived
(defop zaehler [] -> Int
  (let [n (+ (prev n 0) 1)] n))
(let [f (fn [] (zaehler))]
  (f))
```

```fuga clean open=derived
(defop zaehler [] -> Int
  (let [n (+ (prev n 0) 1)] n))
(let [a (prev a (zaehler))]
  a)
```

Auch durch einen anderen Operator hindurch:

```fuga clean open=derived
(defop zaehler [] -> Int
  (let [n (+ (prev n 0) 1)] n))
(defop weiter [] -> Int (+ (zaehler) 1))
(let [f (fn [] (weiter))]
  (f))
```

Ohne solche Formen im Körper rechnet das Modell:

```fuga clean value=6
(defop doppelt [(x Int)] -> Int (* x 2))
(let [f (fn [y] (doppelt y))]
  (f 3))
```

Liest der Körper `(entered?)`, liest es den Kontext um den Aufruf, auch wo der Aufruf im Körper eines `reset-when` oder eines `every-when` steht, wie ein `(entered?)`, das selbst dort steht ([[ENTER-07]], [[ENTER-08]]):

```fuga clean value=true,false,false
(defop frisch [] -> Bool (entered?))
(reset-when true (frisch))
```

```fuga clean value=true,false,false
(defop frisch [] -> Bool (entered?))
(every-when true (frisch))
```

Steht das `(entered?)` im Körper des `defop` in einem Startwert und der Aufruf im Körper eines `every-when`, hält das Modell an ([[NR-20]]). Es prüft dabei nicht, ob ein Zweig dazwischen liegt, dessen Bit `(entered?)` dann läse; an einem `(entered?)`, das selbst im Körper steht, hält es in diesem Fall nicht an ([[ENTER-08]]):

```fuga clean open=NR-20
(defop frisch [] -> Bool
  (let [e false]
    (prev e (entered?))))
(every-when true (frisch))
```

## Modell

Die Instanz ist der `defop`, an den Ort seines Aufrufs gelegt ([[20-expressions]], `AT`). Jede Zelle in ihrem Körper liegt deshalb in ihr, die eines Parameters an ihrem Ort.

```python
def instance(definition, call):
    """The defop as it computes at one call: the same tree, placed under the call."""
    return placed(definition, call.path + (AT,) + definition.path)


def parameters(inst, args, env, run):
    """What the body of an instance sees: the operators on the top level and the parameters, whose context is the instance."""
    inner = Env(dict(env.values), dict(env.places))
    for p, a in zip(defop_parts(inst)[1], args):
        inner.values[p.items[0].text] = a
        inner.places[p.items[0].text] = inst.path
        run.fresh[(inst.path, p.items[0].text)] = a
    return inner


@rule('DEFOP-03')
def instance_context(facts):
    """Where the model stops: a call in a context the model does not carry for an instance."""
    fns = [node for node, owner in facts.notes.get('fns', [])]
    prevs = facts.notes.get('prevs', [])
    slower = [e for node in facts.notes.get('every-whens', []) for e in node.items[2:]]
    started = [n.path for n in facts.notes.get('entered', []) if any(in_start_of(n.path, p) for p in prevs)]
    for call, defop in operator_calls(facts):
        name = defop.items[1].text
        if in_body(defop, state_places(facts), facts):
            if any(lies_in(call.path, f.path) for f in fns) or any(in_start_of(call.path, p) for p in prevs):
                not_modelled('derived', f'{name} in Zeile {call.line} kann Zustand haben und steht in einem fn oder einem Startwert')
        if in_body(defop, started, facts) and any(lies_in(call.path, e.path) for e in slower):
            open_question('NR-20', f'{name} in Zeile {call.line} liest (entered?) in einem Startwert und steht im Körper eines every-when')
    return []
```
