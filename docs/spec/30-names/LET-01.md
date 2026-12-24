---
type: rule
id: LET-01
title: "Schreibweise"
status: decided
decisions:
  - "[[ADR-0080]]"
  - "[[ADR-0112]]"
---
# LET-01 Schreibweise

> Ein `let` hat die Gestalt `(let [name ausdruck …] körper)`: einen Vektor aus Paaren von Name und Ausdruck, danach einen Körper; statt eines Namens darf ein Vektor aus zwei Namen stehen, der ein Paar zerlegt.

Satz N89, die Antwort C auf Karte 2 ([[ADR-0112]]). Bis zum Semikolon stand der Satz so in [[ADR-0080]] (Karte 6) und sagte als ganzer Satz, was hier davor stand: „`(let [name ausdruck …] körper)`.“, mit der Quelle kern 2 Nr. 1 (W10). Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

```pycon
>>> names, exprs, body = let_parts(read('(let [a 1 b 2] a)')[0])
>>> [n.text for n in names], [text_of(e) for e in exprs], [text_of(e) for e in body]
(['a', 'b'], ['1', '2'], ['a'])
>>> [let_parts(tree) for tree in read('(let [a] a) (let [a 1]) (let (a 1) a) (let {a 1} a) (let [1 a] a) (let a 1)')]
[None, None, None, None, None, None]
```

Was der Vektor aus zwei Namen tut, sagen [[DATA-04]] bis [[DATA-06]]:

```fuga clean value=3
(let [[a b] (pair 1 2)] (+ a b))
```

## Modell

```python
def let_parts(node):
    """Names, their expressions and the body of a let; None if it is not written as one. _ in place of a name binds nothing (LET-09)."""
    items = node.items
    if len(items) < 3 or not (isinstance(items[1], Seq) and items[1].open == '['):
        return None
    pairs = items[1].items
    if len(pairs) % 2 or not all(is_name(n) or is_blank(n) for n in pairs[0::2]):
        return None
    return pairs[0::2], pairs[1::2], items[2:]
```
