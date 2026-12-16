---
type: rule
id: READ-20
title: "Ein Blatt, das mit einer Ziffer beginnt und keine Zahl ist"
status: decided
diagnostic: E-BLATT-01
decisions:
  - "[[ADR-0071]]"
implementation: "`leaf_no_number` und `leaves_no_numbers` in [[20-expressions]], an `begins_with_digit` ([[READ-08]])"
---
# READ-20 Ein Blatt, das mit einer Ziffer beginnt und keine Zahl ist

> Ein Blatt, das mit einer Ziffer oder mit einem Minus und einer Ziffer beginnt und keine Zahl ist, steht nur, wo eine Deklaration es liest, und ist sonst `E-BLATT-01`.

Der Satz N4 aus [[ADR-0071]]; mit [[READ-21]] beantwortet er [[NR-43]] mit Antwort 2 (Karte 6). Was eine Zahl ist, sagt [[READ-06]]; ein solches Blatt ist auch kein Name ([[READ-08]]). In einem Ausdruck ist es ein Fehler:

```fuga finding=E-BLATT-01@1
(let [t 08:00] 1)
```

Auch in einem Zweig, der nicht läuft ([[IF-03]]):

```fuga finding=E-BLATT-01@1
(if false 08:00 1)
```

Ebenso jedes andere Blatt, das keine der Formen aus [[READ-06]] hat, und eines mit einem Minus davor:

```fuga finding=E-BLATT-01@1
(let [a 1e5] a)
```

```fuga finding=E-BLATT-01@1
(if false -3a 1)
```

Eine Zahl ist kein solches Blatt:

```fuga clean value=1
(if false 800 1)
```

Was eine Deklaration an einem solchen Blatt liest, sagt ihr Kapitel, wenn sie ins Modell kommt. `Rule` aus `korpus/03-foyer` kennt das Modell nicht und hält an ihrem Kopf an (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(Rule :days [:sat :sun] :from 10:00 :to 18:00 :value :open)
```

Auch geschachtelt, wie ein `Key` in der `Timeline` aus `korpus/10-video`:

```fuga clean open=library
(Timeline stueck
  (Track title-opacity
    (Key 00:00:10:00 0.0)))
```

Eine Deklaration `Control` kennt das Modell ([[61-ports]]), aber ihr Kapitel sagt nicht, ob sie an `:default` ein solches Blatt liest. Bis es das sagt, hält das Modell dort an wie an jeder Deklaration (Kasten `library`):

```fuga clean open=library
(Control uhr :default 08:00)
```
