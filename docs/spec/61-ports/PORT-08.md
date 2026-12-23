---
type: rule
id: PORT-08
title: "Quellen brauchen keinen Startwert"
status: decided
decisions:
  - "[[ADR-0056]]"
  - "[[ADR-0124]]"
implementation: "kein eigener Code: Was ein Gerät von selbst liefert, bringt seinen Startwert mit (`outputs_named` in [[72-sources]], [[DEVICE-37]]); an einem Eintrag unter `:out` meldet ihn [[PORT-07]] ([[PORT-50]])"
---
# PORT-08 Quellen brauchen keinen Startwert

> `E-PORT-02` gilt nicht für Ports von Deklarationen und Geräten, außer für einen Eintrag unter `:out`.

Aus F5, Antwort A ([[ADR-0056]]), als Satz N12, mit der Ausnahme aus N17 ([[ADR-0124]], Karte 2: „Ein Startwert muss dastehen“); N12 beantwortet NR9 aus `brainstorming/formal.md` mit Nein. Deklarationen und Geräte sind Quellen: „Eine Quelle liefert immer einen Wert, nämlich den letzten, sonst ihren Ersatz (`:else` an der Deklaration oder am Lesen), sonst den neutralen ihres Typs (durchsichtiges Bild, Stille, keine Events).“ (NE1 Punkt 2). Ein Gerät liest ein Programm wie eine Island ([[SRC-02]]), und was es liefert, schreibt das Drehbuch eines Beispiels ([[72-sources]]). Was ein Gerät von selbst liefert, hat einen neutralen Wert; was ein Eintrag unter `:out` nennt, etwa ein Abstand, hat keinen ([[PORT-50]]). Einen Namen, den niemand deklariert, meldet [[PORT-44]].

`36-bedienung` liest das Gerät `tisch` über einen Eingang ohne `:init`; `held` liefert es von selbst ([[DEVICE-32]]):

```fuga clean value=0,0
(Touch tisch)
(defisland bedienung :tick 60
  :in  [(held (List TouchPoint) :from tisch)]
  :out [(anzahl Int :init 0)]
  (send (fold 0 held (fn [n t] (+ n 1))) -> anzahl))
(port bedienung anzahl)
```

Ebenso mit `port`:

```fuga clean value=[],[]
(Touch tisch)
(port tisch held)
```

Ein Eintrag unter `:out` braucht sein `:init`, am Eintrag oder am Leser:

```fuga finding=E-PORT-02@2
(OscIn tisch :port 9000 :out [(druck Float)])
(port tisch druck)
```

```fuga clean value=0.5,0.5
(OscIn tisch :port 9000 :out [(druck Float :init 0.5)])
(port tisch druck)
```
