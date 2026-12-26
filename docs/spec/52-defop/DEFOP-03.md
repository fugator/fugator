---
type: rule
id: DEFOP-03
title: "Die Aufruf-Instanz"
status: decided
decisions:
  - "[[ADR-0080]]"
---
# DEFOP-03 Die Aufruf-Instanz

> Der Kontext eines Parameters ist die Aufruf-Instanz.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Parameter, die Aufruf-Instanz;“, mit der Quelle kern 4.1 Nr. 2 (E5). Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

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

Eine Instanz mit Zustand hat keinen Platz in einem `fn` und im Startwert eines `prev`: Ein `fn` definiert keinen Zustand, und ein Startwert darf keinen Operator mit Zustand aufrufen. Ob ein Operator Zustand hat, leitet der Prüfer ab ([[DEFOP-19]]), und er meldet den Aufruf ([[FN-13]], [[PREV-09]]), auch durch einen anderen Operator hindurch:

```fuga finding=E-REIN-01@3
(defop zaehler [] -> Int
  (let [n (+ (prev n 0) 1)] n))
(let [f (fn [] (zaehler))]
  (f))
```

```fuga finding=E-REIN-05@3
(defop zaehler [] -> Int
  (let [n (+ (prev n 0) 1)] n))
(let [a (prev a (zaehler))]
  a)
```

```fuga finding=E-REIN-01@4
(defop zaehler [] -> Int
  (let [n (+ (prev n 0) 1)] n))
(defop weiter [] -> Int (+ (zaehler) 1))
(let [f (fn [] (weiter))]
  (f))
```

Ohne Zustand rechnet das Modell die Instanz auch dort:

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

Ebenso, wenn das `(entered?)` im Körper des `defop` in einem Startwert steht und der Aufruf im Körper eines `every-when` ([[ENTER-11]]):

```fuga clean value=true,false,false
(defop frisch [] -> Bool
  (let [e false]
    (prev e (entered?))))
(every-when true (frisch))
```

Ein Aufruf im Körper seiner eigenen Instanz rechnet an deren Ort ([[PURE-29]]):

```pycon
>>> definition, call = read('(defop tief [(n Int)] -> Int (tief (- n 1)))\n(tief 3)')
>>> first = instance(definition, call)
>>> instance(definition, first.items[-1]).path == first.path
True
```

## Modell

Die Instanz ist der `defop`, an den Ort seines Aufrufs gelegt ([[20-expressions]], `AT`). Jede Zelle in ihrem Körper liegt deshalb in ihr, die eines Parameters an ihrem Ort. Nur ein Aufruf im Körper einer Instanz desselben `defop` rechnet am Ort dieser Instanz weiter: Er ist Rekursion und hält nichts ([[PURE-29]]), und tausend ineinander lägen sonst an einem Ort aus tausend Teilen. Den Weg dorthin vergisst sie darum nicht: Der Schritt in sie kennt ihren Aufruf (`Again` in [[20-expressions]]), denn nach dem Weg fragen die Aufrufstelle ([[RAND-02]]) und der Typ, der dort für eine Typvariable steht ([[IFACE-11]]).

```python
def instance(definition, call):
    """The defop as it computes at one call: the same tree, placed under the call. A call in the body of an instance of the
    same defop is recursion and holds nothing (PURE-29), so it computes at the place of that instance: a way of 1000 calls
    would be copied 1000 times (PURE-30). The step into it keeps the call, for the way to it is longer than its place."""
    own, way, step = (AT,) + definition.path, call.path, AT
    outer = next((way[:i] for i in range(len(way)) if way[i:i + len(own)] == own), way)
    if outer != way:
        step = Again(AT)
        step.call = way
    return placed(definition, outer + (step,) + definition.path)


def parameters(inst, args, env, run):
    """What the body of an instance sees: the operators on the top level and the parameters, whose context is the instance."""
    inner = Env(dict(env.values), dict(env.places))
    for name, a in args.items():
        inner.places[name] = inst.path
        inner.values[name] = kept_in((inst.path, name), a, run)
    return inner
```
