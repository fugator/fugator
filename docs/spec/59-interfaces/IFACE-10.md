---
type: rule
id: IFACE-10
title: "Der Name einer Methode"
status: decided
decisions:
  - "[[ADR-0063]]"
---
# IFACE-10 Der Name einer Methode

> Für den Namen einer Methode gilt, was für den Namen eines `defop` gilt.

N13 zu P8 ([[ADR-0063]]). Für den Namen eines `defop` gilt: Er beginnt mit einem Kleinbuchstaben und nicht mit `def` ([[DEFOP-12]]), zwei desselben Namens sind `E-NAME-02` ([[DEFOP-11]]), er gilt im ganzen Programm, auch vor seiner Definition ([[DEFOP-07]]), und er verdeckt einen gleichnamigen Namen der Bibliothek ([[DEFOP-08]]). Wie ein Rechenzeichen heißt eine Methode nicht ([[IFACE-33]]). Zwei Methoden `mischen` in zwei Interfaces:

```fuga finding=E-NAME-02@2
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(definterface Mengen [t] (mischen [(a t)] -> t))
```

Eine Methode, die groß heißt, und eine, die mit `def` beginnt:

```fuga finding=E-NAME-04@1
(definterface Mischen [t] (Mische [(a t) (b t)] -> t))
```

```fuga finding=E-NAME-04@1
(definterface Mischen [t] (defmisch [(a t) (b t)] -> t))
```

Wie bei einem `defop` ([[DEFOP-12]]) zählt nur der erste Buchstabe; ein großer danach ist erlaubt, und der Wert ist 2.5:

```fuga clean value=2.5
(definterface Achse [t] (xWert [(a t)] -> t))
(instance Achse Float (xWert [a] a))
(xWert 2.5)
```

Der Name gilt vor seiner Definition; der Wert ist 1.5:

```fuga clean value=1.5
(defop halb [(x Float)] -> Float (mischen x 2.0))
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float (mischen [a b] (/ (+ a b) 2.0)))
(halb 1.0)
```

Eine Methode `count` verdeckt `count` aus [[64-collections]]; der Wert ist 7:

```fuga clean value=7
(definterface Zaehlen [t] (count [(x t)] -> Int))
(instance Zaehlen Float (count [x] 7))
(count 1.5)
```

Bindet ein `let` denselben Namen, verdeckt die Bindung die Methode ([[LET-08]]); der Wert ist 2:

```fuga clean value=2
(definterface Mischen [t] (mischen [(a t) (b t)] -> t))
(instance Mischen Float (mischen [a b] (/ (+ a b) 2.0)))
(let [mischen (fn [a b] (+ a b))]
  (mischen 1 1))
```

## Modell

```python
def methods_of(facts):
    """The methods of the interfaces of the program, as they are written, in the order of the text."""
    return [m for node in facts.notes.get('interfaces', []) for m, params, result in interface_parts(node)[2]]


@rule('IFACE-10')
def method_name(facts):
    """Small letter first and not def… (DEFOP-12); a second method of the same name is E-NAME-02 (DEFOP-11)."""
    methods = methods_of(facts)
    for k, method in enumerate(methods):
        name = method.items[0]
        if not name.text[:1].islower() or name.text.startswith('def'):
            yield Finding('E-NAME-04', method.line, f"Der Name der Methode '{name.text}' beginnt nicht mit einem Kleinbuchstaben oder beginnt mit def")
        if any(o.items[0].text == name.text for o in methods[:k]):
            yield Finding('E-NAME-02', method.line, f"die Methode '{name.text}' ist weiter oben schon definiert")
```
