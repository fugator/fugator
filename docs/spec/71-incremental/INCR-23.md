---
type: rule
id: INCR-23
title: "Die Rechnung einer Zelle bleibt stehen"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 17"
implementation: "`letter` in [[INCR-06]]: Was eine Zelle enthält, läuft mit seinem Kontext; was ihr den neuen Wert gibt, ohne selbst eine zu enthalten, hat seine Zeichen wie jeder andere Ausdruck"
---
# INCR-23 Die Rechnung einer Zelle bleibt stehen

> Zustand läuft mit seinem Kontext (4.1 Nummer 6); die Rechnung, die einer Zelle ihren neuen Wert gibt, bleibt stehen wie jede andere, wenn sich an ihren Eingängen nichts geändert hat.

Der erste Satz von kern 7 Nr. 17 nach der Überschrift, wörtlich ([[ADR-0085]]); den ersten Teil sagt [[PREV-03]] (Z3). Zu den Eingängen der Rechnung gehört der vorige Wert der Zelle, wo sie ihn liest (`nf-abschluss.md` Punkt 7, P4). Der Startwert wird nur gebraucht, wenn ein Leser keinen vorigen Wert findet ([[PREV-06]], P11); danach ist der Wert der Zelle in jedem Tick bitweise derselbe, und der `fold` steht:

```fuga clean value=12,12,12,12
(let [xs (prev xs (for-each [i [1 2 3]] (* i 2)))]
  (fold 0 xs (fn [a x] (+ a x))))
```

```pycon
>>> report('''(let [xs (prev xs (for-each [i [1 2 3]] (* i 2)))]
...   (fold 0 xs (fn [a x] (+ a x))))''')
L - - -  (for-each [i [1 2 3]] (* i 2))
L - - -  [1 2 3]
L S S S  (fold 0 xs (fn [a x] (+ a x)))
```

Die Rechnung, die der Zelle `s` ihren neuen Wert gibt, enthält den `fold`; er hängt nur an Literalen und steht:

```pycon
>>> report('(let [s (+ (prev s 0) (fold 0 [1 2 3] (fn [a x] (+ a x))))] s)')
L S S S  (fold 0 [1 2 3] (fn [a x] (+ a x)))
L S S S  [1 2 3]
```
