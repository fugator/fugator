---
type: rule
id: INCR-13
title: "Was sich in jedem Tick ändert"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "nf-abschluss.md Abschnitt 5, Punkt 2 (NF Schritt 3, erster Teil, entschieden am 03.12.2026)"
implementation: "`READ_NAMES` und `READING` in [[INCR-09]]: `now`, `random` und `new-id` sind Gelesenes, und ihr Wert ist in jedem Tick ein anderer ([[TIME-03]], [[RAND-01]], [[ID-03]]); für die Raten `TICKING` in [[INCR-28]]; ein `defnative` liest nichts außerhalb seiner Argumente ([[NATIVE-39]])"
---
# INCR-13 Was sich in jedem Tick ändert

> `now`, `random` und `new-id` ändern sich in jedem Tick; nativer Code, der etwas außerhalb seiner Argumente liest, zählt ebenso.

Aus `nf-abschluss.md` Abschnitt 5, Punkt 2, wörtlich; `kern.md` 7 Nr. 14 lässt den zweiten Teil weg (Z2, [[ADR-0085]]). Von Hand: `(for-each [s striche] (wackeln s (seconds now)))` läuft in jedem Tick. `now` ist Gelesenes ([[INCR-09]]), und sein Wert ist in jedem Tick ein anderer ([[TIME-03]]); der Bericht zeigt es:

```pycon
>>> report('(for-each [x [1.0 2.0]] (* x (seconds now)))')
L L L L  (for-each [x [1.0 2.0]] (* x (seconds now)))
L S S S  [1.0 2.0]
```

Der `for-each` ist nicht klein und hat damit die Rate „in jedem Tick“, und `check` gibt dazu den Hinweis aus [[INCR-28]]:

```fuga finding=W-KOSTEN-02@1
(for-each [x [1.0 2.0]] (* x (seconds now)))
```

Ebenso mit `random` und mit `new-id`, auch mit einem Salz, denn beide lesen den Tick ([[RAND-01]], [[ID-03]]):

```fuga finding=W-KOSTEN-02@1
(for-each [x [1 2]] (random x))
```

```fuga finding=W-KOSTEN-02@1
(for-each [x [1 2]] (new-id x))
```

Wer `random` oder `new-id` nicht aufruft, hat ihre Rate nicht: Der Zweig `(random 2)` bindet einen Namen, und im Kopf des Operators steht ein Typ, den es nicht gibt:

```fuga clean value=1
(count [(match 1 (random 2))])
```

```fuga finding=E-TYP-03@1
(defop f [(x (random Int))] -> Int 1)
(count [(f 1)])
```
