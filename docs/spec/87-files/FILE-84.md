---
type: rule
id: FILE-84
title: "Komma oder Semikolon"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`text_in_a_cell` in [[FILE-77]], `begun` in [[FILE-82]] und `line_of` in [[FILE-85]]"
---
# FILE-84 Komma oder Semikolon

> Getrennt wird mit Komma, und eine Zahl hat einen Punkt; mit `:separator ";"` wird mit Semikolon getrennt, eine Zahl hat ein Komma, und die Datei beginnt mit der Marke der Byte-Reihenfolge.

Satz N84 zu P16 ([[ADR-0133]]). Zu P16. Mit `:separator ";"` öffnet ein deutsches Excel die Datei mit einem Doppelklick richtig; an der Marke am Anfang erkennt es die Umlaute.

```pycon
>>> programm = '''(Gpio knopf :pin 17)
... (defrecord Besuch (nummer Int) (ort String) (dauer Float))
... (CsvLog protokoll :file "besucher.csv" :type Besuch :separator ";")
... (for-each [_ (port knopf pressed)]
...   (send (Besuch :nummer 1 :ort "Halle 2, Süd" :dauer 3.5) -> protokoll))
... ;; @ 0 wall-clock 2026-12-22T18:00:03+01:00
... ;; @ 2 knopf pressed'''
>>> log_file(programm, 3, 'protokoll')['besucher.csv']
'\ufefftime;nummer;ort;dauer\n2026-12-22 18:00:03;1;Halle 2, Süd;3,5\n'
>>> read_file('besucher.csv', '\ufefftime;nummer;ort;dauer\n2026-12-22 18:00:03;1;Halle 2, Süd;3,5\n'[1:], '(List Besuch)', '(defrecord Besuch (nummer Int) (ort String) (dauer Float))')
'[(Besuch :nummer 1 :ort "Halle 2, Süd" :dauer 3.5)]'
```

Nur eine Zahl bekommt das Komma, nicht ein Text, in dem ein Punkt steht; auch die Zahl in einer `Option`:

```pycon
>>> programm = '''(defrecord L (x (Option Float)) (s String))
... (CsvLog l :file "l.csv" :type L :time false :separator ";")
... (send (L :x (Some 0.5) :s "0.5") -> l)'''
>>> log_file(programm, 1, 'l')['l.csv']
'\ufeffx;s\n0,5;0.5\n'
```

```fuga clean open=signatures
(defrecord L (n Int))
(CsvLog l :file "l.csv" :type L :separator "|")
(ok? l)
```
