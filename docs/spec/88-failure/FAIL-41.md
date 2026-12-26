---
type: rule
id: FAIL-41
title: "Hinweis: Ein `raise` hält nichts an"
status: decided
diagnostic: W-HINWEIS-34
decisions:
  - "[[ADR-0125]]"
---
# FAIL-41 Hinweis: Ein `raise` hält nichts an

> Steht ein `raise` vor dem letzten Ausdruck eines Körpers, allein oder als Zweig eines `if` oder `when`, gibt `check` einen Hinweis: Es hält nichts an.

Satz S10e zu P10 ([[ADR-0125]]). In anderen Sprachen bricht so eine Zeile ab, was folgt. Hier läuft jeder Ausdruck eines Körpers für sich ([[FAIL-04]]), und an `p` geht in jedem Tick etwas:

```fuga finding=W-HINWEIS-34@2 value=1,2,3 effects=1->p,2->p,3->p
(let [t (+ (prev t 0) 1)]
  (when (< t 3) (raise "x"))
  (send t -> p)
  t)
```

```fuga finding=W-HINWEIS-34@2 value=1
(do
  (raise "x")
  1)
```

Als letzter Ausdruck sagt ein `raise`, dass der Körper kein Ergebnis hat, und dort ist es richtig:

```fuga clean value=1,_
(let [t (+ (prev t 0) 1)]
  (if (< t 2) t (raise "zu spät")))
```

Wer eine Wirkung verhindern will, setzt die Bedingung um sie:

```fuga clean value=1,2,3 effects=-,-,3->p
(let [t (+ (prev t 0) 1)]
  (when (= t 3) (send t -> p))
  t)
```

Ebenso in jedem Zweig eines `if`:

```fuga finding=W-HINWEIS-34@2 value=1,2,3
(let [t (+ (prev t 0) 1)]
  (if (< t 3) (raise "x") (nothing))
  t)
```

```fuga finding=W-HINWEIS-34@2 value=1,2,3
(let [t (+ (prev t 0) 1)]
  (if (< t 3) (nothing) (raise "x"))
  t)
```

Einen Körper haben auch ein `defop`, ein `fn`, ein `for-each` und die Formen mit Zustand:

```fuga finding=W-HINWEIS-34@2,W-HINWEIS-34@5,W-HINWEIS-34@11,W-HINWEIS-34@14,W-HINWEIS-34@17,W-HINWEIS-34@20 value=[1|2|2|3|4|5]
(defop f [(x Int)] -> Int
  (raise "x")
  x)
(let [g (fn [y]
          (raise "x")
          y)]
  [(f 1)
   (g 2)
   (count
     (for-each [x [1 2]]
       (raise "x")
       x))
   (reset-when false
     (raise "x")
     3)
   (every-when true
     (raise "x")
     4)
   (every 2
     (raise "x")
     5)])
```

Auch im Körper der Methode einer Instanz:

```fuga finding=W-HINWEIS-34@2 value=1
(definterface Zeig [t] (zeig [(a t)] -> Int))
(instance Zeig Int (zeig [a] (raise "x") a))
(zeig 1)
```

## Modell

```python
def before_the_last(path, facts):
    """Does this stand before the last expression of a body, alone or as a branch of an if or a when?"""
    if len(path) == 1:
        return path != expressions(facts.top)[-1].path
    up = node_at(facts, path[:-1])
    head = built_in(up, facts)
    if head == 'if' and path != up.items[1].path or head == 'when' and path == up.items[-1].path:
        return before_the_last(up.path, facts)
    first = 2 if any(up is m for inst in facts.notes.get('instance-forms', []) for m in inst.items[3:]) else BODY_FROM.get(head, len(up.items))
    body = [e.path for e in island_head(up).body] if head == 'defisland' else [e.path for e in up.items[first:]]
    return path in body[:-1]


@rule('FAIL-41')
def raise_before_the_last(facts):
    for n in forms_of(facts, 'raise'):
        if before_the_last(n.path, facts):
            yield Finding('W-HINWEIS-34', n.line, 'dieses raise hält nichts an: Was dahinter steht, läuft trotzdem')
```
