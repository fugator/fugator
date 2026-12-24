---
type: rule
id: FILE-43
title: "Der letzte lesbare Inhalt"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-43 Der letzte lesbare Inhalt

> Bis zum ersten gelesenen Inhalt gilt `:else`, danach der letzte, der sich lesen ließ.

Satz N43 zu NE1 Punkt 2 ([[ADR-0133]]), auch wenn die Datei im Betrieb verschwindet oder ihr neuer Inhalt nicht zu lesen ist:

```fuga clean value=0,0,0,1,1,1
(defrecord Termin (um TimeOfDay) (was String) (ort (Option String)))
(File termine :file "termine.csv" :type (List Termin) :else (list Termin) :watch true)
(count (file termine))
;; @ 4 termine [(Termin :um 18:00 :was "Führung" :ort (None))]
;; @ 6 termine :gone
;; @ 8 termine :unreadable
```

```fuga clean value=2,2,2,2,3
(File zahl :file "zahl.json" :type Int :else 1 :watch true)
(file zahl)
;; @ 0 zahl 2
;; @ 2 zahl :gone
;; @ 6 zahl 3
```

Zwei Zeilen mit `@ 0` gelten der Reihe nach, noch vor dem Start: Hinter `:gone` ist nichts gelesen, hinter `:unreadable` bleibt, was sich lesen ließ.

```fuga clean value=1
(File zahl :file "zahl.json" :type Int :else 1 :watch true)
(file zahl)
;; @ 0 zahl 2
;; @ 0 zahl :gone
```

```fuga clean value=2
(File zahl :file "zahl.json" :type Int :else 1 :watch true)
(file zahl)
;; @ 0 zahl 2
;; @ 0 zahl :unreadable
```

Fehlt sie von Anfang an, gilt `:else`, bis sie da ist; der Host rechnet es einmal:

```fuga clean value=6,6,6,2
(defop doppelt [(x Int)] -> Int (* 2 x))
(File zahl :file "zahl.json" :type Int :else (doppelt 3) :watch true)
(file zahl)
;; @ 0 zahl :gone
;; @ 4 zahl 2
```

## Modell

```python
def last_read(turn, name):
    """The last content of a File that could be read, as this tick sees it; :else before the first."""
    islands = turn.islands
    arrived = [l.value for l in islands.letters.get((name, CONTENT), []) if l.value is not None and islands.arrival(l, turn, at_once) <= turn.k]
    if arrived:
        return arrived[-1]
    if name in islands.loaded:
        return islands.loaded[name]
    return once(islands, option(read_parts(islands.heads.devices[name], 1)[1], ':else'), turn)
```
