---
type: rule
id: EFFECT-08
title: "Eine Wirkung ist eine Wurzel"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "`rooted` und `waiting` in [[INCR-01]]: Eine Bindung, in der eine Wirkung steht, wartet nicht, auch an `_`; `send` legt seine Wirkung ab, sobald es gerechnet wird ([[62-effects]])"
---
# EFFECT-08 Eine Wirkung ist eine Wurzel

> Eine Wirkung ist eine Wurzel dessen, was gerechnet wird: Sie geschieht, auch wenn niemand ihren Wert braucht, auch in einer Bindung an `_`.

Bestätigt als Z5 ([[ADR-0041]]), aus kern 7 Nr. 13: "Gerechnet wird nur, was in diesem Tick gebraucht wird: Von einer Senke, einer Wirkung oder einer Zelle, die in diesem Tick läuft, führt ein Weg dorthin, der durch keinen inaktiven Zweig geht." Eine Wirkung braucht also niemanden, der ihren Wert liest. Zu `_` sagt ADR-0036: "Ob der Ausdruck gerechnet wird, sagt kern 7 Nr. 13."; 28-ledraum bindet so einen `for-each` an `_`.

Niemand liest `_`. Nach dem Satz sendet das Programm trotzdem in jedem Tick 1 an `p`, und sein Wert ist 2. `_` bindet nichts ([[LET-09]]); das Modell rechnet den Ausdruck dort, weil eine Wirkung darin steht ([[INCR-01]]), und `p` ist ein Ausgang von `main` ([[PORT-32]]):

```fuga clean value=2,2 effects=1->p,1->p
(let [_ (send 1 -> p)]
  2)
```

Rechnet man den Tick ohne den Prüfer, sieht man die Wirkung in jedem Tick:

```pycon
>>> run_ticks(read('(let [_ (send 1 -> p)]\n  2)'), 2)
[(2, [('p', 1, 1)]), (2, [('p', 1, 1)])]
```
