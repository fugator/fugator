---
type: rule
id: FILE-81
title: "Die Zeile mit den Spalten"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-81 Die Zeile mit den Spalten

> Die erste Zeile der Datei nennt die Spalten: `time`, wo es sie gibt, dann die Felder in ihrer Folge.

Satz N81 zu P16 ([[ADR-0133]]). Zu P16. Ein Feld heißt in der Datei, wie es im Record heißt:

```pycon
>>> programm = '''(defenum Art (Kind) (Sehr-Alt))
... (defrecord Gast (hell-raum Float) (an Bool) (art Art) (am Date) (um TimeOfDay) (wer (Option String)) (rest (Option Int)))
... (CsvLog log :file "gast.csv" :type Gast)
... (when (entered?) (send (Gast :hell-raum 0.1 :an true :art (Sehr-Alt) :am 2026-12-24 :um 08:30 :wer (Some "Anna") :rest (None)) -> log))
... ;; @ 0 wall-clock 2026-12-22T18:00:03+01:00'''
>>> print(log_file(programm, 2, 'log')['gast.csv'], end='')
time,hell-raum,an,art,am,um,wer,rest
2026-12-22 18:00:03,0.1,true,Sehr-Alt,2026-12-24,08:30:00,Anna,
```

Sie steht einmal da, auch wenn das Programm an eine Datei anhängt:

```pycon
>>> programm = '''(Gpio knopf :pin 17)
... (defrecord Besuch (nummer Int) (ort String) (dauer Float))
... (CsvLog protokoll :file "besucher.csv" :type Besuch)
... (for-each [_ (port knopf pressed)]
...   (send (Besuch :nummer 1 :ort "Halle 2, Süd" :dauer 3.5) -> protokoll))
... ;; @ 0 wall-clock 2026-12-22T18:00:03+01:00
... ;; @ 2 knopf pressed'''
>>> print(log_file(programm, 3, 'protokoll', 'time,nummer,ort,dauer'+chr(10)+'2026-12-21 10:00:00,7,Halle 1,2.0')['besucher.csv'], end='')
time,nummer,ort,dauer
2026-12-21 10:00:00,7,Halle 1,2.0
2026-12-22 18:00:03,1,"Halle 2, Süd",3.5
```

Was ein `CsvLog` schreibt, liest ein `File` mit demselben Record zurück; `time` übergeht es ([[FILE-54]]):

```pycon
>>> programm = '''(Gpio knopf :pin 17)
... (defrecord Besuch (nummer Int) (ort String) (dauer Float))
... (CsvLog protokoll :file "besucher.csv" :type Besuch)
... (for-each [_ (port knopf pressed)]
...   (send (Besuch :nummer 1 :ort "Halle 2, Süd" :dauer 3.5) -> protokoll))
... ;; @ 0 wall-clock 2026-12-22T18:00:03+01:00
... ;; @ 2 knopf pressed'''
>>> read_file('besucher.csv', log_file(programm, 3, 'protokoll')['besucher.csv'], '(List Besuch)', '(defrecord Besuch (nummer Int) (ort String) (dauer Float))')
'[(Besuch :nummer 1 :ort "Halle 2, Süd" :dauer 3.5)]'
```

## Modell

```python
def columns(tree, trees):
    return ['time'] * has_time(tree, trees) + [f for f, typ in fields_of_a_log(tree, trees)]
```
