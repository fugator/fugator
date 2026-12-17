---
type: rule
id: SRC-01
title: "Ein Gerät hat benannte Ausgänge"
status: decided
decisions:
  - "[[ADR-0090]]"
implementation: "`with_sources` in [[72-sources]] gibt jedem Gerät die Ausgänge, die `DEVICES` ([[SRC-03]]) für seine Art nennt, mit ihrem Typ; eine Angabe, die den Typ bestimmt, hat keine Art, die das Modell kennt"
---
# SRC-01 Ein Gerät hat benannte Ausgänge

> Ein Gerät hat benannte Ausgänge; welche und mit welchem Typ, sagt seine Art, auch mit einer Angabe, die den Typ bestimmt.

Aus F1, Antwort A ([[ADR-0090]], Karte K1), als Satz N1, mit `kern.md` 1.4: Geräte sprechen mit Islands „über Ports“. Ein Gerät liest ein Programm wie eine Island: mit `(port g n)` und mit einem Eingang `(n Typ :from g)` ([[SRC-02]]). Welche Arten das Modell kennt, sagt [[SRC-03]]; die anderen bringt das Paket Geräte, und dort hält das Modell am Kasten `sources` an ([[61-ports]]).

Das Gerät `stift` hat den Ausgang `pen`. Ohne Drehbuch liefert es nichts ([[ADR-0091]]), und `main` zählt keine Events:

```fuga clean value=0,0,0
(Pen stift)
(count (port stift pen))
```

Eine Art, die das Modell nicht kennt, und ein Ausgang einer solchen Art halten am Kasten `sources` an:

```fuga open=sources
(MidiIn midi)
(count (port midi noten))
```
