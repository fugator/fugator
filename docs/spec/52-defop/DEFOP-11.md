---
type: rule
id: DEFOP-11
title: "Jeder Name einmal definiert"
status: decided
decisions:
  - "[[ADR-0040]]"
diagnostic: E-NAME-02
---
# DEFOP-11 Jeder Name einmal definiert

> Zwei `defop` mit demselben Namen meldet der Prüfer mit `E-NAME-02` an der zweiten Definition.

So wie ein Name im `let` nur einmal gebunden wird ([[LET-02]]). Haben die beiden verschiedene Signaturen, verbietet es auch kern 10.2 Nr. 4: "Ein Name hat eine Signatur".

```fuga finding=E-NAME-02@2
(defop f [] -> Int 1)
(defop f [] -> Int 2)
(f)
```

```fuga finding=E-NAME-02@2
(defop f [] -> Int 1)
(defop f [(x Int)] -> Int x)
(f)
```

Die zweite Definition ist die zweite im Text, auch wo der Aufruf darüber steht ([[DEFOP-07]]); bei drei bekommt jede spätere einen Befund:

```fuga finding=E-NAME-02@3,E-NAME-02@4
(f)
(defop f [] -> Int 1)
(defop f [] -> Int 2)
(defop f [] -> Int 3)
```

Mit zwei Namen hat das Programm keinen Befund:

```fuga clean value=3
(defop f [] -> Int 1)
(defop g [] -> Int 2)
(+ (f) (g))
```

Eine Bindung und ein Parameter mit dem Namen eines `defop` sind keine zweite Definition; sie verdecken ihn ([[DEFOP-09]], [[DEFOP-13]]). Von einem eigenen Rechenzeichen gibt es je Typen eines ([[SIGN-02]], [[SIGN-03]]).

## Modell

```python
@rule('DEFOP-11')
def defined_twice(facts):
    """No two defops on the top level define the same name."""
    defops = [(node, b) for node, b in facts.notes.get('defops', [])
              if not is_blank(node.items[1]) and not is_sign(b.name)]    # a defop named _ defines no name (DEFOP-37), nor does an own sign (SIGN-02)
    for i, (node, b) in enumerate(defops):
        if any(o.name == b.name for _, o in defops[:i]):
            yield Finding('E-NAME-02', node.line, f"defop '{b.name}' ist weiter oben schon definiert")
```
