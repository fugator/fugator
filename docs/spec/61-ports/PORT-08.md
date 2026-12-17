---
type: rule
id: PORT-08
title: "Quellen brauchen keinen Startwert"
status: decided
decisions:
  - "[[ADR-0056]]"
implementation: "[[PORT-07]] meldet `E-PORT-02` nur an Wert-Ports von Islands des Programms und von `show`; die einzige Art von Geräten, die das Modell kennt, `Pen`, hat nur einen Event-Port ([[SRC-03]]); an jeder anderen Quelle hält das Modell am Kasten `sources` (`reading_stops` in [[61-ports]])"
---
# PORT-08 Quellen brauchen keinen Startwert

> `E-PORT-02` gilt nicht für Ports von Deklarationen und Geräten.

Aus F5, Antwort A ([[ADR-0056]]), als Satz N12; er beantwortet NR9 aus `brainstorming/formal.md` mit Nein. Deklarationen und Geräte sind Quellen: „Eine Quelle liefert immer einen Wert, nämlich den letzten, sonst ihren Ersatz (`:else` an der Deklaration oder am Lesen), sonst den neutralen ihres Typs (durchsichtiges Bild, Stille, keine Events).“ (NE1 Punkt 2). Ein Gerät, das das Modell kennt, liest ein Programm wie eine Island ([[SRC-02]]), und was es liefert, schreibt das Drehbuch eines Beispiels ([[72-sources]]). Jede andere Quelle hält im Modell am Kasten `sources`: Ein Name, der weder eine Island des Programms noch `show`, ein solches Gerät oder ein Trigger ist, kann ein Gerät einer anderen Art oder eine Deklaration sein ([[PORT-18]]); eine Island eines anderen Moduls des Programms ist eine Island des Programms ([[MOD-14]]), und wo der Name aus einem Modul kommen kann, das nicht im Programm steht, hält das Modell am Kasten `library-modules` ([[70-modules]]).

`36-bedienung` liest das Gerät `tisch` über einen Eingang ohne `:init`. Der Prüfer meldet nichts, und das Modell hält an der Quelle:

```fuga clean open=sources
(defisland bedienung :tick 60
  :in  [(finger (List Int) :from tisch)]
  :out [(m Int :init 0)]
  (send 1 -> m))
(port bedienung m)
```

Ebenso mit `port`:

```fuga clean open=sources
(port tisch finger)
```
