---
type: rule
id: EFFECT-08
title: "Eine Wirkung ist eine Wurzel"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "noch keine: Das Modell kennt keine Wirkung und hält an ihr an wie an jedem Operator, den es nicht kennt (Kasten `library` in [[20-expressions]])"
---
# EFFECT-08 Eine Wirkung ist eine Wurzel

> Eine Wirkung ist eine Wurzel dessen, was gerechnet wird: Sie geschieht, auch wenn niemand ihren Wert braucht, auch in einer Bindung an `_`.

Bestätigt als Z5 ([[ADR-0041]]), aus kern 7 Nr. 13: "Gerechnet wird nur, was in diesem Tick gebraucht wird: Von einer Senke, einer Wirkung oder einer Zelle, die in diesem Tick läuft, führt ein Weg dorthin, der durch keinen inaktiven Zweig geht." Eine Wirkung braucht also niemanden, der ihren Wert liest. Zu `_` sagt ADR-0036: "Ob der Ausdruck gerechnet wird, sagt kern 7 Nr. 13."; 28-ledraum bindet so einen `for-each` an `_`.

Niemand liest `_`. Nach dem Satz sendet das Programm trotzdem in jedem Tick 1 an `p`, und sein Wert ist 2. Das Modell hält heute schon an `_` an der Stelle eines Namens an, an der offenen Frage [[NR-30]], und kommt nicht bis zu `send`:

```fuga clean open=NR-30
(let [_ (send 1 -> p)]
  2)
```
