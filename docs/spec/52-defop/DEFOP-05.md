---
type: rule
id: DEFOP-05
title: "Ein Kreis über Operator-Grenzen"
status: proposed
source: "kern 4.1 Nr. 5 (E1, F01, F12)"
---
# DEFOP-05 Ein Kreis über Operator-Grenzen

> Bei Kreisen über Operator-Grenzen muss das `prev` am Kreis sichtbar stehen; dass ein Operator innen verzögert, zählt nicht.

Der Satz folgt in kern 4.1 Nr. 5 auf den von [[CYCLE-01]]: "Ein Kreis im Graph muss durch ein `prev` laufen." Ein Kreis läuft über eine Operator-Grenze, wenn ein Name des Kreises im Argument eines Aufrufs steht und das Ergebnis wieder zum Kreis gehört. Ein solcher Kreis ohne sichtbares `prev` ist ein Fehler. Welchen Code er hat, ob den von [[CYCLE-01]] oder einen eigenen, fragt [[NR-37]], und dort hält das Modell an:

```fuga clean open=NR-37
(defop weiter [(x Int)] -> Int (+ x 1))
(let [a (weiter b)
      b (weiter a)]
  a)
```

Auch wenn der Operator innen verzögert, wie `traege` hier mit seinem `prev`:

```fuga clean open=NR-37
(defop traege [(x Int)] -> Int
  (prev x 0))
(let [a (traege b)
      b (+ a 1)]
  a)
```

Steht das `prev` am Kreis, ist alles in Ordnung:

```fuga clean value=1,3,7
(defop weiter [(x Int)] -> Int (+ x 1))
(let [a (weiter (prev b 0))
      b (* a 2)]
  a)
```

Ein Kreis, der neben dem Aufruf entlangläuft, ist einer nach [[CYCLE-01]]. Hier braucht `b` den Namen `a` außerhalb des Aufrufs, und im Argument steht `a` nur im `prev`:

```fuga finding=E-KAUSAL-01@2
(defop weiter [(x Int)] -> Int (+ x 1))
(let [a (+ b 1)
      b (+ a (weiter (prev a 0)))]
  a)
```

Liegt der Kreis ganz im Argument, fließt das Ergebnis des Aufrufs nicht in ihn zurück. Er läuft nicht über die Grenze des Operators, und es ist einer nach [[CYCLE-01]], auf oberster Ebene wie im Wert eines Namens, der nicht zum Kreis gehört:

```fuga finding=E-KAUSAL-01@2
(defop weiter [(x Int)] -> Int (+ x 1))
(weiter (let [c (+ c 1)] c))
```

```fuga finding=E-KAUSAL-01@2
(defop weiter [(x Int)] -> Int (+ x 1))
(let [a (weiter (let [c (+ c 1)] c))]
  a)
```

Schließt derselbe Kreis auch neben dem Aufruf, hier über `b` im `+`, hält das Modell ebenfalls an, obwohl er dann nach jeder Antwort auf [[NR-37]] einer nach [[CYCLE-01]] ist. Die Wege eines Kreises trennt das Modell nicht; den Befund gibt es hier nicht:

```fuga clean open=NR-37
(defop weiter [(x Int)] -> Int (+ x 1))
(let [a (+ b (weiter b))
      b (+ a 1)]
  a)
```

## Modell

Über einen Kreis, der durch das Argument eines Aufrufs läuft, urteilt diese Regel statt [[CYCLE-01]] ([[30-names]], `ELSEWHERE`). Das Ergebnis des Aufrufs gehört wieder zum Kreis, wenn der Aufruf im Wert eines Namens des Kreises steht.

```python
def across(group, facts):
    """Does the circle run through the argument of a call of a defop whose result flows back into it?"""
    members = {id(b) for b in group}
    defops = {id(call) for call, _ in operator_calls(facts)}
    return any(id(call) in defops and id(head.owner) in members
               and any(id(use.owner) in members and id(use.binding) in members and not use.in_prev
                       and any(lies_in(use.path, a.path) for a in call.items[1:]) for use in facts.uses)
               for call, head in facts.notes.get('calls', []))


ELSEWHERE.append(across)


@rule('DEFOP-05')
def circle_across(facts):
    """Where the model stops: which code a circle across an operator boundary has (NR-37)."""
    for group in circles(facts):
        if across(group, facts):
            open_question('NR-37', 'Kreis über den Aufruf eines defop: ' + ', '.join(b.name for b in group))
    return []
```
