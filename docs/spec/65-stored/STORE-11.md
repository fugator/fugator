---
type: rule
id: STORE-11
title: "Andere und doppelte Angaben"
status: decided
decisions:
  - "[[ADR-0074]]"
diagnostic: "E-FORM-03"
---
# STORE-11 Andere und doppelte Angaben

> Eine andere Angabe als `:type`, `:else`, `:file` und `:was` und eine Angabe zum zweiten Mal meldet der Prüfer mit `E-FORM-03`.

Aus P5 ([[ADR-0074]], Satz N11), wie am Kopf einer Island ([[ISLAND-14]]) und an einem `defop` ([[DEFOP-21]]):

```fuga finding=E-FORM-03@1
(Stored n :type Int :else 0 :const true)
0
```

```fuga finding=E-FORM-03@1
(Stored n :type Int :type Int :else 0)
0
```

Einen `Stored` mit einer solchen Angabe liest der Prüfer nicht weiter, wie ein Loch ([[FIND-12]]). Auch dass `"a"` keine Zahl ist, meldet er erst, wenn `:const` weg ist ([[STORE-14]]):

```fuga finding=E-FORM-03@1
(Stored n :type Int :else "a" :const true)
0
```

```fuga clean value=0
(Stored n :type Int :else 0 :file "n.fuga" :was [m])
(stored n)
```

## Modell

```python
def wrong_option(node):
    pairs = read_parts(node, 1)[1]
    word = twice(pairs) or next((k.text for k, v in pairs if k.text not in STORED_WORDS), None)
    return word and f'{word} am Stored {stored_name(node)}'


STORED_FAULTS.append(wrong_option)


@rule('STORE-11')
def stored_options(facts):
    for node in facts.notes.get('stored-written', []):
        if wrong_option(node):
            yield Finding('E-FORM-03', node.line, wrong_option(node))
```
