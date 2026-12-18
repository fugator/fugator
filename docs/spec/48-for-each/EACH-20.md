---
type: rule
id: EACH-20
title: "Welche Werte Schlüssel sind"
status: dropped
source: "kern 4.5 Nr. 3 (E3)"
decisions:
  - "[[ADR-0052]]"
implementation: "`key` und `is_key` in [[54-types]], die Schlüssel eines Laufs in [[48-for-each]]"
---
# EACH-20 Welche Werte Schlüssel sind

> Schlüssel sind Ganzzahl, String, `Id` oder Enum.

Die Regel ist mit [[ADR-0080]] (Karte 4) weggefallen: [[EACH-21]] sagt, was ein Schlüssel ist, und [[EACH-24]], wann ein Enum einer ist (P5 in [[ADR-0052]]: „Verengt kern 4.5 Nr. 3“). Ihre Beispiele, die dort noch fehlten, und ihr Code stehen jetzt dort; was hier folgt, steht als Zeugnis, und das Modell lädt es nicht mehr.

Der erste Satz von kern 4.5 Nr. 3, wörtlich ([[ADR-0052]], Z15). Mit einer Ganzzahl als Schlüssel hat jeder Wert hinter `:key` seinen eigenen Zustand:

```fuga clean value=[5|6],[10|12],[15|18]
(for-each [x [5 6] :key x]
  (let [n (+ (prev n 0) x)] n))
```

Mit einem String ebenso; hier haben beide Elemente den Schlüssel `"a"`, und jedes hat einen eigenen Zustand nach seinem Rang ([[EACH-28]]):

```fuga clean value=[5|6],[10|12],[15|18],[20|24]
(for-each [x [5 6] :key "a"]
  (let [n (+ (prev n 0) x)] n))
```

Ein Enum kommt aus `defenum` ([[ENUM-01]]); hier hat jedes Element seinen eigenen Fall als Schlüssel:

```fuga clean value=[5|6],[10|12],[15|18],[20|24]
(defenum Seite (Links) (Rechts))
(for-each [x [5 6] :key (if (< x 6) (Links) (Rechts))]
  (let [n (+ (prev n 0) x)] n))
```

Eine `Id` kommt aus der Bibliothek, etwa aus `new-id`; daran hält das Modell an (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(for-each [x [5 6] :key (new-id x)]
  (let [n (+ (prev n 0) x)] n))
```

Dass nur diese Typen Schlüssel sind, sagen [[EACH-21]] und [[EACH-22]], wann ein Enum einer ist, [[EACH-24]].

