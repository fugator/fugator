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

## Modell

```python
@rule('STORE-13')
def stored_named(facts):
    names = facts.notes.get('stored-names', [])
    for node in facts.notes.get('stored-reads', []) + facts.notes.get('saves', []):
        if text_of(node.items[1]) not in names:
            yield Finding('E-SPEICHER-02', node.line, f'{node.items[0].text} nennt {text_of(node.items[1])}, kein Stored')
```
