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

Welche Interfaces außer `Eq` zur festen Menge gehören und was `derive` für sie schreibt, sagt die Bibliothek (NM); dort hält das Modell an:

```fuga clean open=library
(defrecord Look (hell Float))
(derive Lerp Look)
```

Ebenso an mehreren Interfaces in einem `derive`, wie `(derive Eq Hash Besuch)` in `31-daten`, und an `=` des Typs, dem es sie gibt ([[ADR-0063]]):

```fuga clean open=library
(defrecord B (n Int))
(derive Eq Hash B)
(= (B :n 1) (B :n 1))
```

Ebenso an `derive Eq` für einen Typ, der kein Record ist und kein `=` hat, wie `Unit` ([[IFACE-12]]); was es dort schreibt, weiß nur die Bibliothek:

```fuga clean open=library
(derive Eq Unit)
```
