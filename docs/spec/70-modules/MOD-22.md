---
type: rule
id: MOD-22
title: "Groß oder klein zählt hinter dem /"
status: decided
decisions:
  - "[[ADR-0073]]"
implementation: "`meaning` in [[70-modules]] schreibt `x/name` auf den Namen von `name` im Programm um; ob er groß geschrieben ist, sehen die Kapitel danach an diesem Namen; einen, den der Leser nicht umschreiben kann, liest die Typprüfung nicht (`WAITING_TYPES` in [[MOD-23]])"
---
# MOD-22 Groß oder klein zählt hinter dem /

> Ob ein Name mit Vorsatz groß- oder kleingeschrieben ist, zählt nach dem Teil hinter dem `/`.

N22 zu F6, Karte 6 ([[ADR-0073]]).

`fa/Farbe` ist an der Stelle eines Typs ein Typ, nicht eine Typvariable ([[TYPE-08]]), und `(fa/Rot)` ein Fall:

```fuga clean value=1
(module haupt)
(use farben :as fa)
(defrecord Lampe (c fa/Farbe))
(let [l (Lampe :c (fa/Rot))] 1)
;; ---
(module farben)
(defenum Farbe (Rot) (Blau))
```

Der Leser schreibt `fa/Farbe` auf den Namen des Enums im Programm um ([[70-modules]]); der beginnt wie der Teil hinter dem `/`.

Ein Typ mit Vorsatz aus einem Modul, das nicht im Programm steht, ist nicht bestimmt, wie der Name selbst ([[MOD-21]]):

```fuga clean open=library-modules
(module haupt)
(use core :as c)
(defrecord Lampe (f c/Farbe))
1
```

Trägt `farben` keinen Typ `Nichts`, meldet der Prüfer nur den Namen ([[MOD-23]]), nicht den Typ dazu:

```fuga finding=E-NAME-07@3
(module haupt)
(use farben :as fa)
(defrecord Lampe (c fa/Nichts))
1
;; ---
(module farben)
(defenum Farbe (Rot))
```
