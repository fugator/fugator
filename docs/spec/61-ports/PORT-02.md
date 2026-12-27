---
type: rule
id: PORT-02
title: "Ein Name unter :in und :out nur einmal"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: E-NAME-02
---
# PORT-02 Ein Name unter :in und :out nur einmal

> Unter `:in` steht ein Name höchstens einmal, unter `:out` auch; sonst meldet der Prüfer `E-NAME-02`.

Aus F7, Folge 1 ([[ADR-0056]]), als Satz N25; er stand nicht auf der Karte. Ein Eingang und ein Ausgang dürfen gleich heißen: Hinter `->` steht ein Ziel, und ein Eingang verdeckt keines ([[PORT-14]]).

```fuga finding=E-NAME-02@1
(defisland a :tick 120 :out [(x Int :init 0) (x Float :init 0.0)] (send 1 -> x))
```

```fuga finding=E-NAME-02@3
(defisland a :tick 120 :out [(n Int :init 0)] (send 1 -> n))
(defisland b :tick 60
  :in [(n Int :from a :init 0) (n Int :from a :init 0)]
  :out [(m Int :init 0)] (send 1 -> m))
```

Der Eingang `x` und der Ausgang `x` von `b`: `(+ x 10)` liest den Eingang, `-> x` nennt den Ausgang. `b` sendet in Tick 0 den Wert 10 aus dem Startwert des Eingangs und in Tick 1 den Wert 12:

```fuga clean value=0,10,12
(defisland a :tick 120 :out [(x Int :init 1)] (send 2 -> x))
(defisland b :tick 60 :in [(x Int :from a :init 0)] :out [(x Int :init 0)] (send (+ x 10) -> x))
(port b x)
```

## Modell

```python
@rule('PORT-02')
def entries_twice(facts):
    for node in facts.notes.get('islands', []):
        head = island_head(node)
        for side in (':in', ':out'):
            names = [as_code(e.name) for e in entries(head, side)]
            for i, e in enumerate(entries(head, side)):
                if names[i] in names[:i]:
                    yield Finding('E-NAME-02', e.node.line, f'{e.name.text} steht zweimal unter {side} der Island {head.name.text}')
```
