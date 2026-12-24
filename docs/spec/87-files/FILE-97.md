---
type: rule
id: FILE-97
title: "Eine Datei, die keine Tabelle ist"
status: decided
decisions:
  - "[[ADR-0133]]"
implementation: "`begun` in [[FILE-82]]"
---
# FILE-97 Eine Datei, die keine Tabelle ist

> Lässt sich eine vorhandene Datei nicht als Tabelle lesen, benennt der Host sie um und beginnt eine neue.

Satz N126 ([[ADR-0133]]). Aus dem dritten Nachtrag des Pakets. Fiel mitten in einer Zeile der Strom aus, kann ein Anführungszeichen offen stehen; eine Zeile, die der Host dahinter hängte, gehörte noch zu dieser Zelle ([[FILE-59]]), und niemand könnte die Datei mehr lesen:

```pycon
>>> programm = '(defrecord B (nummer Int) (ort String))\n(CsvLog p :file "b.csv" :type B :time false)\n(when (entered?) (send (B :nummer 8 :ort "Hof") -> p))'
>>> log_file(programm, 2, 'p', 'nummer,ort\n7,"Hal')
{'b.csv': 'nummer,ort\n8,Hof\n', 'b-1.csv': 'nummer,ort\n7,"Hal'}
```

Eine Zeile, die sonst abbricht, stört die folgenden nicht:

```pycon
>>> programm = '(defrecord B (nummer Int) (ort String))\n(CsvLog p :file "b.csv" :type B :time false)\n(when (entered?) (send (B :nummer 8 :ort "Hof") -> p))'
>>> log_file(programm, 2, 'p', 'nummer,ort\n7,Hal')
{'b.csv': 'nummer,ort\n7,Hal\n8,Hof\n'}
```
