---
type: rule
id: STORE-13
title: "Der Name eines Stored"
status: decided
decisions:
  - "[[ADR-0074]]"
diagnostic: "E-SPEICHER-02"
---
# STORE-13 Der Name eines Stored

> Hinter `stored` und als erstes Argument von `Save` steht der Name eines `Stored`; sonst meldet der Prüfer `E-SPEICHER-02`.

Aus P7 ([[ADR-0074]], Satz N13):

```fuga finding=E-SPEICHER-02@1
(stored m)
```

```fuga finding=E-SPEICHER-02@2
(let [a 1]
  (Save 3 1)
  a)
```

```fuga clean value=0
(Stored m :type Int :else 0)
(stored m)
```

Ebenso, wo als erstes Argument von `Save` ein Ausdruck steht, auch einer, der den Namen eines `Stored` gibt:

```fuga finding=E-SPEICHER-02@2
(Stored n :type Int :else 0)
(let [v 1] (Save (if true n n) v) v)
```

Fehlt der Name hinter `stored` ganz, ist es kein `(stored x)`, und das Modell hält an wie bei einem Namen zu viel (Kasten `signatures` in [[20-expressions]], [[STORE-01]]):

```fuga clean open=signatures
(Stored n :type Int :else 0)
(stored)
```

## Modell

```python
@rule('STORE-13')
def stored_named(facts):
    names = facts.notes.get('stored-names', [])
    for node in facts.notes.get('stored-reads', []) + facts.notes.get('saves', []):
        if text_of(node.items[1]) not in names:
            yield Finding('E-SPEICHER-02', node.line, f'{text_of(node)} nennt kein Stored')
```
