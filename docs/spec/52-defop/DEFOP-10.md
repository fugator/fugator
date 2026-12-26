---
type: rule
id: DEFOP-10
title: "Jeder Parameter einmal"
status: decided
decisions:
  - "[[ADR-0040]]"
diagnostic: E-NAME-02
---
# DEFOP-10 Jeder Parameter einmal

> Zwei Parameter eines `defop` mit demselben Namen meldet der Prüfer mit `E-NAME-02`, wie einen doppelten Namen im `let`.

Für das `let` sagt [[LET-02]]: „Jeder Name wird in einem `let` genau einmal gebunden.“ Für den `fn` sagt dasselbe [[FN-07]].

```fuga finding=E-NAME-02@1
(defop f [(x Int) (x Int)] -> Int x)
(f 1 2)
```

Der Befund steht an der Zeile des späteren Parameters, wie bei [[LET-02]] an der Zeile der späteren Bindung:

```fuga finding=E-NAME-02@2
(defop f [(x Int)
          (x Int)] -> Int x)
(f 1 2)
```

Bei drei gleichen Namen bekommt jeder spätere einen eigenen Befund, auch wo die Typen verschieden sind:

```fuga finding=E-NAME-02@1,E-NAME-02@1
(defop f [(x Int) (x Bool) (x Int)] -> Int 1)
(f 1 true 2)
```

Mit zwei Namen hat das Programm keinen Befund:

```fuga clean value=1
(defop f [(x Int) (y Int)] -> Int x)
(f 1 2)
```

Ein Parameter darf heißen wie der `defop` selbst ([[DEFOP-13]]); das sind nicht zwei Parameter:

```fuga clean value=1
(defop f [(f Int)] -> Int f)
(f 1)
```

## Modell

```python
@rule('DEFOP-10')
def defop_params_twice(facts):
    """No name stands twice among the parameters of one defop."""
    for node, b in facts.notes.get('defops', []):
        names = [p.items[0] for p in defop_parts(node)[1] if not is_keyword(p)]
        for i, n in enumerate(names):
            if not is_blank(n) and any(as_code(m) == as_code(n) for m in names[:i]):    # _ is no name (READ-08)
                yield Finding('E-NAME-02', n.line, f"Parameter '{n.text}' steht im selben defop zweimal")
```
