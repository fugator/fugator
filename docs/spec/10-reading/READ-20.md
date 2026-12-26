---
type: rule
id: READ-20
title: "Ein Blatt, das mit einer Ziffer beginnt und kein Wert ist"
status: decided
diagnostic: E-BLATT-01
decisions:
  - "[[ADR-0071]]"
  - "[[ADR-0133]]"
implementation: "`leaf_no_number` und `leaves_no_numbers` in [[20-expressions]], an `begins_with_digit` ([[READ-08]])"
---
# READ-20 Ein Blatt, das mit einer Ziffer beginnt und kein Wert ist

> Ein Blatt, das mit einer Ziffer oder mit einem Minus und einer Ziffer beginnt und weder eine Zahl noch eine Uhrzeit noch ein Tag ist, steht nur, wo eine Deklaration es liest, und ist sonst `E-BLATT-01`.

Der Satz N4 aus [[ADR-0071]], der mit [[READ-21]] [[NR-43]] mit Antwort 2 beantwortet (Karte 6), im Wortlaut aus [[ADR-0133]] (Karte 3): Seit `18:30` und `2026-12-24` Werte sind, nennt er sie neben der Zahl. Was eine Zahl ist, sagt [[READ-06]], was eine Uhrzeit und ein Tag ist, [[TIME-27]] und [[TIME-28]]; ein solches Blatt ist auch kein Name ([[READ-08]]). In einem Ausdruck ist es ein Fehler, hier ein Takt und ein Timecode mit Bildern:

```fuga finding=E-BLATT-01@1
(let [t 2/60] 1)
```

Auch in einem Zweig, der nicht läuft ([[IF-03]]):

```fuga finding=E-BLATT-01@1
(if false 00:03:20:00 1)
```

Ebenso jedes andere Blatt, das keine der Formen aus [[READ-06]] hat, und eines mit einem Minus davor:

```fuga finding=E-BLATT-01@1
(let [a 1e5] a)
```

```fuga finding=E-BLATT-01@1
(if false -3a 1)
```

Eine Zahl, eine Uhrzeit und ein Tag sind keine solchen Blätter; eine Uhrzeit, die es nicht gibt, ist eines:

```fuga clean value=1
(if false 800 1)
```

```fuga clean value=1
(let [t 08:00 d 2026-12-24] 1)
```

```fuga finding=E-BLATT-01@1
(let [t 24:00] 1)
```

Was eine Deklaration an einem solchen Blatt liest, sagt ihr Kapitel, wenn sie ins Modell kommt. `Rule` aus `korpus/03-foyer` kennt das Modell nicht und hält an ihrem Kopf an (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(Rule :days [:sat :sun] :from 10:00 :to 18:00 :value :open)
```

Auch geschachtelt, wie dort in ihrem `Schedule`:

```fuga clean open=library
(Schedule Betrieb
  (Rule :days [:sat :sun] :from 10:00 :to 18:00 :value :open))
```

Eine `Timeline` kennt das Modell, und an der Stelle einer Zeit liest sie `m:ss` ([[LINE-03]], [[LINE-04]]).

Eine Deklaration `Control` kennt das Modell ([[61-ports]]), aber ihr Kapitel sagt nicht, ob sie an `:default` ein solches Blatt liest. Bis es das sagt, hält das Modell dort an wie an jeder Deklaration (Kasten `library`):

```fuga clean open=library
(Control takt :default 2/60)
```
