---
type: rule
id: STEP-21
title: "Hinter dem Ende"
status: decided
decisions:
  - "[[ADR-0134]]"
diagnostic: W-HINWEIS-27
---
# STEP-21 Hinter dem Ende

> Folgt auf `(stay k)` oder ein `repeat` ohne `:times` noch ein Schritt, gibt `check` den Hinweis `W-HINWEIS-27`.

S21 des Pakets ([[ADR-0134]], Karte 1), mit der Nummer aus Nachtrag 1. Wer `:until` vergisst, bleibt für immer stehen:

```fuga finding=W-HINWEIS-27@2 value=1,1,1,1
(sequence (stay 1)
          (stay 2))
```

```fuga finding=W-HINWEIS-27@2
(sequence (repeat (send 1 -> p) (wait 0.05))
          (send 2 -> p))
```

Hinter einem Schritt, der endet, steht zu Recht einer:

```fuga clean effects=1->p,1->p,2->p,-
(sequence (repeat :times 2 (send 1 -> p) (wait 0.0)) (send 2 -> p))
```

Ob einer nicht endet, sieht der Prüfer auch durch `let`, `do`, `if`, `when`, `match`, `repeat :times` und `together` hindurch: Er endet nicht, wenn das auf jedem Weg gilt, an einem `together`, wenn es für einen Teil gilt. Endet er nur auf einem Weg nicht, gibt es keinen Hinweis:

```fuga finding=W-HINWEIS-27@3
(let [n (+ (prev n -1) 1)]
  (sequence (if (< n 1) (stay 1) (stay 2))
          (stay 3)))
```

```fuga clean value=1,1,1,1
(let [n (+ (prev n -1) 1)]
  (sequence (if (< n 1) (stay 1) (stay 2 :for 0.05)) (stay 3)))
```

```fuga finding=W-HINWEIS-27@2
(sequence (together (repeat (wait 0.05)) (wait 0.05))
          (send 1 -> p))
```

```fuga finding=W-HINWEIS-27@2
(sequence (do (repeat (wait 0.05))
              (send 1 -> p)))
```

Ein Schritt, der dauert, endet nicht, wenn sein Ablauf nicht endet; dessen Schritte stehen an seiner Stelle ([[STEP-28]]):

```fuga finding=W-HINWEIS-27@4
(defop puls [] -> Unit
  (sequence (repeat (wait 0.05))))
(sequence (puls)
          (send 2 -> p))
```

```fuga finding=W-HINWEIS-27@2
(sequence (reset-when false (sequence (repeat (wait 0.05))))
          (send 2 -> p))
```

Ruft ein Operator sich selbst, sieht der Prüfer nur seine anderen Schritte:

```fuga finding=E-REKURSION-01@2
(defop kreis [] -> Unit
  (sequence (wait 0.05) (kreis)))
(sequence (kreis) (send 2 -> p))
```

Der Hinweis steht einmal, an dem Schritt gleich dahinter.

Von einem Schritt, der falsch geschrieben ist, sagt der Prüfer nicht, dass er nicht endet ([[FIND-12]]):

```fuga finding=E-FORM-03@1
(sequence (stay 1 :fro 0.05) (stay 2))
```

## Modell

```python
@rule('STEP-21')
def behind_the_end(facts):
    for s, steps in sequences(facts):
        for series in [s.items[1:]] + [way for what, node in steps for way in ((ways(node, facts) or ((), ()))[1] if what not in ('waits', 'lasts', None) else ())]:
            for step, following in zip(series, series[1:]):
                if never_ends(written_out(step, facts), facts, False):
                    yield Finding('W-HINWEIS-27', following.line, f'hierher kommt der Ablauf nie: {text_of(step)} endet nicht')
```
