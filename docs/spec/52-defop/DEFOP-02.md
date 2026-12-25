---
type: rule
id: DEFOP-02
title: "Ein Operator"
status: decided
source: "kern 3 Nr. 1 (W3, E2)"
---
# DEFOP-02 Ein Operator

> Es gibt eine Definitionsform für Operatoren, `defop`.

Ein `defop` definiert einen Operator: Sein Name steht am Kopf eines Aufrufs, wie der Name jedes anderen Operators. Der Aufruf rechnet den Körper; die Parameter haben dabei die Werte der Argumente, in ihrer Reihenfolge, und der Wert des Körpers ist das Ergebnis.

```fuga clean value=21
(defop mischen [(a Int) (b Int)] -> Int
  (+ (* a 2) b))
(mischen 10 1)
```

Ein Aufruf ist ein Ausdruck wie jeder andere und darf überall stehen, wo einer steht:

```fuga clean value=25
(defop quadrat [(x Int)] -> Int (* x x))
(let [y 5]
  (quadrat y))
```

Der nächste Satz von kern 3 Nr. 1 setzt voraus, dass ein Operator einen anderen aufruft ("oder wenn er einen Operator mit Zustand aufruft"). Das kann auch einer sein, den ein `defop` definiert, denn dessen Name gilt im ganzen Programm, auch im Körper eines anderen `defop` ([[DEFOP-07]]):

```fuga clean value=2
(defop eins [] -> Int 1)
(defop zwei [] -> Int (+ (eins) (eins)))
(zwei)
```

Der Körper sieht die Parameter und die Operatoren auf oberster Ebene, nicht die Namen um den Aufruf. Hier ist `y` im Körper kein Name, den das Programm bindet; das Modell kennt ihn nicht (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(defop f [] -> Int y)
(let [y 1]
  (f))
```

Als Argument kommt derselbe Wert an:

```fuga clean value=1
(defop f [(y Int)] -> Int y)
(let [y 1]
  (f y))
```

Hat ein Argument oder das Ergebnis einen anderen Typ, als die Signatur sagt, ist das `E-TYP-09` ([[54-types]]):

```fuga finding=E-TYP-09@2
(defop f [(x Int)] -> Int x)
(f true)
```

Auch wo der Körper das Argument nicht braucht:

```fuga finding=E-TYP-09@2
(defop f [(x Int)] -> Int 1)
(f true)
```

```fuga finding=E-TYP-09@1
(defop f [(x Int)] -> Bool x)
(f 1)
```

Ein Typ der Bibliothek wie `Vec2` ([[LIB-30]]) ist ein Typ wie jeder andere, und `1` ist kein `Vec2`:

```fuga finding=E-TYP-09@2
(defop f [(x Vec2)] -> Vec2 x)
(f 1)
```

```fuga clean value=1.5
(defop halb [(x Float)] -> Float x)
(halb 1.5)
```

Die Zahl der Argumente steht an der Definition fest (kern 10.2 Nr. 1 und 4). Stimmt sie nicht, ist das `E-AUFRUF-01` ([[DEFOP-34]]), auch wo der Aufruf nie läuft:

```fuga finding=E-AUFRUF-01@2
(defop f [(x Int)] -> Int x)
(f 1 2)
```

```fuga finding=E-AUFRUF-01@2
(defop f [(x Int)] -> Int x)
(if true 1 (f))
```

Ruft niemand einen `defop` auf, rechnet das Modell seinen Körper nie. Den Fehler darin, hier `(not x)` mit einem `Int`, meldet der Prüfer trotzdem, denn er liest die Typen am Text:

```fuga finding=E-TYP-09@1
(defop f [(x Int)] -> Bool (not x))
1
```

Der bloße Name eines Operators, anders als am Kopf eines Aufrufs, ist ein Funktionswert (kern 3 Nr. 4); er ruft den Operator an seinem eigenen Ort auf ([[FN-16]], „Der bloße Name als Funktionswert“ in [[52-defop]]):

```fuga clean value=1
(defop f [(x Int)] -> Int x)
(let [g f]
  (g 1))
```

Ein Körper aus mehreren Ausdrücken ist eine Folge ([[LET-05]]), und vor dem letzten steht nur, was den Typ `Unit` hat ([[LET-12]]). Den Typ eines Parameters nennt der `defop`: `x` ist ein `Int`, vor dem letzten Ausdruck ein Fehler in Zeile 1:

```fuga finding=E-TYP-08@1
(defop f [(x Int)] -> Int x x)
(f 1)
```

```fuga clean value=1
(defop f [(x Int)] -> Int (nothing) x)
(f 1)
```

Was gilt, wo der Name eines `defop` noch eine andere Bedeutung hat, sagen [[LET-10]], [[DEFOP-08]], [[DEFOP-09]], [[DEFOP-11]] und [[DEFOP-13]]. Ruft ein `defop` sich selbst auf, auch über einen anderen, ist er rekursiv; was dann gilt, sagen [[PURE-25]] bis [[PURE-32]] in [[53-purity]].

## Modell

Jeder `defop` auf oberster Ebene gibt seinem Namen einen Wert, bevor der Tick rechnet ([[TICK-01]]): einen Operator. Er kennt die Operatoren auf oberster Ebene, nicht den Ort seines Aufrufs. Wo er rechnet, sagt [[DEFOP-03]]. Gerechnet wird der Körper nach den Angaben ([[52-defop]]); bevor eine Instanz rechnet, fragt der Operator die späteren Kapitel, in welchem Lauf sie das tut (`CALLING` in [[52-defop]]): [[53-purity]] zählt dort die Tiefe der Rekursion. Ein Parameter `_` braucht keinen Wert (`unread`, [[DEFOP-36]]).

```python
@dataclass
class Operator:
    node: object          # the defop as it is written
    env: object           # the operators on the top level

    @property
    def unread(self):
        """The places of the arguments it needs no value of: those of its parameters _ (DEFOP-36)."""
        return [k for k, p in enumerate(param_parts(defop_parts(self.node)[1])[0]) if is_blank(p.items[0])]

    def __call__(self, args, run, call):
        inst = instance(self.node, call)
        name, params, result, written = defop_parts(inst)
        for before in CALLING:
            run = before(inst, self.env, run)
        return evaluate_body(split_options(written)[1], parameters(inst, arguments(inst, args, self.env, run), self.env, run), run)


def arguments(inst, args, env, run):
    """The value of each parameter in the order of the parameters: the positional ones first (K1 Regel 2), then each
    named one from its keyword, or its default where the call does not name it (N6)."""
    positional, named = param_parts(defop_parts(inst)[1])
    given = dict(zip(args[len(positional)::2], args[len(positional) + 1::2]))
    values = dict(zip([p.items[0].text for p in positional], args))
    for word, p in named:
        values[p.items[0].text] = given[Keyword(word.text)] if Keyword(word.text) in given else evaluate(p.items[3], Env(dict(env.values), dict(env.places)), run)
    return values


def define_operators(trees, env):
    for tree in trees:
        if is_call(tree) and tree.items[0].text == 'defop' and defop_parts(tree) is not None:
            env.values[tree.items[1].text] = Operator(tree, env)
            env.places[tree.items[1].text] = tree.path


DEFINED.append(define_operators)
```
