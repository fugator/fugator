---
type: rule
id: READ-15
title: "Die neueste Fassung von Unicode"
status: decided
decisions:
  - "[[ADR-0098]]"
implementation: "kein eigener Code: `begins_with_other_digit` (READ-13) und `begins_with_other_minus` (READ-22) fragen `str.isdigit` und damit die Fassung, deren Tabellen das Python des Modells mitbringt; `know_digits` (READ-13) hält bei einem Zeichen jenseits von ASCII, das dieses Python nicht drucken kann, beim Kasten `unicode` an"
---
# READ-15 Die neueste Fassung von Unicode

> Welche Zeichen Unicode als Ziffer führt, sagt seine neueste Fassung.

Der Satz aus [[ADR-0098]]. [[READ-13]] nennt keine Fassung von Unicode, [[READ-22]] und [[READ-23]] auch nicht; der Satz stand hier als Auslegung, bis [[ADR-0098]] ihn entschied. „Führt“ steht in der Gegenwart: Es gilt, was Unicode heute als Ziffer führt, und jede neue Fassung kann Zeichen dazunehmen. Adlam, eine Schrift für das Fulfulde, hat eigene Zeichen für 0 bis 9, und Unicode führt sie seit Fassung 9.0 als Ziffer; ein Blatt, das mit einem von ihnen beginnt, ist kein Name:

```fuga finding=E-FORM-03@1
(let [𞥑 1] 2)
```

Das Modell kennt nur die Fassung, deren Tabellen sein Python mitbringt, Python 3.11 etwa Unicode 14.0 und Python 3.13 Unicode 15.1. Ein Zeichen, das diese Fassung nicht kennt, kann in einer neueren als Ziffer geführt sein. Dort hält das Modell beim Kasten `unicode` an ([[10-reading]]), auch bei U+0378, einer Stelle, die die Fassungen von Python 3.11 bis 3.13 frei lassen:

```pycon
>>> read('(f \u0378)')
Traceback (most recent call last):
    ...
NotModelled: unicode: Zeichen U+0378 am Anfang eines Blattes in Zeile 1
```

So hält ein älteres Python an, wo ein neueres urteilt: `(let [𑽐 1] 2)` mit U+11F50, dem Zeichen für 0 der Schrift Kawi, das Unicode seit Fassung 15.0 als Ziffer führt, gibt unter Python 3.12 und 3.13 E-FORM-03; unter Python 3.11 hält das Modell beim Kasten an. Dass eine neuere Fassung ein Zeichen, das das Python des Modells schon kennt, anders führt, nimmt das Modell nicht an. Zwischen Python 3.11 und 3.13 hat das kein Zeichen getan; dazugekommen sind 20 Zeichen, die Python 3.11 noch nicht kannte, die Zeichen für 0 bis 9 der Schriften Kawi und Nag Mundari.

Die andere Lesart war eine feste Fassung, etwa die, die eine Umsetzung von Fuga mitbringt. Dann hinge nicht vom Tag ab, ob ein Blatt ein Name ist, sondern von dieser Fassung, und das Modell bräuchte die Tabellen genau dieser Fassung. Der Unterschied ist klein: Unicode sagt zu, dass die Ziffern der Kategorie Nd in Reihen von zehn kommen und Numeric_Type Digit kein Zeichen mehr neu bekommt ([[ADR-0098]]).
