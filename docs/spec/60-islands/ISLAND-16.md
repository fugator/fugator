---
type: rule
id: ISLAND-16
title: "Zwei Islands mit demselben Namen"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: E-NAME-02
---
# ISLAND-16 Zwei Islands mit demselben Namen

> Zwei Islands mit demselben Namen meldet der Prüfer mit `E-NAME-02`.

Aus P1 ([[ADR-0056]]), Satz N24, mit dem Code eines doppelten Namens im `let` ([[LET-02]]). Der Prüfer meldet die zweite.

```fuga finding=E-NAME-02@2
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(defisland a :tick 120 :out [(m Int :init 0)] (send 2 -> m))
```

Mit zwei Namen sind es zwei Islands, und ihre Ausgänge dürfen gleich heißen. `main` liest in Tick 1 die Nachricht von `a` aus Tick 0 und die von `b` aus Tick 1:

```fuga clean value=0,3,3
(defisland a :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(defisland b :tick 120 :out [(n Int :init 0)] (send 2 -> n))
(+ (port a n) (port b n))
```

## Modell

```python
@rule('ISLAND-16')
def islands_twice(facts):
    seen = set()
    for node in facts.notes.get('island-names', []):
        name = node.items[1].text
        if name in seen:
            yield Finding('E-NAME-02', node.line, f"Island '{name}' ist weiter oben schon definiert")
        seen.add(name)
```
