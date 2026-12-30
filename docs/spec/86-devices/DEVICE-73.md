---
type: rule
id: DEVICE-73
title: "Die Bild-Ausgänge einer Venue"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`for_pictures` in [[DEVICE-72]]"
---
# DEVICE-73 Die Bild-Ausgänge einer Venue

> Die Bild-Ausgänge eines Programms mit einer `Venue` sind die `Output`, die sie nennt.

Satz N73 zu F5 ([[ADR-0124]]). Ein `NdiOut` kommt dazu ([[NDI-09]]).

```fuga clean value=() effects=1x1[1.0]->wand size=1x1
(Venue Foyer (Output wand :display 1) (Output boden :display 2))
(output wand (generate (rel 1.0) (fn [p] 1.0)))
```
```fuga finding=E-PORT-04@2 size=1x1
(Venue Foyer (Output wand :display 1))
(output main (generate (rel 1.0) (fn [p] 1.0)))
```

Was eine `Venue` sonst sagt, etwa ihre Lampen oder wie ein Bild verzerrt wird, kennt das Modell nicht (Kasten `library` in [[20-expressions]]), und auch nicht, was zwei `Venue` in einem Programm bedeuten; das bringt das Paket zur Show-Engine:

```fuga open=library size=1x1
(Venue Foyer (Output wand :display 1 :warp "wand.json"))
(output wand (generate (rel 1.0) (fn [p] 1.0)))
```
```fuga open=library size=1x1
(Venue Foyer (Output wand :display 1) (Speaker links))
(output wand (generate (rel 1.0) (fn [p] 1.0)))
```
```fuga open=library
(Venue)
```
```fuga open=library size=1x1
(Venue Foyer (Output wand :display 1))
(Venue Saal (Output wand :display 1))
(output wand (generate (rel 1.0) (fn [p] 1.0)))
```
