---
type: rule
id: COLL-70
title: "Eine Seq nur in einem Zweig"
status: proposed
decisions:
  - "[[ADR-0129]]"
implementation: "Following und seq_ways in [[64-collections]]; geprüft in [[COLL-13]], [[COLL-65]], [[GPU-41]] und [[GPU-63]]."
---
# COLL-70 Eine `Seq` nur in einem Zweig

> Kommt an einer Stelle je nach Zweig eine `Seq` oder eine Liste an, ist dort ein Fehler, was an einer von beiden ein Fehler ist.

Satz N16 ([[ADR-0129]]), ohne eigene Karte; er folgt [[IF-03]]: Der Prüfer meldet einen Fehler auch in dem Zweig, der nicht läuft.

```fuga finding=E-SAMMLUNG-08@1
(append (if false (range 3) [1]) [2])
```

```fuga finding=E-SAMMLUNG-06@2
(defenum Quelle (Folge) (Werte))
(for-each [x (match (Werte) ((Folge) (range 2)) ((Werte) [5 6])) :key x] (prev x 0))
```

Der Zustand eines `fold` ist im ersten Schritt sein Startwert und danach, was der Delegate gibt; hier ist er zuerst eine `Seq`:

```fuga finding=E-SAMMLUNG-08@1
(fold (range 3) [1 2] (fn [a x] (append a [x])))
```

```fuga clean value=[0|1|2]
(fold (list Int) (range 3) (fn [a x] (append a [x])))
```

Was an beiden erlaubt ist, bleibt es:

```fuga clean value=3
(count (if true (range 3) [1]))
```
