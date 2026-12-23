---
type: rule
id: DATA-16
title: "Eine Map ist keine Sammlung"
status: decided
decisions:
  - "[[ADR-0112]]"
diagnostic: E-TYP-07
implementation: "`element_of` und `expect` in [[54-types]]"
---
# DATA-16 Eine Map ist keine Sammlung

> Eine Map, wo eine Sammlung erwartet wird, ist `E-TYP-07`, mit dem Vorschlag `(entries m)`.

Satz N37 zu W1 ([[ADR-0112]]). Die Tabelle in `kern.md` 5.1, auf die [[COLL-01]] zeigt, führt Maps unter den Sammlungen; der Satz verengt sie.

```fuga finding=E-TYP-07@1
(for-each [e {"a" 1}] 0)
```

```fuga finding=E-TYP-07@1
(count {"a" 1 "b" 2})
```

```fuga clean value=2
(count (entries {"a" 1 "b" 2}))
```

Wo ein einzelner Wert erwartet wird, ist sie `E-TYP-09` wie jeder andere falsche Typ:

```fuga finding=E-TYP-09@1
(+ {"a" 1} 1)
```

Den Vorschlag trägt die Meldung:

```pycon
>>> [f.text for f in typing(gather(read('(count {"a" 1.5})'))).found.values()]
['(Map String Float) ist keine Sammlung; (entries m) gibt ihre Einträge']
>>> [f.text for f in typing(gather(read('(count 1)'))).found.values()]
['Int ist keine Sammlung']
>>> ['entries' in f.text for f in typing(gather(read('(+ {"a" 1.5} 1.0)'))).found.values()]
[False]
>>> [f.text for f in typing(gather(read('(first {"a" 1.5})'))).found.values()]
['ein Argument von first: erwartet (List ?), ist (Map String Float); (entries m) gibt ihre Einträge']
```
