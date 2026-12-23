---
type: rule
id: IFACE-07
title: "`derive` schreibt eine Instanz"
status: decided
decisions:
  - "[[ADR-0063]]"
implementation: "`declare_derives` in [[59-interfaces]]"
---
# IFACE-07 `derive` schreibt eine Instanz

> `derive` ist eine Umschreibung auf `instance`, feldweise, für eine feste Menge von Interfaces der Bibliothek (`Lerp`, `Eq`, `Hash`, `Ord`, …).

Z1.25 ([[ADR-0063]]), K5 in `kern.md` ohne die Auszeichnung in Fett. Die Regel nennt `kern.md` nicht unter `source`, weil die Prüfung des Wortlauts den Satz mit den Sternen nicht fände; [[ADR-0063]] zitiert ihn mit seiner Stelle. Als Umschreibung auf `instance` ist `derive` eine Definition und gehört nicht zu `main` ([[TICK-03]]). Für `Eq` gibt `derive` einem Record `=` ([[IFACE-14]]); der Wert ist `true`:

```fuga clean value=true
(defrecord Dot (id Int) (x Float))
(derive Eq Dot)
(= (Dot :id 1 :x 0.5) (Dot :id 1 :x 0.5))
```

Welche Interfaces zur festen Menge gehören, sagt [[IFACE-19]], und was `derive` für `Ord`, `Hash` und `Lerp` schreibt, [[IFACE-23]] bis [[IFACE-28]]:

```fuga clean value=0.5
(defrecord Look (hell Float))
(derive Lerp Look)
(let [l (lerp (Look :hell 0.0) (Look :hell 1.0) 0.5)] l.hell)
```

Mehrere Interfaces in einem `derive`, wie `(derive Eq Hash Besuch)` in `31-daten`, schreiben jedes seine Instanz ([[IFACE-20]]):

```fuga clean value=true
(defrecord B (n Int))
(derive Eq Hash B)
(= (B :n 1) (B :n 1))
```

Feldweise heißt: für einen Typ mit Feldern. `derive Eq` für einen Typ, der weder Record noch Enum ist und kein `=` hat, wie `Unit` ([[IFACE-12]]), ist ein Fehler:

```fuga finding=E-TYP-12@1
(derive Eq Unit)
```
