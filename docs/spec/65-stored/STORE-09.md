---
type: rule
id: STORE-09
title: ":type und :else"
status: decided
decisions:
  - "[[ADR-0074]]"
diagnostic: "E-FORM-03"
---
# STORE-09 :type und :else

> An jedem `Stored` stehen `:type` und `:else`; fehlt eines, meldet der Prüfer `E-FORM-03`.

Aus P1 ([[ADR-0074]], Satz N9), wie eine Island ohne `:tick` ([[ISLAND-14]]):

```fuga finding=E-FORM-03@1
(Stored n :type Int)
0
```

```fuga finding=E-FORM-03@1
(Stored n :else 0)
0
```

```fuga clean value=0
(Stored n :type Int :else 0)
(stored n)
```

## Modell

```python
def missing_option(node):
    missing = [w for w in (':type', ':else') if option(read_parts(node, 1)[1], w) is None]
    return f'dem Stored {stored_name(node)} fehlt ' + ' und '.join(missing) if missing else None


STORED_FAULTS.append(missing_option)


@rule('STORE-09')
def stored_complete(facts):
    for node in facts.notes.get('stored-written', []):
        if missing_option(node):
            yield Finding('E-FORM-03', node.line, missing_option(node))
```
