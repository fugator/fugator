---
type: rule
id: EFFECT-09
title: "Wann eine Wirkung geschieht"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "noch keine: Das Modell kennt keine Wirkung und hält an ihr an wie an jedem Operator, den es nicht kennt (Kasten `library` in [[20-expressions]])"
---
# EFFECT-09 Wann eine Wirkung geschieht

> Eine Wirkung geschieht in jedem Tick, in dem ihr Kontext läuft, auch wenn sich ihr Wert nicht geändert hat; in einem Zweig, der nicht läuft, geschieht sie nicht, im Körper eines `every-when` nur in Ticks, in denen er läuft.

Bestätigt als Z3, erster Satz ([[ADR-0041]]); den zweiten trägt [[EFFECT-10]]. Aus kern 7 Nr. 17: "Eine Wirkung geschieht in jedem Tick, in dem ihr Kontext läuft; Raten beim Senden gehören NG.", und aus kern 7 Nr. 9: "Wirkungen im Körper geschehen nur, wenn er läuft (E14)." Dass ein Wert gleich bleibt, hält eine Wirkung nicht auf; wie oft gesendet wird, sagen die Raten beim Senden, die zu NG gehören.

Nach dem Satz sendet das Programm in jedem Tick 1 an `p`, obwohl sich der Wert nie ändert. Das Modell hält heute an `send` an:

```fuga clean open=library
(send 1 -> p)
```

In einem Zweig, der nicht läuft, geschieht nichts; das Programm sendet nie:

```fuga clean open=library
(let [an false]
  (if an (send 1 -> p) (nothing)))
```

Der Körper eines `every-when` läuft bei der ersten Aktivierung und in jedem Tick, in dem die Bedingung wahr ist ([[EVERY-02]]). Nach dem Satz sendet das Programm im ersten Tick 1, im zweiten nichts, dann 3, 4 und so fort. Das Modell hält heute an `>` und `send` an:

```fuga clean open=library
(let [n (+ (prev n 0) 1)]
  (every-when (> n 2)
    (send n -> p)))
```
