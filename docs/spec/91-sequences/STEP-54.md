---
type: rule
id: STEP-54
title: "Kein Ablauf in dem, was nur einmal gerechnet wird"
status: decided
decisions:
  - "[[ADR-0134]]"
diagnostic: E-ABLAUF-01
---
# STEP-54 Kein Ablauf in dem, was nur einmal gerechnet wird

> Ebenso meldet der Prüfer `E-ABLAUF-01`, wenn ein Ablauf in einer Bindung, einer Bedingung, einem Gegenstand oder einer Zahl hinter `:times` steht, die ein anderer Ablauf nur bei der Ankunft rechnet; in einem Warteschritt an dieser Stelle darf er stehen.

Aus dem Bau des Pakets ([[ADR-0134]], Nachtrag 4), zu [[STEP-29]]: Auch hier täte er seinen ersten Schritt und nie den zweiten. Dieses `if` nähme immer den zweiten Weg:

```fuga finding=E-ABLAUF-01@2
(sequence
  (if (sequence (repeat (stay false :for 0.03) (stay true :for 0.03)))
    (wait 0.05)
    (wait 0.1)))
```

```fuga finding=E-ABLAUF-01@4
(defop takt [] -> Int
  (sequence (repeat (stay 1 :for 0.05) (stay 0 :for 0.05))))
(sequence
  (let [x (+ (takt) 1)] (wait 0.05) (send x -> p)))
```

Eine Pause an der Bindung `_` wartete nicht; sie gehört als Schritt in den Ablauf ([[STEP-28]]):

```fuga finding=E-ABLAUF-01@3
(defop pause [(t Float)] -> Unit (sequence (wait t)))
(sequence
  (let [_ (pause 0.05)] (wait 0.0) (send 1 -> p)))
```

```fuga clean effects=-,-,-,-,1->p,-
(defop pause [(t Float)] -> Unit (sequence (wait t)))
(sequence
  (pause 0.05) (wait 0.0) (send 1 -> p))
```

Gegenstand und Zahl:

```fuga finding=E-ABLAUF-01@2
(sequence
  (match (sequence (repeat (stay (Some 1) :for 0.03) (stay (None) :for 0.03)))
    ((Some x) (wait 0.05))
    ((None) (nothing))))
```

```fuga finding=E-ABLAUF-01@1
(sequence (repeat :times (sequence (stay 2)) (wait 0.05)))
```

Ein Warteschritt rechnet in jedem Tick, und ein Ablauf in ihm läuft:

```fuga clean effects=-,-,-,1->p,-
(sequence
  (if (wait-for (sequence (stay false :for 0.05) (stay true)) :timeout 1.0)
    (send 1 -> p)
    (nothing)))
```

Ein Warteschritt darf es auch, wenn er falsch geschrieben ist:

```fuga finding=E-FORM-03@2
(sequence
  (when (wait-for (sequence (stay false :for 0.05) (stay true)) :timout 1.0)
    (send 1 -> p)))
```

Und in einem `if`, dem ein Teil fehlt, ist es derselbe Fehler, welcher Teil auch immer es ist ([[FIND-09]]):

```fuga finding=E-ABLAUF-01@1,E-FORM-02@1
(sequence (if (< 1 2) (send (sequence (stay 1)) -> p)))
```

## Modell

```python
@rule('STEP-54')
def sequence_asked_once(facts):
    for s, steps in sequences(facts):
        for what, node in steps:
            if what == 'asked' and holds_sequence(node, facts):
                yield Finding('E-ABLAUF-01', node.line, f'der Ablauf rechnet {text_of(node)} nur einmal; der Ablauf darin liefe nicht weiter')
```
