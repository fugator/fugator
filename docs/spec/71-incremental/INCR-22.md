---
type: rule
id: INCR-22
title: "Ein inaktiver Zweig behält"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 16"
---
# INCR-22 Ein inaktiver Zweig behält

> Ein inaktiver Zweig behält, was in ihm steht; ein Zweig mit Reset beim Eintritt darf es nach dem Verlassen freigeben.

Der letzte Satz von kern 7 Nr. 16, ohne die Klammer mit der Quelle am Ende, wie bei [[PREV-01]] ([[ADR-0085]], Z1). Ein Zweig, der nicht läuft, behält, was in ihm steht:

```fuga clean value=6,0,6,6
(let [n (+ (prev n 0) 1)]
  (if (= n 2) 0 (fold 0 [1 2 3] (fn [a x] (+ a x)))))
```

```pycon
>>> report('''(let [n (+ (prev n 0) 1)]
...   (if (= n 2) 0 (fold 0 [1 2 3] (fn [a x] (+ a x)))))''')
L - S S  (fold 0 [1 2 3] (fn [a x] (+ a x)))
L - S S  [1 2 3]
```

Ein Zweig mit Reset beim Eintritt, `(reset-when (entered?) …)`, darf beim nächsten Eintritt laufen lassen, was in ihm steht, auch wenn sich seine Eingänge nicht geändert haben; der Bericht sagt dort D (P6). Ein `reset-when` mit einer anderen Bedingung gibt nichts frei:

```pycon
>>> report('''(let [n (+ (prev n 0) 1)]
...   (if (= n 2) 0 (reset-when (entered?) (fold 0 [1 2 3] (fn [a x] (+ a x))))))''')
L - D S  (fold 0 [1 2 3] (fn [a x] (+ a x)))
L - D S  [1 2 3]
>>> report('''(let [n (+ (prev n 0) 1)]
...   (if (= n 2) 0 (reset-when (= n 3) (fold 0 [1 2 3] (fn [a x] (+ a x))))))''')
L - S S  (fold 0 [1 2 3] (fn [a x] (+ a x)))
L - S S  [1 2 3]
```

`:inactive :reset` steht für einen solchen Zweig ([[FADE-25]]):

```pycon
>>> report('''(defenum Seite (A) (B))
... (let [n (+ (prev n 0) 1)
...       s (if (= n 2) (B) (A))]
...   (xfade s :inactive :reset ((A) (fold 0.0 [1.0 2.0] (fn [a x] (+ a x)))) ((B) 0.0)))''')
L - D S  (fold 0.0 [1.0 2.0] (fn [a x] (+ a x)))
L - D S  [1.0 2.0]
```

Auch was in einem Schritt eines Ablaufs steht, gibt der Schritt mit seinem Ende frei ([[STEP-18]]).

## Modell

```python
def freed(report, node, run):
    """Does it lie in a branch that begins anew on entry in this tick: the body of (reset-when (entered?) …), or a
    branch under :inactive :reset?"""
    for p in run.anew:
        parent = node_at(report.trees, written(p)[:-1])
        if not ended(p) and lies_in(node.path, p) and (not is_call(parent) or parent.items[0].text != 'reset-when'
                                                         or text_of(parent.items[1]) == '(entered?)'):
            return True
    return False
```
