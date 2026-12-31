---
type: rule
id: STEP-25
title: "Kein repeat ohne Warten"
status: decided
decisions:
  - "[[ADR-0134]]"
diagnostic: E-ABLAUF-02
---
# STEP-25 Kein repeat ohne Warten

> Auf jedem Weg durch ein `repeat` steht ein Warteschritt, sonst meldet der Prüfer `E-ABLAUF-02`; einer in einem `repeat :times` zählt dafür nur, wenn `n` eine Zahl im Text und mindestens 1 ist.

S25 des Pakets ([[ADR-0134]], P8). Ohne Warteschritt liefe es in einem Tick ohne Ende:

```fuga finding=E-ABLAUF-02@1
(sequence (repeat (send 1 -> p)))
```

```fuga finding=E-ABLAUF-02@1
(sequence (repeat :times 3 (send 1 -> p)))
```

Mehrmals in einem Tick tut man etwas mit `for-each`.

Ein Weg ohne Warteschritt genügt für den Fehler:

```fuga finding=E-ABLAUF-02@2
(let [n (+ (prev n -1) 1)]
  (sequence (repeat (if (< n 1) (wait 1.0) (nothing)))))
```

```fuga finding=E-ABLAUF-02@2
(let [n (+ (prev n -1) 1)]
  (sequence (repeat (when (< n 1) (wait 1.0)))))
```

```fuga clean effects=-,-,-,1->p
(let [n (+ (prev n -1) 1)]
  (sequence (repeat (if (< n 1) (wait 0.05) (wait 1.0)) (send 1 -> p))))
```

Ein Warteschritt in der Bedingung oder in einer Bindung steht auf jedem Weg, und in einem `together` genügt einer in einem Teil:

```fuga clean effects=-,-,1->p,-
(let [n (+ (prev n -1) 1)]
  (sequence (repeat (when (wait-for (= n 2) :timeout 1.0) (send 1 -> p)))))
```

```fuga clean effects=-,1->p,1->p
(let [n (+ (prev n -1) 1)]
  (sequence (repeat (let [_ (wait 0.0)] (send 1 -> p)))))
```

```fuga clean effects=2->p,2->p,2->p
(sequence (repeat (together (wait 0.0) (send 2 -> p))))
```

```fuga finding=E-ABLAUF-02@1
(sequence (repeat (together (nothing) (send 2 -> p))))
```

Von einem `repeat :times` im Inneren weiß der Prüfer nur bei einer Zahl im Text, dass es überhaupt eine Runde geht:

```fuga finding=E-ABLAUF-02@2
(let [n (+ (prev n -1) 1)]
  (sequence (repeat (repeat :times n (wait 1.0)))))
```

```fuga finding=E-ABLAUF-02@1
(sequence (repeat (repeat :times 0 (wait 1.0))))
```

```fuga clean effects=1->p,1->p,1->p
(sequence (repeat (repeat :times 1 (send 1 -> p) (wait 0.0))))
```

Ein `repeat` ohne `:times` geht immer durch seine Schritte:

```fuga clean value=1,1,1,2,2,2,1
(sequence (repeat (repeat (stay 1 :for 0.05) (stay 2 :for 0.05))))
```

Ein Aufruf zählt mit den Schritten seines Ablaufs ([[STEP-28]]):

```fuga clean effects=1->p,-,1->p
(defop pause [] -> Unit (sequence (wait 0.03)))
(sequence (repeat (send 1 -> p) (pause)))
```

```fuga finding=E-ABLAUF-02@2
(defop pause [] -> Unit (sequence (nothing)))
(sequence (repeat (send 1 -> p) (pause)))
```

Wo der Prüfer einen Schritt nicht kennt, wo einer falsch geschrieben ist oder ein Loch steht, fehlt kein Warteschritt ([[FIND-03]], [[FIND-12]]):

```fuga finding=E-FORM-03@1
(sequence (repeat (send 1 -> p) (wait)))
```

```fuga finding=E-FORM-03@1
(sequence (repeat (let [_ (wait)] (send 1 -> p))))
```

```fuga clean open=library
(sequence (repeat (punkte 1)))
```

```fuga clean value=_,_,_ effects=1->p,-,- unfinished=1
(sequence (repeat (send 1 -> p) _))
```

Ein Loch kann die Zahl, die Bedingung oder der Ausdruck sein, der noch wartet:

```fuga clean value=() unfinished=1
(sequence (repeat (repeat :times _ (wait 0.0))))
```

```fuga clean value=_ effects=- unfinished=1
(sequence (repeat (when _ (send 1 -> p))))
```

```fuga clean value=() effects=- unfinished=1,1
(sequence (repeat (let [_ _] (if (stay (nothing) :until _ :timeout 0.0) (send 1 -> p) (nothing)))))
```

Hat neben dem Loch ein anderer Weg keinen Warteschritt, bleibt der Fehler, was auch in das Loch kommt ([[FIND-18]]):

```fuga finding=E-ABLAUF-02@2 unfinished=2
(let [n (+ (prev n -1) 1)]
  (sequence (repeat (when (< n 1) _))))
```

```fuga finding=E-ABLAUF-02@1 unfinished=1
(sequence (repeat (if false _ (nothing))))
```

```fuga finding=E-ABLAUF-02@1 unfinished=1
(sequence (repeat (let [x 1] (if false _ (nothing)))))
```

```fuga finding=E-ABLAUF-02@1 unfinished=1
(sequence (repeat (together (when false _) (nothing))))
```

```fuga finding=E-ABLAUF-02@2 unfinished=1
(defop f [] -> Unit _)
(sequence (repeat (if false (f) (nothing))))
```

```fuga clean value=(),(),() unfinished=1
(sequence (repeat (if false _ (wait 0.0))))
```

Wo der Prüfer einen Schritt nicht kennt oder einer falsch geschrieben ist, fehlt auch durch einen Zweig, ein `let` und einen Aufruf hindurch kein Warteschritt, und ebenso für den Namen, den eine falsch geschriebene Definition nennt:

```fuga finding=E-FORM-03@2
(let [n (+ (prev n -1) 1)]
  (sequence (repeat (if (< n 1) (let [x 1] (wait)) (nothing)))))
```

```fuga finding=E-FORM-03@1
(defop pause [] -> Unit (sequence (wait)))
(sequence (repeat (send 1 -> p) (pause)))
```

```fuga finding=E-FORM-03@1
(defop pause)
(sequence (repeat (send 1 -> p) (pause)))
```

Ebenso, wenn die falsch geschriebene Definition erst nach der richtigen kommt:

```fuga finding=E-FORM-03@2,E-NAME-02@2
(defop pause [] -> Unit (nothing))
(defop pause)
(sequence (repeat (pause)))
```

Was in einer Handlung nicht bekannt ist, macht aus ihr keinen Warteschritt:

```fuga finding=E-ABLAUF-02@1 open=library
(sequence (repeat (send (punkte 1) -> p)))
```

## Modell

```python
def surely_waits(node, facts, seen=()):
    """Does a waiting step stand on every way through this step?"""
    what = role(node, facts)
    if what == 'waits' or what == 'unknown' and (ways(node, facts) is None or misread(node, facts)):      # where the checker cannot say it, nothing is missing (FIND-03, FIND-12)
        return True
    if what == 'lasts':                                  # the steps of its sequence stand in its place (STEP-28)
        place = written(lasting(node, facts))
        return place in seen or any(surely_waits(s, facts, seen + (place,)) for s in steps_of(place, facts))
    if what is None:
        return False
    asked, on = ((), [(s,) for s in node.items[1:]]) if what == 'together' else ways(node, facts)
    through = [any(surely_waits(s, facts, seen) for s in way) for way in on]
    return (any(may_wait(a, facts) for a in asked)
            or (any(through) if what == 'together' else all(through)) and passed_through(node))


def misread(node, facts):
    """Does the checker not know a step in this form, for another reason than a hole? What is right beside it shows the repair."""
    return any(what == 'unknown' and ways(s, facts) is None and not of_a_hole(ending(s, facts)[1]) for what, s in steps_in((node,), facts))


def passed_through(node):
    """Does a sequence surely go through the steps of this form at least once: also where it is a repeat with :times?"""
    return head_of(node) != 'repeat' or repeat_parts(node)[0] is None or counted(repeat_parts(node)[0])


@rule('STEP-25')
def repeat_without_waiting(facts):
    for s, steps in sequences(facts):
        for what, node in steps:
            if what == 'repeat' and not any(surely_waits(e, facts) for e in repeat_parts(node)[1]):
                yield Finding('E-ABLAUF-02', node.line, 'auf einem Weg durch das repeat steht kein Warteschritt; es liefe in einem Tick ohne Ende')
```
