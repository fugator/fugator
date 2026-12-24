---
type: rule
id: SRC-01
title: "Ein Gerät hat benannte Ausgänge"
status: decided
decisions:
  - "[[ADR-0090]]"
implementation: "`with_sources` in [[72-sources]] gibt jedem Gerät die Ausgänge, die `DEVICES` ([[SRC-03]]) für seine Art nennt, mit ihrem Typ; die Einträge, die eine Deklaration selbst nennt, gibt `written_out` in [[86-devices]]"
---
# SRC-01 Ein Gerät hat benannte Ausgänge

> Ein Gerät hat benannte Ausgänge; welche und mit welchem Typ, sagt seine Art, auch mit einer Angabe, die den Typ bestimmt.

Aus F1, Antwort A ([[ADR-0090]], Karte K1), als Satz N1, mit `kern.md` 1.4: Geräte sprechen mit Islands „über Ports“. Ein Gerät liest ein Programm wie eine Island: mit `(port g n)` und mit einem Eingang `(n Typ :from g)` ([[SRC-02]]). Welche Arten das Modell kennt, sagen [[SRC-03]] und [[86-devices]]; an einer Art, die es nicht kennt, hält es an (Kasten `library` in [[20-expressions]]).

Das Gerät `stift` hat den Ausgang `pen`. Ohne Drehbuch liefert es nichts ([[ADR-0091]]), und `main` zählt keine Events:

```fuga clean value=0,0,0
(Pen stift)
(count (port stift pen))
```

Der Ausgang von `MidiIn` heißt `notes` ([[DEVICE-23]]), nicht `noten`:

```fuga finding=E-PORT-03@2
(MidiIn midi)
(count (port midi noten))
```

Mit einer Angabe, die den Typ bestimmt, hier `:out`:

```fuga clean value=3,3
(OscIn sensor :port 9000 :out [(anzahl Int :init 3)])
(port sensor anzahl)
```

An einer Art, die das Modell nicht kennt, hält es an:

```fuga clean open=library
(Tracker kinect)
1
```
