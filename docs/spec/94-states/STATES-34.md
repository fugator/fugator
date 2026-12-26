---
type: rule
id: STATES-34
title: "Keine Zeit, wo ein Ablauf nur bei der Ankunft rechnet"
status: proposed
decisions:
  - "[[ADR-0172]]"
diagnostic: E-AUTOMAT-01
---
# STATES-34 Keine Zeit, wo ein Ablauf nur bei der Ankunft rechnet

> Steht das `let`, das `x` an ein `states` bindet, in einem Ablauf an einer Stelle, die er nur bei der Ankunft rechnet, ist `(state-time x)` `E-AUTOMAT-01`.

Die Antwort auf [[NR-244]] ([[ADR-0172]]). Der Ablauf rechnet `licht`, wenn er dort ankommt, und behält den Zustand ([[STEP-22]]); der Automat läuft nicht weiter, und das sagt schon der Hinweis ([[STEP-23]]). Auch wo nichts wartet, zwischen zwei Bindungen, gibt es keine Zeit:

```fuga finding=W-HINWEIS-26@3,E-AUTOMAT-01@4,E-AUTOMAT-01@6
(defenum Licht (Ruhig) (Hell))
(sequence
  (let [licht (states (Ruhig) ((Ruhig) (to (Hell) :after 0.05)))
        t (state-time licht)]
    (wait 0.05)
    (send (seconds (state-time licht)) -> anzeige)))
```

In einer Handlung ist es dasselbe, und ebenso in einer Bedingung, die der Ablauf einmal fragt:

```fuga finding=W-HINWEIS-26@3,E-AUTOMAT-01@4
(defenum Licht (Ruhig) (Hell))
(sequence (wait 0.03)
  (let [licht (states (Ruhig) ((Ruhig) (to (Hell) :after 0.05)))]
    (send (seconds (state-time licht)) -> anzeige)))
```

```fuga finding=E-AUTOMAT-01@4
(defenum Licht (Ruhig) (Hell))
(sequence
  (if (let [licht (states (Ruhig) ((Ruhig) (to (Hell) :after 0.05)))]
        (> (state-time licht) (seconds 1.0)))
    (wait 0.05)
    (wait 0.1)))
```

Kommt der Ablauf in einem `repeat` wieder an, beginnt der Automat neu, und auch dann läuft er nicht:

```fuga finding=W-HINWEIS-26@4,E-AUTOMAT-01@6
(defenum Licht (Ruhig) (Hell))
(sequence
  (repeat
    (let [licht (states (Ruhig) ((Ruhig) (to (Hell) :after 0.05)))]
      (wait 0.05)
      (send (seconds (state-time licht)) -> anzeige))))
```

Durch ein `let` mit einem Ablauf im Körper geht der Ablauf hindurch, auch in einem `do` ([[STEP-05]]); es bleibt dabei:

```fuga finding=W-HINWEIS-26@4,E-AUTOMAT-01@7
(defenum Licht (Ruhig) (Hell))
(sequence
  (do
    (let [licht (states (Ruhig) ((Ruhig) (to (Hell) :after 0.05)))]
      (sequence
        (wait 0.03)
        (send (seconds (state-time licht)) -> anzeige)))))
```

Hat die Handlung einen eigenen Fehler, bleibt dieser daneben stehen:

```fuga finding=E-ABLAUF-01@4,E-AUTOMAT-01@5
(defenum Licht (Ruhig) (Hell))
(defop eins [] -> Float (sequence (stay 1.0)))
(sequence
  (send (+ (eins)
           (let [licht (states (Ruhig) ((Ruhig) (to (Hell) :after 0.05)))] (seconds (state-time licht))))
        -> anzeige))
```

Im Ausdruck eines Warteschritts ([[STEP-16]]) und außerhalb des Ablaufs läuft der Automat, und seine Zeit mit ihm:

```fuga clean value=0.0,0.01666666753590107,0.03333333507180214,0.0
(defenum Licht (Ruhig) (Hell))
(sequence
  (stay (let [licht (states (Ruhig) ((Ruhig) (to (Hell) :after 0.05)))]
          (seconds (state-time licht)))))
```

```fuga clean value=0.0,0.01666666753590107,0.03333333507180214,0.0
(defenum Licht (Ruhig) (Hell))
(sequence
  (let [x 1.0]
    (stay (let [licht (states (Ruhig) ((Ruhig) (to (Hell) :after 0.05)))]
            (* x (seconds (state-time licht)))))))
```

```fuga clean effects=-,-,0.03333333507180214->anzeige,-
(defenum Licht (Ruhig) (Hell))
(let [licht (states (Ruhig) ((Ruhig) (to (Hell) :after 0.05)))]
  (sequence
    (wait 0.03)
    (send (seconds (state-time licht)) -> anzeige)))
```

Steht das `let` im Körper eines Operators und dort in keinem Ablauf, gilt der Satz nicht. Ruft eine Bedingung den Operator auf, ist die Zeit null, und das meldet niemand:

```fuga clean effects=-,2->p,-
(defenum Licht (Ruhig) (Hell))
(defop alter [] -> Duration
  (let [licht (states (Ruhig) ((Ruhig) (to (Hell) :after 0.05)))] (state-time licht)))
(sequence
  (if (> (alter) (seconds 0.01)) (send 1 -> p) (wait 0.02))
  (send 2 -> p))
```

## Modell

```python
def computed_once(place, facts):
    """Does this place stand in a sequence where it computes once, when the sequence comes to it: a let it goes through,
    an action, or a condition it asks (STEP-23)?"""
    return any(what == 'let' and node.path == place or what in (None, 'asked') and lies_in(place, node.path)
               for s, steps in sequences(facts) for what, node in steps)


@rule('STATES-34')
def time_of_a_states_that_stands(facts):
    for node in facts.notes.get('forms', []):
        b = named_states(node, facts) if node.items[0].text == 'state-time' and len(node.items) == 2 else None
        if b and computed_once(b.place, facts):
            yield Finding('E-AUTOMAT-01', node.line, f'{text_of(node)}: der Ablauf rechnet {b.name} nur einmal, und der Automat läuft dort nicht weiter')
```
