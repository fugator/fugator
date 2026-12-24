---
type: rule
id: PORT-15
title: "Ein Ziel, das es nicht gibt"
status: decided
decisions:
  - "[[ADR-0056]]"
  - "[[ADR-0088]]"
diagnostic: E-PORT-04
---
# PORT-15 Ein Ziel, das es nicht gibt

> Ein Ziel im Körper einer Island, das es nicht gibt, meldet der Prüfer mit `E-PORT-04`.

Aus F7, Antwort A ([[ADR-0056]]), als Satz N18; der Code ist neu. Ein Eingang ist kein Ziel ([[PORT-13]]), und der Ausgang einer anderen Island auch nicht.

```fuga finding=E-PORT-04@2
(defisland w :tick 60 :out [(p Float :init 0.0)]
  (send 1.0 -> liste))
```

`pen` ist ein Eingang von `w`, kein Ziel:

```fuga finding=E-PORT-04@3
(defisland a :tick 120 :out [(pen Float :init 0.0)] (send 1.0 -> pen))
(defisland w :tick 60 :in [(pen Float :from a)] :out [(p Float :init 0.0)]
  (send 1.0 -> pen))
```

```fuga clean value=0.0,1.0,1.0
(defisland w :tick 60 :out [(p Float :init 0.0)]
  (send 1.0 -> p))
(port w p)
```

Eine Deklaration, die keine Nachrichten nimmt, ist auch keins:

```fuga finding=E-PORT-04@3
(Control hell :default 0.5)
(defisland w :tick 60 :out [(p Float :init 0.0)]
  (send 1.0 -> hell))
```

## Modell

Benutzt das Modul ein Modul, das nicht im Programm steht, kann das Ziel von dort kommen, und der Prüfer meldet es nicht ([[MOD-52]]); das `use` selbst ist `E-MODUL-01`, wenn das Modul auch nicht zur Bibliothek gehört ([[MOD-46]]):

```fuga finding=E-MODUL-01@2
(module haupt)
(use fehlt)
(defisland w :tick 60 :out [(p Float :init 0.0)]
  (send 1.0 -> liste))
```

```python
@rule('PORT-15')
def unknown_target(facts):
    for node in facts.notes.get('unknown-targets', []):
        yield Finding('E-PORT-04', node.line, f'das Ziel {node.items[3].text} gibt es nicht')
    for node, target in sends_to_none(facts, 'defisland'):
        yield Finding('E-PORT-04', node.line, f'{target} nimmt keine Nachrichten')
```
