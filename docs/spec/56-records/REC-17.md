---
type: rule
id: REC-17
title: "Jedes Feld eines Records einmal"
status: decided
diagnostic: E-NAME-02
decisions:
  - "[[ADR-0100]]"
---
# REC-17 Jedes Feld eines Records einmal

> Zwei Felder desselben Namens in einem `defrecord` sind `E-NAME-02` am zweiten.

Der Satz S5 aus [[ADR-0100]]; er beantwortet [[NR-94]] ohne Karte. Jede Stelle, an der ein Name zweimal gebunden wird, hält es so: der `let` ([[LET-02]]), die Parameter von `fn` und `defop` ([[FN-07]], [[DEFOP-10]]), ein Muster ([[MATCH-10]]), die Binder eines `for-each` ([[EACH-40]]) und die Fälle eines Enums ([[REC-14]]). Auch mit verschiedenen Typen und mit einem Bau, der das Feld nennt:

```fuga finding=E-NAME-02@1
(defrecord Dot (x Float) (x Float))
1
```

```fuga finding=E-NAME-02@1
(defrecord Dot (x Float) (x Int))
(let [d (Dot :x 1)] d.x)
```

Der Befund steht am zweiten Feld, hier in Zeile 3:

```fuga finding=E-NAME-02@3
(defrecord Dot
  (x Float)
  (x Float))
1
```

Mit verschiedenen Namen ist der Record gültig:

```fuga clean value=1
(defrecord Dot (x Float) (y Float))
1
```

## Modell

```python
@rule('REC-17')
def fields_once(facts):
    """No name stands twice among the fields of one defrecord."""
    for node in facts.notes.get('type-definitions', []):
        if node.items[0].text == 'defrecord' and node.path not in facts.notes.get('apart', {}):
            names = [f for f, typ, options in record_parts(node)[2]]
            for i, n in enumerate(names):
                if any(q.text == n.text for q in names[:i]):
                    yield Finding('E-NAME-02', n.line, f'das Feld {n.text} steht zweimal in {node.items[1].text}')
```
