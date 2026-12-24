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

Ebenso zwei `Stored`:

```fuga finding=E-NAME-02@3,E-NAME-02@7
(module haupt)
(use takt)
(Stored stand :type Int :else 0)
(stored stand)
;; ---
(module takt)
(Stored stand :type Int :else 5)
```

In einem Modul steht er an der zweiten ([[ISLAND-16]], [[STORE-12]]):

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

In seinem Modul meint der Name die eigene Island ([[MOD-14]]); am `port` meldet der Prüfer nichts, auch wo eine Island desselben Namens in einem Modul steht, das `haupt` nicht sieht:

```fuga finding=E-NAME-02@3,E-NAME-02@10
(module haupt)
(use mitte)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(port zaehl n)
;; ---
(module mitte)
(use takt)
;; ---
(module takt)
(defisland zaehl :tick 60 :out [(n Int :init 0)] (send 2 -> n))
```

```python
@rule('MOD-16')
def one_in_two_modules(facts):
    """The first of two islands and of two Stored; ISLAND-16 and STORE-12 report each later one."""
    for nodes in (facts.notes.get(kind, []) if facts.modules else [] for kind in ('island-names', 'stored')):
        for node in nodes:
            name = text_of(node.items[1])
            same = [n for n in nodes if text_of(n.items[1]) == name]
            if same[0] is node and any(module_of(n, facts) is not module_of(node, facts) for n in same):
                yield Finding('E-NAME-02', node.line, f'{name} hat ein anderes Modul auch')
```
