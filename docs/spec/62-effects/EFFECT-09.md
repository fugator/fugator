---
type: rule
id: EFFECT-09
title: "Wann eine Wirkung geschieht"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "kein eigener Code: Der Tick rechnet nur den Zweig, der läuft ([[IF-02]], [[EFFECT-18]]), und den Körper eines `every-when` nur, wenn er läuft ([[EVERY-02]]); `send` legt seine Wirkung in jedem Tick ab, in dem es gerechnet wird ([[62-effects]])"
---
# EFFECT-09 Wann eine Wirkung geschieht

> Eine Wirkung geschieht in jedem Tick, in dem ihr Kontext läuft, auch wenn sich ihr Wert nicht geändert hat; in einem Zweig, der nicht läuft, geschieht sie nicht, im Körper eines `every-when` nur in Ticks, in denen er läuft.

Bestätigt als Z3, erster Satz ([[ADR-0041]]); den zweiten trägt [[EFFECT-10]]. Aus kern 7 Nr. 17: "Eine Wirkung geschieht in jedem Tick, in dem ihr Kontext läuft; Raten beim Senden gehören NG.", und aus kern 7 Nr. 9: "Wirkungen im Körper geschehen nur, wenn er läuft (E14)." Dass ein Wert gleich bleibt, hält eine Wirkung nicht auf; wie oft gesendet wird, sagen die Raten beim Senden, die zu NG gehören.

Nach dem Satz sendet das Programm in jedem Tick 1 an `p`, obwohl sich der Wert nie ändert. Ob `main` einen Port `p` hat, den niemand deklariert, ist offen, und dort hält das Modell an (Kasten `main-ports` in [[62-effects]]):

```fuga clean open=main-ports
(send 1 -> p)
```

```pycon
>>> run_ticks(read('(send 1 -> p)'), 3)
[((), [('p', 1, 1)]), ((), [('p', 1, 1)]), ((), [('p', 1, 1)])]
```

In einem Zweig, der nicht läuft, geschieht nichts; das Programm sendet nie:

```fuga clean open=main-ports
(let [an false]
  (if an (send 1 -> p) (nothing)))
```

Der Körper eines `every-when` läuft bei der ersten Aktivierung und in jedem Tick, in dem die Bedingung wahr ist ([[EVERY-02]]). Nach dem Satz sendet das Programm im ersten Tick 1, im zweiten nichts, dann 3, 4 und so fort. Das Modell hält an `>` an, das es nicht kennt, und am Ziel:

```fuga clean open=library
(let [n (+ (prev n 0) 1)]
  (every-when (> n 2)
    (send n -> p)))
```

Mit `<`, das das Modell kennt, rechnet der Tick ohne den Prüfer, was der Satz sagt:

```pycon
>>> run_ticks(read('(let [n (+ (prev n 0) 1)]\n  (every-when (< 2 n)\n    (send n -> p)))'), 4)
[((), [('p', 1, 3)]), ((), []), ((), [('p', 3, 3)]), ((), [('p', 4, 3)])]
```
