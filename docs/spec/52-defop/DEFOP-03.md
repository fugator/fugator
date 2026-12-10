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

Liest der Körper `(entered?)`, hält das Modell an, wo der Aufruf im Körper eines `reset-when` oder eines `every-when` steht, wie an einem `(entered?)`, das selbst dort steht ([[46-entered]], Kästen `reset-entry` und `slower-entry`):

```fuga clean open=reset-entry
(defop frisch [] -> Bool (entered?))
(reset-when true (frisch))
```

```fuga clean open=slower-entry
(defop frisch [] -> Bool (entered?))
(every-when true (frisch))
```

An zwei offenen Fragen hält das Modell auch durch einen Aufruf hindurch an; die Beispiele stehen bei den Fragen. Liegt im Körper eines `reset-when` Zustand in der Bedingung eines `every-when`, auch in einem Operator, den der Körper aufruft, hält es an [[NR-49]]. Diesen Halt trägt die Regel ganz, auch wo kein Aufruf im Spiel ist, weil sie die Aufrufe dafür ohnehin verfolgt. Ruft der Körper eines `every-when` einen Operator auf, in dem ein `reset-when` auf einen Parameter zurücksetzt, hält es an [[NR-50]]; was ohne Aufruf geschieht, prüft [[44-every-when]].

## Modell

Die Instanz ist der `defop`, an den Ort seines Aufrufs gelegt ([[20-expressions]], `AT`). Jede Zelle in ihrem Körper liegt deshalb in ihr, die eines Parameters an ihrem Ort. `beating` und `cued` sammeln die Orte, an denen die zwei Fragen oben anhalten.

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


def beating(facts):
    """The every-whens with state in their condition: a cell, a run, or a call of an operator that can have state (NR-49)."""
    cells = [p.place if p.target is None or p.target.binding is None else p.target.binding.place for p in facts.notes.get('prevs', [])]
    whens = facts.notes.get('every-whens', [])
    return [w for w in whens
            if any(lies_in(place, w.items[1].path) for place in cells + [v.path for v in whens])
            or any(lies_in(call.path, w.items[1].path) and in_body(defop, state_places(facts), facts)
                   for call, defop in operator_calls(facts))]


def cued(facts):
    """The places of the reset-whens whose condition reads a parameter of a defop (NR-50)."""
    defops = facts.notes.get('defops', [])
    places = [node.path for node, own in defops]
    names = [own for node, own in defops]
    return [r.path for r in facts.notes.get('resets', [])
            if any(lies_in(u.path, r.items[1].path) and u.binding is not None and u.binding.place in places
                   and u.binding not in names for u in facts.uses)]


@rule('DEFOP-03')
def instance_context(facts):
    """Where the model stops: a call in a context the model does not carry for an instance, or at an open question about it."""
    fns = [node for node, owner in facts.notes.get('fns', [])]
    prevs = facts.notes.get('prevs', [])
    resets = [e for node in facts.notes.get('resets', []) for e in node.items[2:]]
    slower = [e for node in facts.notes.get('every-whens', []) for e in node.items[2:]]
    entered = [n.path for n in facts.notes.get('entered', [])]
    beats, cues = beating(facts), cued(facts)
    for call, defop in operator_calls(facts):
        name = defop.items[1].text
        if in_body(defop, state_places(facts), facts):
            if any(lies_in(call.path, f.path) for f in fns) or any(in_start_of(call.path, p) for p in prevs):
                not_modelled('derived', f'{name} in Zeile {call.line} kann Zustand haben und steht in einem fn oder einem Startwert')
        if in_body(defop, entered, facts):
            if any(lies_in(call.path, e.path) for e in resets):
                not_modelled('reset-entry', f'{name} in Zeile {call.line} liest (entered?) im Körper eines reset-when')
            if any(lies_in(call.path, e.path) for e in slower):
                not_modelled('slower-entry', f'{name} in Zeile {call.line} liest (entered?) im Körper eines every-when')
        if any(lies_in(call.path, e.path) for e in resets) and in_body(defop, [w.path for w in beats], facts):
            open_question('NR-49', f'{name} in Zeile {call.line} zählt im Körper eines reset-when einen Schlag für ein every-when')
        if any(lies_in(call.path, e.path) for e in slower) and in_body(defop, cues, facts):
            open_question('NR-50', f'{name} in Zeile {call.line} setzt im Körper eines every-when auf einen Parameter zurück')
    for w in beats:
        if any(lies_in(w.path, e.path) for e in resets):
            open_question('NR-49', f'die Bedingung des every-when in Zeile {w.line} zählt einen Schlag im Körper eines reset-when')
    return []
```
