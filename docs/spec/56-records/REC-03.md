---
type: rule
id: REC-03
title: "Ein Feld mit Funktionstyp"
status: proposed
decisions:
  - "[[ADR-0036]]"
  - "[[ADR-0063]]"
implementation: "`build_record` in [[56-records]]; den Befund gibt [[FN-27]]"
---
# REC-03 Ein Feld mit Funktionstyp

> Ein Feld mit Funktionstyp darf in `defrecord` stehen; ein Fehler ist erst, einen solchen Record im Code zu bauen.

Bestätigt als Z3 ([[ADR-0036]]), nach dem Nachtrag zu kern 1.4: "Ein Record-Typ mit einem Funktionsfeld lässt sich nur in einer Deklaration bauen." Der zweite Satz von Z3 sagt, dass der Fehlerfall F68 der Probe (`probe/v2/neu/fehler/F68-funktionstyp-im-record.fuga`) den Fehler schon am `defrecord` meldet und irrt; die Datei bleibt, wie sie ist. Der Record allein ist gültig, und der Wert ist 1:

```fuga clean value=1
(defrecord Regel (id Int) (f (Fn [Float] Float)))
1
```

Ihn im Code zu bauen ist ein Fehler:

```fuga finding=E-FUNKTION-02@2
(defrecord Regel (id Int) (f (Fn [Float] Float)))
(let [r (Regel :id 1 :f (fn [v] v))]
  r.id)
```
