---
type: rule
id: DATA-14
title: "Die Folge der Einträge"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "`MapValue` in [[56-records]] hält die Einträge in dieser Folge; `eval_map` ([[DATA-09]]) und `eval_group_by` ([[DATA-15]]) bauen sie so"
---
# DATA-14 Die Folge der Einträge

> Die Einträge einer Map stehen in der Folge, in der ihre Schlüssel zuerst vorkamen.

Satz N35, die Antwort A auf Karte 3 ([[ADR-0112]]).

```fuga clean value=["foyer"|"bar"|"hof"]
(keys (group-by ["foyer" "bar" "foyer" "hof"] (fn [z] z)))
```

```fuga clean value=["b"|"a"]
(keys {"b" 1 "a" 2 "b" 3})
```
