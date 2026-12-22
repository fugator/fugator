---
type: rule
id: TEXT-31
title: "Die Fassung von Unicode"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "`known` in [[82-text]]"
---
# TEXT-31 Die Fassung von Unicode

> Was die Operatoren für Text von Unicode nehmen, sagt seine neueste Fassung.

Satz N21 zu P5 und Karte 4 ([[ADR-0112]]), wie [[READ-15]] für die Ziffern. Mit einer neuen Fassung kann ein neues Emoji 1 statt 2 zählen; eine gebaute Engine trägt genau eine, und dort hält [[ZS-10]].

Das Modell kennt nur die Fassung, deren Tabellen sein Python mitbringt. Ein Zeichen, das diese Fassung nicht kennt, kann in einer neueren eine Großschreibung haben oder sich anhängen; dort hält das Modell am Kasten `unicode` in [[10-reading]] an:

```pycon
>>> run_program(read('(upper "a\u0378")'), 1)
Traceback (most recent call last):
NotModelled: unicode: Zeichen U+0378 im Text in Zeile 1
>>> run_program(read('(graphemes "a\u0378")'), 1)
Traceback (most recent call last):
NotModelled: unicode: Zeichen U+0378 im Text in Zeile 1
```

Wo ein Operator Unicode nicht fragt, stört das Zeichen nicht:

```pycon
>>> run_program(read('(count (split "a\u0378;b" ";"))'), 1)
[2]
```
