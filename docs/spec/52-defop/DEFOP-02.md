---
type: rule
id: DEFOP-02
title: "Ein Operator"
status: proposed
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

Typen prüft das Modell nur, wo es ihre Werte kennt: `Int`, `Float` und `Bool`. Hat ein Argument oder das Ergebnis eine andere Art als sein Typ, ist das ein Fehler, den das Modell nicht meldet; das Programm ist nicht bestimmt (Kasten `signatures` in [[20-expressions]]). Ebenso bei einem Typ, den das Modell nicht kennt:

```fuga clean open=signatures
(defop f [(x Int)] -> Int x)
(f true)
```

Auch wo der Körper das Argument nicht braucht:

```fuga clean open=signatures
(defop f [(x Int)] -> Int 1)
(f true)
```

```fuga clean open=signatures
(defop f [(x Int)] -> Bool x)
(f 1)
```

```fuga clean open=signatures
(defop f [(x Vec2)] -> Vec2 x)
(f 1)
```

```fuga clean value=1.5
(defop halb [(x Float)] -> Float x)
(halb 1.5)
```

Die Zahl der Argumente steht an der Definition fest (kern 10.2 Nr. 1 und 4). Stimmt sie nicht, hält das Modell an, auch wo der Aufruf nie läuft:

```fuga clean open=signatures
(defop f [(x Int)] -> Int x)
(f 1 2)
```

```fuga clean open=signatures
(defop f [(x Int)] -> Int x)
(if true 1 (f))
```

Ruft niemand einen `defop` auf, rechnet das Modell seinen Körper nie; ein Fehler darin bliebe unbemerkt, hier `(not x)` mit einem `Int`. Das Modell hält an:

```fuga clean open=signatures
(defop f [(x Int)] -> Bool (not x))
1
```

Der bloße Name eines Operators, anders als am Kopf eines Aufrufs, ist ein Funktionswert (kern 3 Nr. 4); das Modell hält dort an (Kasten `function-values` in [[50-fn]]):

```fuga clean open=function-values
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

Jeder `defop` auf oberster Ebene gibt seinem Namen einen Wert, bevor der Tick rechnet ([[TICK-01]]): einen Operator. Er kennt die Operatoren auf oberster Ebene, nicht den Ort seines Aufrufs. Wo er rechnet, sagt [[DEFOP-03]]. Gerechnet wird der Körper nach den Angaben ([[52-defop]]); bevor eine Instanz rechnet, fragt der Operator die späteren Kapitel, ob das Modell anhalten muss (`CALLING` in [[52-defop]]): [[53-purity]] zählt dort die Tiefe der Rekursion.

```python
KINDS = {'Int': int, 'Float': float, 'Bool': bool, 'Unit': Unit}


def of_kind(value, typ):
    """Has the value this type? The model knows the values of Int, Float, Bool and Unit only."""
    if not (is_name(typ) and typ.text in KINDS):
        not_modelled('signatures', f'Typ {text_of(typ)}')
    return type(value) is KINDS[typ.text]


@dataclass
class Operator:
    node: object          # the defop as it is written
    env: object           # the operators on the top level

    def __call__(self, args, run, call):
        inst = instance(self.node, call)
        name, params, result, written = defop_parts(inst)
        body = split_options(written)[1]
        for before in CALLING:
            before(inst, self.env)
        for p, a in zip(params, args):                  # the number of arguments the checker has seen (operator_names)
            if not of_kind(a, p.items[1]):
                not_modelled('signatures', f'{name.text} bekommt {show_value(a)} statt {text_of(p.items[1])}')
        value = evaluate_body(body, parameters(inst, args, self.env, run), run)
        if not of_kind(value, result):
            not_modelled('signatures', f'{name.text} gibt {show_value(value)} statt {text_of(result)}')
        return value


def define_operators(trees, env):
    for tree in trees:
        if is_call(tree) and tree.items[0].text == 'defop' and defop_parts(tree) is not None:
            env.values[tree.items[1].text] = Operator(tree, env)
            env.places[tree.items[1].text] = tree.path


DEFINED.append(define_operators)
```

Wo der Prüfer am Namen eines `defop` anhält: wo er nicht am Kopf eines Aufrufs steht (`function-values`), wo ein Aufruf zu viele oder zu wenige Argumente hat und wo niemand den `defop` aufruft (`signatures`). Gefragt wird dabei nach dem Namen: Heißen zwei `defop` gleich, ist das ein Fehler ([[DEFOP-11]]), und welchen der beiden ein Aufruf meint, ändert an dem Urteil nichts.

```python
@rule('DEFOP-02')
def operator_names(facts):
    """Where the model stops at a name a defop defines."""
    defops = facts.notes.get('defops', [])
    heads = {id(use) for use in facts.notes.get('called', [])}
    for use in facts.uses:
        for node, b in defops:
            if use.binding is b and id(use) not in heads:
                not_modelled('function-values', f'{b.name} in Zeile {use.line} steht nicht am Kopf eines Aufrufs')
    for call, defop in operator_calls(facts):
        if len(call.items[1:]) != len(defop_parts(defop)[1]):
            not_modelled('signatures', f'{text_of(call)} in Zeile {call.line} passt nicht zu den Parametern')
    for node, b in defops:
        if not any(use.binding is o for use in facts.uses for _, o in defops if o.name == b.name):
            not_modelled('signatures', f'niemand ruft {b.name} aus Zeile {b.line} auf; den Körper rechnet das Modell nie')
    return []
```
