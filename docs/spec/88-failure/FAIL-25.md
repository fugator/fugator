---
type: rule
id: FAIL-25
title: "Falsch geschriebenes `catch` und `try`"
status: decided
diagnostic: E-FORM-03
decisions:
  - "[[ADR-0125]]"
implementation: "`scan_catch` und `scan_try`, unten; den Befund gibt [[FORM-01]]"
---
# FAIL-25 Falsch geschriebenes `catch` und `try`

> Ein `catch` ohne genau einen Ausdruck und ein `try` ohne genau einen Ausdruck und danach entweder `:else` oder `:hold` mit ihrem Ausdruck sind `E-FORM-03`.

Satz S8e zu P8 ([[ADR-0125]]):

```fuga finding=E-FORM-03@1
(try 1)
```

```fuga finding=E-FORM-03@1
(try 1 :else 2 :hold 3)
```

```fuga finding=E-FORM-03@1
(try 1 :oder 2)
```

```fuga finding=E-FORM-03@1
(catch)
```

```fuga finding=E-FORM-03@1
(catch 1 2)
```

Richtig geschrieben hat jedes genau einen Ausdruck:

```fuga clean value=0
(match (catch (try (at! [1 2] 5) :else 0)) ((Ok v) v) ((Err _) 1))
```

Was darin steht, prüft `check` trotzdem ([[FIND-12]]):

```fuga finding=E-FORM-03@1,E-TYP-09@1
(try (if 1 2 3))
```

```fuga finding=E-FORM-03@1,E-TYP-09@2,E-TYP-09@3
(catch
  (if 1 2 3)
  (if 1 2 3))
```

## Modell

```python
@scanner('catch')
def scan_catch(node, scope, owner, facts):
    if len(node.items) != 2:
        facts.malformed.append((node.line, 'catch ist nicht als (catch ausdruck) geschrieben'))
        return apart(node, node.items[1:], scope, owner, facts)
    facts.note('catches', node)
    scan(node.items[1], scope, owner, facts)


@scanner('try')
def scan_try(node, scope, owner, facts):
    if attempted(node) is None:
        facts.malformed.append((node.line, 'try ist nicht als (try ausdruck :else ersatz) oder (try ausdruck :hold start) geschrieben'))
        return apart(node, node.items[1:], scope, owner, facts)
    for item in node.items[1:]:
        scan(item, scope, owner, facts)
```
