---
type: rule
id: FAIL-25
title: "Falsch geschriebenes `catch` und `try`"
status: decided
diagnostic: E-FORM-03
decisions:
  - "[[ADR-0125]]"
---
# FAIL-25 Falsch geschriebenes `catch` und `try`

> Ein `catch` ohne genau einen Ausdruck und ein `try` ohne genau einen Ausdruck und danach entweder `:else` oder `:hold` mit ihrem Ausdruck sind `E-FORM-03`.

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
