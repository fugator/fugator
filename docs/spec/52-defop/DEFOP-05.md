---
type: rule
id: DEFOP-05
title: "Ein Kreis über Operator-Grenzen"
status: decided
decisions:
  - "[[ADR-0039]]"
  - "[[ADR-0080]]"
diagnostic: E-KAUSAL-01
---
# DEFOP-05 Ein Kreis über Operator-Grenzen

> Bei Kreisen über Operator-Grenzen muss das `prev` oder `readback` am Kreis sichtbar stehen; dass ein Operator innen verzögert, zählt nicht.

Der Wortlaut steht so in [[ADR-0080]] (Karte 2). Davor stand hier der zweite Satz von kern 4.1 Nr. 5 (E1, F01, F12), „Bei Kreisen über Operator-Grenzen muss das `prev` am Kreis sichtbar stehen; dass ein Operator innen verzögert, zählt nicht.“; derselbe Absatz sagt zuletzt „`readback` zählt für die Kausalität wie `prev` (E10).“ ([[GPU-49]]).

Der Satz folgt in kern 4.1 Nr. 5 auf den von [[CYCLE-01]], damals „Ein Kreis im Graph muss durch ein `prev` laufen.“ Ein Kreis läuft über eine Operator-Grenze, wenn ein Name des Kreises im Argument eines Aufrufs steht und das Ergebnis wieder zum Kreis gehört. Ein solcher Kreis ohne sichtbares `prev` ist ein Fehler, mit demselben Code wie jeder Kreis ohne `prev`, `E-KAUSAL-01` ([[ADR-0039]]):

```fuga finding=E-KAUSAL-01@2
(defop weiter [(x Int)] -> Int (+ x 1))
(let [a (weiter b)
      b (weiter a)]
  a)
```

Auch wenn der Operator innen verzögert, wie `traege` hier mit seinem `prev`:

```fuga finding=E-KAUSAL-01@3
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

Den Befund gibt hier [[CYCLE-01]], nicht diese Regel, und seine Meldung nennt keinen Operator:

```pycon
>>> facts = gather(read('(defop weiter [(x Int)] -> Int (+ x 1))\n(let [a (+ b 1)\n      b (+ a (weiter (prev a 0)))]\n  a)'))
>>> list(circle_across(facts)), list(circle_without_prev(facts))
([], [Finding(code='E-KAUSAL-01', line=2, text='Kreis ohne prev oder readback: a -> b -> a')])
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

Auch hier gibt [[CYCLE-01]] den Befund:

```pycon
>>> facts = gather(read('(defop weiter [(x Int)] -> Int (+ x 1))\n(weiter (let [c (+ c 1)] c))'))
>>> list(circle_across(facts)), list(circle_without_prev(facts))
([], [Finding(code='E-KAUSAL-01', line=2, text='Kreis ohne prev oder readback: c -> c')])
```

Läuft ein Kreis zugleich durch das Argument eines Aufrufs und daneben, hier mit `b` im Argument von `weiter` und im `+`, urteilt diese Regel, und die Meldung nennt den Operator. Die Wege eines Kreises trennt das Modell nicht:

```fuga finding=E-KAUSAL-01@2
(defop weiter [(x Int)] -> Int (+ x 1))
(let [a (+ b (weiter b))
      b (+ a 1)]
  a)
```

Die Meldung nennt die Operatoren, durch deren Argument der Kreis läuft, jeden einmal und in der Reihenfolge, in der ihre Aufrufe im Text beginnen, und sie sagt mit den Worten der Regel, dass ein `prev` im Operator nicht zählt ([[ADR-0039]]). Oben läuft der Kreis zweimal durch `weiter`. Mit zwei Operatoren, wie im Fall F12 des Fehlerkorpus, nennt sie beide, einen äußeren Aufruf vor einem inneren:

```pycon
>>> list(circle_across(gather(read('(defop weiter [(x Int)] -> Int (+ x 1))\n(let [a (weiter b)\n      b (weiter a)]\n  a)'))))
[Finding(code='E-KAUSAL-01', line=2, text='Kreis ohne prev oder readback über weiter: a -> b -> a; dass ein Operator innen verzögert, zählt nicht')]
>>> list(circle_across(gather(read('(defop traege [(x Int)] -> Int (prev x 0))\n(defop antrieb [(x Int)] -> Int (* x 2))\n(let [a (traege b)\n      b (antrieb a)]\n  a)'))))
[Finding(code='E-KAUSAL-01', line=3, text='Kreis ohne prev oder readback über traege, antrieb: a -> b -> a; dass ein Operator innen verzögert, zählt nicht')]
>>> list(circle_across(gather(read('(defop traege [(x Int)] -> Int (prev x 0))\n(defop weiter [(x Int)] -> Int (+ x 1))\n(let [a (weiter (traege b))\n      b (+ a 1)]\n  a)'))))
[Finding(code='E-KAUSAL-01', line=3, text='Kreis ohne prev oder readback über weiter, traege: a -> b -> a; dass ein Operator innen verzögert, zählt nicht')]
```

Ein `readback`, das am Kreis sichtbar steht, trägt ihn wie ein `prev` (aus SZ-04 „Rückkopplung“, mit einem Operator dazwischen):

```fuga clean value=2x1[0.0625;0.1875],2x1[0.015625;0.046875],2x1[0.00390625;0.01171875],2x1[0.0009765625;0.0029296875] size=2x1
(defop dunkler [(x Float)] -> Float (* x 0.5))
(let [hell (dunkler (readback m 0.5))
      bild (generate (rel 1.0) (fn [p] (* hell p.uv.x)))
      m    (mean bild :else 0.0)]
  bild)
```

Ohne das `readback` läuft der Kreis nur durch das Argument von `dunkler`:

```fuga finding=E-KAUSAL-01@2 size=2x1
(defop dunkler [(x Float)] -> Float (* x 0.5))
(let [hell (dunkler m)
      bild (generate (rel 1.0) (fn [p] (* hell p.uv.x)))
      m    (mean bild :else 0.0)]
  bild)
```

## Modell

Über einen Kreis, der durch das Argument eines Aufrufs läuft, urteilt diese Regel statt [[CYCLE-01]] ([[30-names]], `ELSEWHERE`), mit demselben Code. Das Ergebnis des Aufrufs gehört wieder zum Kreis, wenn der Aufruf im Wert eines Namens des Kreises steht.

```python
def crossed(group, facts):
    """The defops a circle runs through, each once, in the order their calls begin in the text."""
    members = {id(b) for b in group}
    defops = {id(call) for call, _ in operator_calls(facts)}
    names = []
    for call, head in facts.notes.get('calls', []):
        if id(call) in defops and id(head.owner) in members and any(       # the result flows back into the circle
                id(use.owner) in members and id(use.binding) in members and not use.in_prev
                and any(lies_in(use.path, a.path) for a in call.items[1:]) for use in facts.uses):
            if call.items[0].text not in names:
                names.append(call.items[0].text)
    return names


def across(group, facts):
    """Does the circle run through the argument of a call of a defop whose result flows back into it?"""
    return bool(crossed(group, facts))


ELSEWHERE.append(across)


@rule('DEFOP-05')
def circle_across(facts):
    for group in circles(facts):
        operators = crossed(group, facts)
        if operators:
            names = ' -> '.join(b.name for b in group)
            yield Finding('E-KAUSAL-01', min(b.line for b in group), f"Kreis ohne prev oder readback über {', '.join(operators)}: "
                          f'{names} -> {group[0].name}; dass ein Operator innen verzögert, zählt nicht')
```
