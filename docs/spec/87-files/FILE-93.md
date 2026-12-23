---
type: rule
id: FILE-93
title: "Die Module der neuen Namen"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-93 Die Module der neuen Namen

> Die Namen für Uhrzeit und Datum liegen in `time`, die für Bild, Film und Ton in `media`, die für `File`, `CsvLog` und `Folder` in `files`.

Satz N121 ([[ADR-0133]]). Wie bei den anderen Namen der Bibliothek ([[LIB-01]]) geht ein Name auch ohne `use`, und mit dem Vorsatz seines Moduls ([[MOD-21]]):

```fuga clean value=1
(use time :as t)
(let [d (t/parse-date "24.12.2026")] (match d ((Some x) 1) ((None) 0)))
```

```fuga clean value=2026-12-24T17:00:00Z
(use time :as t)
t/wall-clock
;; @ 0 wall-clock 2026-12-24T18:00:00+01:00
```

```fuga clean value=true
(use media :as m)
(m/Video film :file "wal.mp4")
(= (m/duration film) (seconds 2.0))
;; @ 0 film (Video :fps 25 :duration 2.0 :size 1 1)
```

```fuga clean value="x" effects=WriteText["a.txt"|"x"]->fotos
(use files :as f)
(f/File a :file "a.txt" :type String :else "x" :watch true)
(f/Folder fotos :folder "fotos/")
(when (entered?) (send (f/WriteText "a.txt" "x") -> fotos))
(f/file a)
```

In einem anderen Modul liegen sie nicht ([[MOD-23]]):

```fuga finding=E-NAME-07@3,E-NAME-07@4,E-NAME-07@5
(use time :as t)
(use files :as f)
(f/format-time 18:30 "HH:mm")
(t/silence)
(t/File a :file "a.txt" :type String :else "x" :watch true)
```

Nennt ein Programm etwas Eigenes so, meint der Name das Eigene ([[MOD-05]]):

```fuga clean value=3.0
(module haupt)
(use zeit)
(duration 1.5)
;; ---
(module zeit)
(defop duration [(x Float)] -> Float (* x 2.0))
```

Dann ist auch, was dahinter steht, ein Wort wie jedes andere: hier der Name eines Moduls der Bibliothek und ein Operator, der als Wert steht:

```fuga clean value=2026-12-24T17:00:00Z
(use time :as t)
(defop duration [(x WallTime)] -> WallTime x)
(duration t/wall-clock)
;; @ 0 wall-clock 2026-12-24T18:00:00+01:00
```

```fuga clean value=3.0
(module haupt)
(use zeit)
(defop halb [] -> Float 1.5)
(duration halb)
;; ---
(module zeit)
(defop duration [(f (Fn [] Float))] -> Float (* (f) 2.0))
```

Und hinter einem Vorsatz meint es weiter die Quelle, auch wo ein Operator so heißt wie sie ([[MOD-15]]):

```fuga clean value=false
(module haupt)
(use zeit)
(use media :as m)
(m/Video stern :file "stern.mp4")
(defop stern [] -> Float 1.5)
(> (duration stern) (m/duration stern))
;; ---
(module zeit)
(defop halb [] -> Float 1.5)
```

Mit Vorsatz steht eine Deklaration auch in einem Modul, das nicht die Wurzel ist, und `use` bringt ihren Namen wie jeden anderen ([[MOD-14]], [[MOD-25]]):

```fuga clean value=false
(module haupt)
(use technik)
(ended? film)
;; ---
(module technik)
(use media :as m)
(m/Video film :file "wal.mp4")
;; @ 0 film (Video :fps 25 :duration 4.0 :size 2 1)
```

Nennt ein Programm einen eigenen Typ `Date`, ist das ein anderer ([[MOD-05]]):

```fuga finding=E-TYP-09@3
(defrecord Date (n Int))
(defop nummer [(d Date)] -> Int d.n)
(nummer 2026-12-24)
```

## Modell

```python
FILE_NAMES = {
    'time': ('WallTime', 'Date', 'TimeOfDay', 'wall-clock', 'wall-time', 'time-between?', 'days-between', 'parse-time', 'parse-date',
             'parse-wall-time', 'format-time'),
    'media': ('Image', 'Images', 'Video', 'Sound', 'Audio', 'texture', 'audio', 'silence', 'ended?', 'duration'),
    'files': ('File', 'CsvLog', 'Folder', 'file', 'WriteText', 'WriteImage')}
for module, names in FILE_NAMES.items():
    LIBRARY_MODULES[module].update(names)
    LIBRARY_NAMES.extend(names)
```
