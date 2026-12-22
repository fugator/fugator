---
type: rule
id: STORE-06
title: "Höchstens eine Island speichert"
status: decided
decisions:
  - "[[ADR-0074]]"
diagnostic: "E-SPEICHER-03"
---
# STORE-06 Höchstens eine Island speichert

> In ein `Stored` speichert höchstens eine Island; speichern zwei, meldet der Prüfer `E-SPEICHER-03`.

Aus P9 ([[ADR-0074]], Satz N6). Sonst hinge, was ein `Stored` hält, davon ab, wie die Ticks zweier Islands ineinandergreifen. Schreibt im zweiten Beispiel aus F1 auch `lies` ein `Save`, meldet der Prüfer es an diesem `Save`:

```fuga finding=E-SPEICHER-03@9
(Stored n :type Int :else 0)
(defisland schreib :tick 60
  :out [(o Int :init 0)]
  (let [k (+ (prev k 0) 1)]
    (Save n k)
    (send k -> o)))
(defisland lies :tick 60
  :out [(o Int :init 0)]
  (Save n 0)
  (send (stored n) -> o))
[(port schreib o) (port lies o)]
```

`main` zählt als Island, mit den Ausdrücken auf oberster Ebene, und ein `Save` im Körper eines Operators speichert in jeder Island, die ihn aufruft:

```fuga finding=E-SPEICHER-03@3
(Stored n :type Int :else 0)
(defisland a :tick 60 :out [(o Int :init 0)] (Save n 1) (send 1 -> o))
(let [x 1] (Save n 2) x)
```

```fuga finding=E-SPEICHER-03@3
(Stored n :type Int :else 0)
(defop merke [(k Int)] -> Int
  (let [x k] (Save n x) x))
(defisland a :tick 60 :out [(o Int :init 0)] (send (merke 1) -> o))
(merke 2)
```

Speichert nur eine Island, auch an zwei Stellen, ist das Programm sauber:

```fuga clean value=2,2
(Stored n :type Int :else 0)
(defop merke [(k Int)] -> Int
  (let [x k] (Save n x) x))
(+ (merke 1) (merke 1))
```

## Modell

`savers` nennt zu jedem `Save` die Islands, die es erreichen: `main` über die Ausdrücke auf oberster Ebene, jede andere über ihren Körper, beide auch über Aufrufe (`reached` in [[53-purity]]).

```python
def savers(facts):
    """For each Save the islands that save with it: main through the expressions on the top level, every other island
    through its body, each also through the operators it calls."""
    roots = [('main', [t.path for t in expressions(facts.top)])] + [
        (node.items[1].text, [node.path]) for node in facts.notes.get('islands', [])]
    return [(node, [name for name, places in roots if any(lies_in(node.path, p) for p in reached(places, facts))])
            for node in facts.notes.get('saves', [])]


@rule('STORE-06')
def two_savers(facts):
    first = {}
    for node, islands in savers(facts):
        if not is_name(node.items[1]):
            continue                                      # names no Stored: E-SPEICHER-02 (STORE-13)
        for island in islands:
            if first.setdefault(text_of(node.items[1]), island) != island:
                yield Finding('E-SPEICHER-03', node.line, f'auch die Island {island} speichert in das Stored {stored_name(node)}')
```
