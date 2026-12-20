---
type: rule
id: SRC-22
title: "Ein Eingang an einem Trigger"
status: decided
decisions:
  - "[[ADR-0090]]"
implementation: "`input_source` in [[61-ports]] liest an einem Eingang mit `:from t` und einem Trigger `t` den Ausgang `t` von `show`"
---
# SRC-22 Ein Eingang an einem Trigger

> Ein Eingang `(n (Events Unit) :from t)` mit einem Trigger `t` liest dessen Events.

Aus P6 ([[ADR-0090]]), als Satz N22, mit [[EFFECT-04]]: Die Island `archiv` in 35-speichern liest „die Auslösungen des `Trigger` `sichern` als `(Events Unit)`“. Ein Trigger hat genau einen Ausgang; `:from t` sagt, woher.

```pycon
>>> text = '''(Trigger sichern)
... (defisland archiv :tick 120
...   :in [(jetzt (Events Unit) :from sichern)]
...   (count jetzt))
... ;; @ 1 sichern'''
>>> island_values(text, 'archiv', 4)
[0, 0, 1, 0]
```

```fuga clean value=0,0,1,0
(Trigger sichern)
(defisland archiv :tick 60 :in [(jetzt (Events Unit) :from sichern)] :out [(n Int :init 0)]
  (send (count jetzt) -> n))
(port archiv n)
;; @ 1 sichern
```
