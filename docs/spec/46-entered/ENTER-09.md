---
type: rule
id: ENTER-09
title: "Kein eigener Zweig mit `(entered?)` im Startwert"
status: decided
diagnostic: E-REIN-05
decisions:
  - "[[ADR-0027]]"
---
# ENTER-09 Kein eigener Zweig mit `(entered?)` im Startwert

> In einem eigenen Zweig eines Startwerts ist `(entered?)` nicht erlaubt.

Der Satz beantwortet [[NR-19]]. Ein eigener Zweig mit `(entered?)` zählt zu dem, worin eine Zelle entsteht (kern 3 Nr. 1), und ein Startwert hat keinen eigenen Zustand ([[PREV-06]]). Der Prüfer meldet es mit demselben Code wie ein `prev` ([[PREV-06]]) oder ein `every-when` ([[EVERY-03]]) im Startwert:

```fuga finding=E-REIN-05@2
(let [a false]
  (prev a (if true (entered?) false)))
```

Ebenso im anderen Zweig, und in einem Zweig, der nie läuft:

```fuga finding=E-REIN-05@2
(let [a false]
  (prev a (if false true (entered?))))
```

```fuga finding=E-REIN-05@2
(let [a false]
  (prev a (if false (entered?) false)))
```

Ein eigener Zweig ist jeder Zweig eines `if`, das im Startwert steht. In ihm liegt auch die Bedingung eines `if`, das selbst darin steht, und ebenso ein Zweig in einem Zweig:

```fuga finding=E-REIN-05@3
(let [a 0]
  (prev a (+ 1 (if true
                   (if (entered?) 1 2)
                   3))))
```

```fuga finding=E-REIN-05@2
(let [a false]
  (prev a (if true (if true (entered?) false) false)))
```

Das gilt auch für ein `if` in einer Bedingung: Sein Zweig ist ein eigener Zweig des Startwerts, obwohl das äußere `if` in keinem steht:

```fuga finding=E-REIN-05@2
(let [a 0]
  (prev a (if (if true (entered?) false) 1 2)))
```

Repariert: Wo `(entered?)` in keinem solchen Zweig steht, direkt im Startwert oder als Bedingung des `if`, das der Startwert ist, liest es den Kontext, in dem das `prev` steht ([[ENTER-04]]):

```fuga clean value=true,false,false
(let [a false]
  (prev a (entered?)))
```

```fuga clean value=1,0,0
(let [a 0]
  (prev a (if (entered?) 1 2)))
```

Erlaubt bleibt ein Zweig, der nicht im Startwert liegt: um das `prev` herum, oder im Ausdruck, auf den das `prev` zurückblickt:

```fuga clean value=true,false,false
(if true
    (let [a false] (prev a (entered?)))
    false)
```

```fuga clean value=false,true,false
(let [a (if true (entered?) false)]
  (prev a false))
```

```fuga finding=W-ZUSTAND-03@1 value=false,true,false
(prev (if true (entered?) false) false)
```

Ein Zweig eines `match` ist ebenso ein eigener Zweig; das Beispiel steht in [[ENTER-16]]. Ein Element-Körper ist kein Zweig eines `if`; dass das Bit eines Elements im Startwert eigener Zustand ist, sagt [[EACH-39]].

## Modell

Der Prüfer geht vom Startwert jedes `prev` zum `(entered?)` hinunter. Führt der Weg in einen Zweig eines `if`, steht `(entered?)` in einem eigenen Zweig des Startwerts. Eine Form eines späteren Kapitels mit Zweigen trägt ihr Kapitel in `BRANCHES` ein und sagt dort, welche ihrer Teile Zweige sind, so das `when` ([[EFFECT-18]]), das `match` ([[58-match]]) und das `xfade` ([[63-transitions]]). Ein `cond` steht hier als seine Treppe aus `if` ([[36-cond]]). Das `if` eines späteren Falls liegt in keinem Zweig, denn eine Bedingung liest `(entered?)` um das `cond` ([[COND-03]]). Wer nicht nach `(entered?)` fragt, sondern danach, ob ein Teil in jedem Tick läuft, zählt es mit `stairs` als Zweig ([[COND-04]]), so [[DEFOP-04]] und [[ISLAND-37]].

```python
BRANCHES = []    # functions(node, k, facts) -> True where item k of a call of a later chapter's form is a branch (chapters 58, 62, 63)


def branch_between(start, node, facts, stairs=False):
    """Does the way from this expression down to the node go into a branch of an if, or of a form in BRANCHES? The if of
    a later case of a cond lies in none, for (entered?) reads there what it reads around the cond (COND-03); with
    stairs it does, as in the ifs the cond stands for (COND-04)."""
    here = start
    for k in node.path[len(start.path):]:
        if is_call(here) and (k >= 2 and here.items[0].text == 'if' and (stairs or not goes_on(here.items[k]))
                              or any(branches(here, k, facts) for branches in BRANCHES)):
            return True
        here = here.items[k]
    return False


@rule('ENTER-09')
def own_branch_in_start(facts):
    prevs = facts.notes.get('prevs', [])
    for node in facts.notes.get('entered', []):
        yield from per_place(facts, [p for p in prevs if in_start_of(node.path, p) and branch_between(p.start, node, facts)], node.line,
                        'E-REIN-05', 'der Startwert hat eigenen Zustand: das Bit eines eigenen Zweigs mit (entered?)')
```
