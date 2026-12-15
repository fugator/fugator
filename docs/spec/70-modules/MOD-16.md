---
type: rule
id: MOD-16
title: "Der Befund steht an beiden"
status: decided
diagnostic: E-NAME-02
decisions:
  - "[[ADR-0073]]"
---
# MOD-16 Der Befund steht an beiden

> Stehen die beiden in verschiedenen Modulen, meldet der Prüfer den Befund an beiden.

N16 zu F4, Karte 4 ([[ADR-0073]]).

Zwischen zwei Modulen ist keine Island die zweite:

```fuga finding=E-NAME-02@3,E-NAME-02@7
(module haupt)
(use takt)
(defisland zaehl :tick 60 :out [(n Int :init 5)] (send 2 -> n))
(port zaehl n)
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
```

In einem Modul steht er an der zweiten ([[ISLAND-16]]):

```fuga finding=E-NAME-02@2
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(defisland zaehl :tick 60 :out [(n Int :init 5)] (send 2 -> n))
(port zaehl n)
```

## Modell

Steht die Island nur in einem Modul, gibt es sie einmal:

```fuga clean value=0,1,1,1
(module haupt)
(use takt)
(port zaehl n)
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
```

```python
@rule('MOD-16')
def island_in_two_modules(facts):
    nodes = facts.notes.get('islands', []) if facts.modules else []
    for node in nodes:
        same = [n for n in nodes if text_of(n.items[1]) == text_of(node.items[1])]
        if same[0] is node and any(module_of(n.path, facts) is not module_of(node.path, facts) for n in same):
            yield Finding('E-NAME-02', node.line, f'die Island {text_of(node.items[1])} hat ein anderes Modul auch')
```
