---
type: rule
id: IFACE-18
title: "Jeder Parameter einer Methode einmal"
status: decided
diagnostic: E-NAME-02
decisions:
  - "[[ADR-0100]]"
---
# IFACE-18 Jeder Parameter einer Methode einmal

> Zwei Parameter desselben Namens in einer Methode eines Interfaces oder einer Instanz sind `E-NAME-02` am zweiten.

Der Satz S8 aus [[ADR-0100]], ein Punkt des Pakets ohne Frage und ohne Karte. Eine Methode hat Parameter wie ein `defop` oder ein `fn`, und für beide gilt schon `E-NAME-02` ([[DEFOP-10]], [[FN-07]]); [[IFACE-10]] spricht nur vom Namen der Methode. Im Interface und in der Instanz:

```fuga finding=E-NAME-02@1
(definterface Mischen [t] (mische [(a t) (a t)] -> t))
1
```

```fuga finding=E-NAME-02@2
(definterface Mischen [t] (mische [(a t) (b t)] -> t))
(instance Mischen Int (mische [a a] a))
(mische 1 2)
```

Der Befund steht am zweiten Parameter, hier in Zeile 3:

```fuga finding=E-NAME-02@3
(definterface Mischen [t] (mische [(a t) (b t)] -> t))
(instance Mischen Int
  (mische [a a] a))
(mische 1 2)
```

Mit verschiedenen Namen ist der Wert 1:

```fuga clean value=1
(definterface Mischen [t] (mische [(a t) (b t)] -> t))
(instance Mischen Int (mische [a b] a))
(mische 1 2)
```

## Modell

```python
@rule('IFACE-18')
def method_parameters_once(facts):
    """No name stands twice among the parameters of one method, in a definterface or in an instance."""
    methods = [(m, [p.items[0] for p in params]) for node in facts.notes.get('interfaces', [])
               for m, params, result in interface_parts(node)[2]]
    methods += [(m, [p for p in params if is_name(p)]) for node in facts.notes.get('instance-forms', [])
                for m, params, body in instance_parts(node)[2]]
    for m, names in methods:
        for i, n in enumerate(names):
            if any(q.text == n.text for q in names[:i]):
                yield Finding('E-NAME-02', n.line, f"Parameter '{n.text}' steht in der Methode {m.items[0].text} zweimal")
```
