---
type: rule
id: FAIL-33
title: "`first!`, `last!` und `get!`"
status: decided
decisions:
  - "[[ADR-0125]]"
---
# FAIL-33 `first!`, `last!` und `get!`

> `(first! xs)`, `(last! xs)` und `(get! m k)` sind der Wert `x`, wo `first`, `last` und `get` `(Some x)` geben, und scheitern, wo sie `(None)` geben.

Satz S9c zu P9 ([[ADR-0125]]). `last!` steht in `27-bloom`; `at!` hat [[DATA-30]]:

```fuga clean value=[1|3]
[(first! [1 2 3]) (last! [1 2 3])]
```

```fuga clean value=[0|0]
[(try (first! (list Int)) :else 0) (try (last! (list Int)) :else 0)]
```

```fuga clean value=[1|0]
[(get! {"a" 1} "a") (try (get! {"a" 1} "b") :else 0)]
```

```fuga clean value=_
(last! (list Int))
```

## Modell

```python
def or_fails(head):
    """The name with ! of a name of the library that gives an Option: what stands in (Some x), and (None) fails."""
    plain_head = head[:-1]
    sig = LIST_CALLS[plain_head]
    data_signature(head, sig.positional, sig.result.args[0])
    LIBRARY_MODULES['core'].add(head)
    LIBRARY_NAMES.append(head)

    @form(head)
    def eval_or_fail(node, env, run):
        found = FORMS[plain_head](node, env, run)
        if found.name == 'None':
            failed(head)
        return found.payload[0]


for head in ('first!', 'last!', 'get!'):
    or_fails(head)
```
