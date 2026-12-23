---
type: rule
id: ISLAND-15
title: "Eine Island heißt nicht main oder system"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: E-NAME-05
---
# ISLAND-15 Eine Island heißt nicht `main` oder `system`

> Eine Island heißt nicht `main` oder `system`; sonst meldet der Prüfer `E-NAME-05`.

Aus P1 ([[ADR-0056]]), Satz N23. `main` ist eine eingebaute Island ([[TICK-01]]), `system` ein Ziel von `send` ([[EFFECT-07]], [[PORT-13]]), und Islands werden nach ihrem Namen geordnet ([[ISLAND-25]]). Der Code ist neu.

```fuga finding=E-NAME-05@1
(defisland main :tick 60 :out [(n Int :init 0)] (send 1 -> n))
```

```fuga finding=E-NAME-05@1
(defisland system :tick 60 :out [(n Int :init 0)] (send 1 -> n))
```

Auch `show` ist eine eingebaute Island (kern 7 Nr. 8). `11-zwei-rechner` schreibt `(defisland show :tick 60 :replicate :exact :placement :server …)` und meint damit wohl die eingebaute Island `show` auf dem Server. Ob man `show` so einrichten kann, gehört zu mehreren Rechnern (NL); bis dahin hält das Modell am Kasten `cluster` und gibt kein Urteil:

```fuga clean open=cluster
(defisland show :tick 60 :out [(n Int :init 0)] (send 1 -> n))
```

## Modell

```python
@rule('ISLAND-15')
def island_named_main(facts):
    for node in facts.notes.get('island-names', []):
        name = node.items[1].text
        if name in ('main', 'system'):
            yield Finding('E-NAME-05', node.line, f'eine Island heißt nicht {name}')
```
