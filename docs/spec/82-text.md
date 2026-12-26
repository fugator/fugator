---
type: chapter
title: "Bibliothek, Teil 2: Text"
status: draft
date: 2026-12-22
needs:
  - "[[59-interfaces]]"
  - "[[66-gpu]]"
  - "[[70-modules]]"
  - "[[71-incremental]]"
  - "[[73-library]]"
  - "[[74-time]]"
---
# Bibliothek, Teil 2: Text

Das Kapitel bringt aus dem Paket „Text und Daten“ ([[ADR-0112]]), was aus Werten Text macht (`str`, `format`), was an einem Text rechnet (`upper`, `lower`, `trim`, `join`, `split`, `starts-with?`, `chars`, `graphemes`, `drop-last-grapheme`), was aus einem Text eine Zahl liest (`parse-int`, `parse-float`), und wann zwei Texte gleich sind und welcher vorn steht. Paare, Maps und Listen stehen in [[85-data]]; die ersten fünf Regeln gelten für beide Kapitel.

Ein Name dieses Kapitels ist ein Name wie die aus [[73-library]]: Bindet ein `let` oder ein Parameter ihn, ist der Aufruf der Aufruf ihres Werts ([[LET-08]]); nimmt er eine andere Zahl von Argumenten, als seine Regel sagt, ist es `E-AUFRUF-01` ([[DEFOP-34]]). Einen Text zu bauen oder zu durchsuchen ist nie klein ([[INCR-07]], [[INCR-15]]): Er bleibt stehen, solange seine Eingänge gleich sind. Das gilt auch für `format-time`, `parse-time`, `parse-date` und `parse-wall-time` ([[TIME-44]], [[TIME-42]]).

```python
LOOPS.extend(('str', 'format', 'upper', 'trim', 'join', 'split', 'parse-int', 'parse-float', 'graphemes', 'drop-last-grapheme', 'chars',
              'starts-with?', 'lower', 'format-time', 'parse-time', 'parse-date', 'parse-wall-time'))       # the last four: chapter 74
```

```fuga clean value=["ANNA"|"BEN"]
(for-each [n ["Anna" "Ben"] :key n] (upper n))
```

```pycon
>>> report('(let [n (+ (prev n 0) 1) z (if (< n 3) 18:30 18:31)] (format-time z "HH:mm"))')
L S L S  (format-time z "HH:mm")
>>> for text in ('(parse-time "18:30")', '(parse-date "2026-12-24")', '(parse-wall-time "2026-12-24T18:30:00Z")'):
...     report(text + '\n;; @ 0 wall-clock 2026-12-24T18:00:00Z')
L S S S  (parse-time "18:30")
L S S S  (parse-date "2026-12-24")
L S S S  (parse-wall-time "2026-12-24T18:30:00Z")
```

## Was für alle Operatoren gilt

![[TEXT-01]]

![[TEXT-02]]

![[TEXT-03]]

![[TEXT-04]]

![[TEXT-05]]

## Der Text eines Werts

![[TEXT-06]]

![[TEXT-07]]

![[TEXT-08]]

![[TEXT-09]]

![[TEXT-10]]

![[TEXT-11]]

## `format`

![[TEXT-12]]

![[TEXT-13]]

![[TEXT-14]]

![[TEXT-15]]

![[TEXT-16]]

![[TEXT-17]]

![[TEXT-18]]

![[TEXT-19]]

![[TEXT-20]]

![[TEXT-37]]

## Zeichen und Unicode

Welche Zeichen es gibt, weiß das Modell nur aus den Tabellen seines Python. An einem Zeichen, das sie nicht kennen, hält es am Kasten `unicode` in [[10-reading]] an.

```python
WHITE_SPACE = '\t\n\x0b\x0c\r \x85\xa0\u1680\u2000\u2001\u2002\u2003\u2004\u2005\u2006\u2007\u2008\u2009\u200a\u2028\u2029\u202f\u205f\u3000'
JOINER = '\u200d'


def known(s, node):
    """The text, once the model knows every character of it (TEXT-31): a newer Unicode may give one it cannot print a
    property, and without the tables it does not tell such a character from a control or a private one."""
    for c in s:
        if not (c.isascii() or c.isprintable() or c in WHITE_SPACE or c == JOINER):
            not_modelled('unicode', f'Zeichen U+{ord(c):04X} im Text in Zeile {node.line}')
    return s
```

![[TEXT-31]]

![[TEXT-21]]

![[TEXT-36]]

![[TEXT-22]]

![[TEXT-29]]

![[TEXT-30]]

![[TEXT-34]]

## Zusammensetzen und zerlegen

![[TEXT-23]]

![[TEXT-24]]

![[TEXT-25]]

![[TEXT-35]]

## Zahlen lesen

![[TEXT-26]]

![[TEXT-27]]

![[TEXT-28]]

## Gleich und geordnet

![[TEXT-32]]

![[TEXT-33]]

## Was durch einen Port kommt

Was ein `port` liest, hat den Typ des Ports ([[PORT-17]]). Einen Text nehmen die Operatoren von dort wie jeden anderen, und ein anderer Typ ist dort derselbe Fehler:

```fuga clean value="X","Y"
(defisland a :tick 120 :out [(n String :init "x")] (send "y" -> n))
(upper (port a n))
```

```fuga clean value="1","2"
(defisland a :tick 120 :out [(n Int :init 1)] (send 2 -> n))
(str (port a n))
```

```fuga finding=E-TYP-09@2
(defisland a :tick 120 :out [(n Int :init 1)] (send 2 -> n))
(upper (port a n))
```

```fuga finding=E-TYP-09@2
(defisland a :tick 120 :out [(n Int :init 1)] (send 2 -> n))
(join ["a" (port a n)] "")
```

```fuga finding=E-TYP-09@2
(defisland a :tick 120 :out [(n Int :init 1)] (send 2 -> n))
(format "{:.1}" (port a n))
```

```fuga finding=E-TYP-09@2
(defisland a :tick 120 :out [(n Float :init 1.0)] (send 2.0 -> n))
(format "{:02}" (port a n))
```

Ebenso ordnet `<` zwei Texte ([[TEXT-33]]):

```fuga clean value=true,true
(defisland a :tick 120 :out [(n String :init "b")] (send "c" -> n))
(< "a" (port a n))
```

```fuga finding=E-TYP-09@2
(defisland a :tick 120 :out [(n Int :init 1)] (send 2 -> n))
(< "a" (port a n))
```

Events haben keinen Text ([[TEXT-07]]). `join` nimmt eine Liste, also auch Events ([[COLL-74]]):

```fuga finding=E-TYP-09@2
(defisland a :tick 120 :out [(n (Events Int))] (send 2 -> n))
(str (port a n))
```

```fuga clean value="","y-y"
(defisland a :tick 120 :out [(n (Events String))] (send "y" -> n))
(join (port a n) "-")
```

## Kleine Programme

Die kleinen Programme des Treibers bekommen aus diesem Kapitel keinen Baustein: Ihre Ausdrücke sind `Int` und `Bool`, und ein Text käme nur als Ergebnis heraus.
