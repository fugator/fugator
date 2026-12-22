---
type: rule
id: IFACE-19
title: "Eine Methode nennt den Typparameter"
status: proposed
diagnostic: E-FORM-03
decisions:
  - "[[ADR-0127]]"
---
# IFACE-19 Eine Methode nennt den Typparameter

> Nennt eine Methode im `definterface` den Typparameter weder im Typ eines Parameters noch im Ergebnis, ist das `E-FORM-03` in der Zeile der Methode.

Der Satz aus [[ADR-0127]]; er beantwortet [[NR-132]]. Ohne den Typparameter legt kein Aufruf fest, für welchen Typ er die Instanz nimmt ([[IFACE-11]]). Oft ist es ein Tippfehler, denn auch ein anderer kleingeschriebener Name ist hier ein Typ ([[TYPE-08]]), wie `t` statt `s`:

```fuga finding=E-FORM-03@1
(definterface Wende [s] (wende [(x t)] -> t))
(instance Wende Float (wende [x] x))
(wende 1.0)
```

Der Fehler steht schon ohne Aufruf da, auch bei einer Methode ohne Parameter:

```fuga finding=E-FORM-03@1
(definterface Zaehlen [list] (zaehlen [(a t)] -> Int))
1
```

```fuga finding=E-FORM-03@1
(definterface Grenze [t] (grenze [] -> Float))
1
```

Er steht in der Zeile der Methode, die den Typparameter nicht nennt, und an jeder solchen Methode:

```fuga finding=E-FORM-03@3
(definterface Mischen [t]
  (mische [(a t) (b t)] -> t)
  (anteil [(w Float)] -> Float))
1
```

```fuga finding=E-FORM-03@2,E-FORM-03@3
(definterface Mischen [t]
  (mische [(a q) (b q)] -> q)
  (anteil [(w Float)] -> Float))
1
```

Es zählt der Typ des Parameters, nicht sein Name; hier heißt nur der Parameter `t`:

```fuga finding=E-FORM-03@2
(definterface Mischen [t]
  (anteil [(t Float)] -> Float))
1
```

Nennt der Typ eines Parameters den Typparameter, gilt der Satz nicht, auch tiefer darin:

```fuga clean value=1.0
(definterface Wende [t] (wende [(x t)] -> t))
(instance Wende Float (wende [x] x))
(wende 1.0)
```

```fuga clean value=2
(definterface Zaehlen [t] (zaehlen [(xs (List t))] -> Int))
(instance Zaehlen Float (zaehlen [xs] (count xs)))
(zaehlen [1.0 2.0])
```

Ebenso, wenn nur das Ergebnis ihn nennt:

```fuga clean value=1
(definterface Grenze [t] (grenze [] -> t))
1
```

## Modell

```python
@rule('IFACE-19')
def methods_name_the_parameter(facts):
    """Each method of a definterface names the type parameter of it, in the type of a parameter or in the result."""
    for node in facts.notes.get('interfaces', []):
        _, (param,), methods = interface_parts(node)
        for m, params, result in methods:
            if param.text not in leaf_texts([p.items[1] for p in params] + [result]):
                yield Finding('E-FORM-03', m.line, f'die Methode {m.items[0].text} nennt den Typparameter {param.text} von {node.items[1].text} nicht')


def leaf_texts(nodes):
    """The texts of the leaves of these written types, at any depth."""
    return {n.text for n in nodes if isinstance(n, Atom)} | {x for n in nodes if isinstance(n, Seq) for x in leaf_texts(n.items)}
```
