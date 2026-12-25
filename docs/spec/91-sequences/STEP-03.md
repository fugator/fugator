---
type: rule
id: STEP-03
title: "Wo ein Schritt steht"
status: decided
decisions:
  - "[[ADR-0134]]"
diagnostic: E-ABLAUF-01
---
# STEP-03 Wo ein Schritt steht

> Ein Warteschritt, ein `repeat` und ein `together` stehen als Schritt eines Ablaufs, ein Warteschritt auch als Ausdruck einer Bindung, als Bedingung eines `if` oder `when` oder als Gegenstand eines `match`, wenn dieses `let`, `if`, `when` oder `match` selbst ein Schritt ist; anderswo meldet der Prüfer `E-ABLAUF-01`.

S3 des Pakets ([[ADR-0134]], R4). Außerhalb eines Ablaufs, und in einer Handlung:

```fuga finding=E-ABLAUF-01@1
(+ 1 (wait 1.0))
```

```fuga finding=E-ABLAUF-01@1
(sequence (send (+ 1 (wait 1.0)) -> p))
```

```fuga finding=E-ABLAUF-01@1
(repeat (nothing))
```

```fuga finding=E-ABLAUF-01@1,E-ABLAUF-01@1
(together (wait 1.0) (nothing))
```

Als Ausdruck einer Bindung, als Bedingung und als Gegenstand steht einer richtig:

```fuga clean effects=-,-,-,7->p
(let [n (+ (prev n -1) 1)]
  (sequence
    (let [x (wait-for (if (= n 3) (Some 7) (None)))]
      (send x -> p))))
```

```fuga clean effects=-,-,1->p,-
(let [n (+ (prev n -1) 1)]
  (sequence
    (when (wait-for (= n 2) :timeout 1.0)
      (send 1 -> p))))
```

```fuga clean effects=-,-,2->p,-
(let [n (+ (prev n -1) 1)]
  (sequence
    (match (wait-for (if (= n 2) (Some 2) (None)))
      (x (send x -> p)))))
```

Tiefer in der Bedingung steht er nicht mehr richtig, und ebenso wenig in einem `let`, das selbst kein Schritt ist, sondern in einem `stay` steht:

```fuga finding=E-ABLAUF-01@2
(let [n (+ (prev n -1) 1)]
  (sequence (if (not (wait-for (= n 2) :timeout 1.0)) (nothing) (nothing))))
```

```fuga finding=E-ABLAUF-01@1
(sequence (stay (let [x (wait 1.0)] (nothing))))
```

Als Anzahl eines `repeat` steht auch keiner:

```fuga finding=E-ABLAUF-01@1
(sequence (repeat :times (wait-for (Some 2)) (wait 0.0)))
```

Was in einem Schritt am falschen Ort steht, prüft `check` trotzdem, und eine Folge des ersten Fehlers meldet er nicht:

```fuga finding=E-ABLAUF-01@1,E-TYP-09@2
(+ 1 (repeat
  (+ 1 true)))
```

```fuga finding=E-ABLAUF-01@1,E-AUFRUF-02@1
(wait None)
```

```fuga finding=E-ABLAUF-01@1,E-AUFRUF-02@1
(repeat None)
```

Fehlt dem `if`, dem `when` oder dem `repeat`, in dem er steht, ein Teil, meldet der Prüfer nur das; der Schritt steht dort richtig ([[FIND-09]]), ebenso in einem `cond` ([[COND-05]]):

```fuga finding=E-FORM-02@2
(let [n (+ (prev n -1) 1)]
  (sequence (if (wait-for (= n 2) :timeout 1.0) (let [_ (wait 1.0)] (nothing)))))
```

```fuga finding=E-AUFRUF-01@2
(let [n (+ (prev n -1) 1)]
  (sequence (when (wait-for (= n 2) :timeout 1.0))))
```

```fuga finding=E-FORM-03@1
(sequence (repeat :times (wait 1.0)))
```

```fuga finding=E-FORM-03@1
(sequence (repeat :until 3 (wait 1.0)))
```

Fehlt vorn etwas, weiß der Prüfer nicht, welcher Teil welcher ist, und auch ein Schritt an der ersten Stelle steht richtig:

```fuga finding=E-FORM-02@1
(sequence (if (do (wait 0.05) (send 1 -> p)) (nothing)))
```

Tiefer in der Bedingung steht er auch dort falsch, und ein `if`, das kein Schritt ist, macht ihn nicht richtig:

```fuga finding=E-ABLAUF-01@1,E-FORM-02@1
(sequence (if (not (wait 1.0)) (nothing)))
```

```fuga finding=E-ABLAUF-01@1,E-FORM-02@1
(+ 1 (if (wait 1.0) 2))
```

Eine Klammer, die nicht mit einem Namen beginnt, kennt das Modell auch als Schritt nicht (Kasten `values` in [[20-expressions]]):

```fuga clean open=values
(sequence ())
```

```fuga clean open=values
(sequence ((wait 1.0)))
```

## Modell

```python
@rule('STEP-03')
def step_elsewhere(facts):
    standing = [node for s, steps in sequences(facts) for what, node in steps if what != 'asked']
    for key in ('waiting-steps', 'repeat', 'together'):
        for node in facts.notes.get(key, []):
            if not any(node is step for step in standing):
                yield Finding('E-ABLAUF-01', node.line, f'{node.items[0].text} steht nicht, wo ein Ablauf einen Schritt hat')
```
