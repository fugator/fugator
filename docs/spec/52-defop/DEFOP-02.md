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

Der nächste Satz von kern 3 Nr. 1 setzt voraus, dass ein Operator einen anderen aufruft ("oder wenn er einen Operator mit Zustand aufruft"); ob das auch einer sein kann, den ein `defop` definiert, sagt er nicht. Wo der Name eines `defop` gilt, "vor seiner Definition und in anderen Definitionen", nennt [[ADR-0023]] offen ([[NR-34]]). Das Modell hält deshalb an, wo der Körper eines `defop` den Namen eines anderen benutzt, auch wenn der andere davor steht:

```fuga clean open=NR-34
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

Ein Körper aus mehreren Ausdrücken ist eine Folge ([[LET-05]]); Wirkungen kennt das Modell nicht (Kasten `effects` in [[30-names]]):

```fuga clean open=effects
(defop f [(x Int)] -> Int x x)
(f 1)
```

Wo der Name eines `defop` noch eine andere Bedeutung hat, fragt [[NR-36]]; ruft der Körper den eigenen Namen auf, hält das Modell beim Kasten `recursion` an ([[52-defop]]).

## Modell

Jeder `defop` auf oberster Ebene gibt seinem Namen einen Wert, bevor der Tick rechnet ([[TICK-01]]): einen Operator. Er kennt die Operatoren auf oberster Ebene, nicht den Ort seines Aufrufs. Wo er rechnet, sagt [[DEFOP-03]].

```python
KINDS = {'Int': int, 'Float': float, 'Bool': bool}


def of_kind(value, typ):
    """Has the value this type? The model knows the values of Int, Float and Bool only."""
    if not (is_name(typ) and typ.text in KINDS):
        not_modelled('signatures', f'Typ {text_of(typ)}')
    return type(value) is KINDS[typ.text]


@dataclass
class Operator:
    node: object          # the defop as it is written
    env: object           # the operators on the top level

    def __call__(self, args, run, call):
        inst = instance(self.node, call)
        name, params, result, body = defop_parts(inst)
        for p, a in zip(params, args):                  # the number of arguments the checker has seen (operator_names)
            if not of_kind(a, p.items[1]):
                not_modelled('signatures', f'{name.text} bekommt {show_value(a)} statt {text_of(p.items[1])}')
        if len(body) > 1:
            not_modelled('effects', f'defop {name.text} in Zeile {self.node.line} mit {len(body)} Ausdrücken im Körper')
        value = evaluate(body[0], parameters(inst, args, self.env, run), run)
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

Wo der Prüfer am Namen eines `defop` anhält: wo der Name noch eine andere Bedeutung hat, auch wo er großgeschrieben ist oder mit `def` beginnt ([[NR-36]]), wo er vor seiner Definition oder im Körper eines anderen `defop` steht ([[NR-34]]), wo der Körper ihn selbst benutzt (`recursion`), wo er nicht am Kopf eines Aufrufs steht (`function-values`), wo ein Aufruf zu viele oder zu wenige Argumente hat und wo niemand ihn aufruft (`signatures`).

Welche Namen ohne Bindung gelten, braucht der Prüfer für ein `let` nicht mehr, seit eine Bindung im ganzen `let` verdeckt, was der Name ohne sie meint ([[LET-08]]). Für den Namen eines `defop` führt diese Regel sie selbst: die eingebauten Namen, die kern 1.3 und kern 2 Nr. 4 nennen, die Namen der Bibliothek aus kern 4.4 Nr. 6, die Operatoren, die Namen der Formen ([[30-names]]) und was das Modell als Form kennt.

```python
KERN_NAMES = {              # kern 1.3 and its Nachtrag, and kern 2 Nr. 4, by name; the program names the Controls and declares Stored (kern 4.2 Nr. 3)
    'fold', 'iterate', 'iterate-until', 'iterate-all', 'filter', 'merge', 'append', 'range', 'bounded',
    'neighbours', 'pool', 'with',
    'sum', 'mean', 'count', 'any', 'all', 'min-of', 'max-of',
    'generate', 'texel', 'sample', 'select', 'readback', 'draw', 'mips',
    'entered?', 'stored', 'delay', 'history',
    'now', 'tick-dt', 'tick-rate',
    'event-id', 'new-id', 'id-of', 'random', 'hash',
    'send', 'output', 'Save',
    'rel',
    'Ok', 'Err', 'Some', 'None',
}
LIBRARY_NAMES = {           # the names of the library that kern 4.4 Nr. 6 lists; the operators of chapter 20 belong to it too
    'first?', 'age', 'rising', 'falling', 'changed?', 'became?', 'time-true', 'added', 'removed',
}


@rule('DEFOP-02')
def operator_names(facts):
    """Where the model stops at a name a defop defines."""
    held = KERN_NAMES | LIBRARY_NAMES | set(OPERATORS) | set(FORM_NAMES) | set(FORMS) | set(SCANNERS) | set(DEFINITIONS)
    defops = facts.notes.get('defops', [])
    for node, b in defops:
        if (b.name in held or b.name[:1].isupper() or b.name.startswith('def')     # kern 1.4
                or any(o.name == b.name for o in facts.bindings if o is not b)):
            open_question('NR-36', f'{b.name} aus Zeile {b.line} hat noch eine andere Bedeutung')
    heads = {id(use) for use in facts.notes.get('called', [])}
    for use in facts.uses:
        for node, b in defops:
            if use.binding is not b:
                continue
            if use.path[0] == b.place[0]:
                not_modelled('recursion', f'der Körper von {b.name} aus Zeile {b.line} benutzt {b.name}')
            if use.path[0] < b.place[0]:
                open_question('NR-34', f'{b.name} in Zeile {use.line} steht vor seiner Definition in Zeile {b.line}')
            if is_call(facts.top[use.path[0]]) and facts.top[use.path[0]].items[0].text == 'defop':
                open_question('NR-34', f'{b.name} in Zeile {use.line} steht im Körper eines anderen defop')
            if id(use) not in heads:
                not_modelled('function-values', f'{b.name} in Zeile {use.line} steht nicht am Kopf eines Aufrufs')
    for call, defop in operator_calls(facts):
        if len(call.items[1:]) != len(defop_parts(defop)[1]):
            not_modelled('signatures', f'{text_of(call)} in Zeile {call.line} passt nicht zu den Parametern')
    for node, b in defops:
        if not any(use.binding is b for use in facts.uses):
            not_modelled('signatures', f'niemand ruft {b.name} aus Zeile {b.line} auf; den Körper rechnet das Modell nie')
    return []
```
