---
type: rule
id: STATE-18
title: "Hinweis: eine Änderung von Hand"
status: decided
diagnostic: W-HINWEIS-21
decisions:
  - "[[ADR-0113]]"
---
# STATE-18 Hinweis: eine Änderung von Hand

> Denselben Hinweis gibt `check` an `(not (= a b))` und `(not= a b)`, wenn auf diese Weise a aus b wird oder b aus a.

Satz N18 zu W3 ([[ADR-0113]]). Hier nennt der Hinweis `changed?`.

```fuga finding=W-HINWEIS-21@3 value=true,true,false,true,false
(let [t (+ (prev t 0) 1)
      k (/ t 2)]
  (not (= k (prev k -1))))
```

```fuga finding=W-HINWEIS-21@3 value=false,true,false,true
(let [t (+ (prev t 0) 1)
      k (/ t 2)]
  (not (= (prev k 0) k)))
```

```fuga clean value=false,true,false,true
(let [t (+ (prev t 0) 1)
      k (/ t 2)]
  (not (= k (prev k k))))
```

Ein `=` ohne `not` fragt, ob etwas gleich blieb, und ist keine Kante:

```fuga clean value=false,false
(let [t (+ (prev t 0) 1)]
  (= t (prev t 0)))
```

`not=` bringt das Paket „Rechnen und Farbe“; das Modell liest es noch nicht (Kasten `library` in [[20-expressions]]), den Hinweis gibt es schon:

```pycon
>>> facts = gather(read('(let [t (+ (prev t 0) 1)]\n  (not= t (prev t 0)))'))
>>> [(f.code, f.line) for f in changes_by_hand(facts)]
[('W-HINWEIS-21', 2)]
```

## Modell

```python
@rule('STATE-18')
def changes_by_hand(facts):
    for node in calls_of(facts, lambda head: head in ('not', 'not=')):
        pair = node if node.items[0].text == 'not=' else node.items[1] if len(node.items) == 2 else None
        if is_call(pair) and pair.items[0].text in ('=', 'not=') and len(pair.items) == 3 and edge(*pair.items[1:]):
            yield Finding('W-HINWEIS-21', node.line, 'eine Änderung von Hand mit festem Startwert zählt auch das erste Mal; '
                          'nimm changed? neben der Bindung des Namens, und (or (entered?) …), wo die Entstehung zählen soll')
```
