---
type: rule
id: FILE-46
title: "Nur die heilen Teile"
status: decided
decisions:
  - "[[ADR-0133]]"
---
# FILE-46 Nur die heilen Teile

> Ist der Typ eine Liste von `Result`, wird ein Element, das sich nicht lesen lässt, ein `(Err …)`, und die übrigen gelten.

Satz N46 zu F5 ([[ADR-0133]]). Wer die übrigen Zeilen will, sagt es im Typ; `oks` nimmt dann die heilen ([[FAIL-30]]). Was in `(Err …)` steht, ist ein `Error` ([[FAIL-17]]); sein Text ist die Meldung:

```pycon
>>> print(read_file('termine.csv', 'um;was\n18:00;Führung\n19:3o;Konzert\n21:00;Nachtführung', '(List (Result Termin))', '(defrecord Termin (um TimeOfDay) (was String))'))
[(Ok (Termin :um 18:00:00 :was "Führung"))|(Err (Error :text "termine.csv, Zeile 3: ‚19:3o‘ ist keine Uhrzeit" :unfinished false))|(Ok (Termin :um 21:00:00 :was "Nachtführung"))]
>>> read_file('a.json', '[1, "2", 3]', '(List (Result Int))')
'[(Ok 1)|(Err (Error :text "a.json, Zeile 1: ‚2‘ ist keine ganze Zahl" :unfinished false))|(Ok 3)]'
```

Lässt sich die Datei nicht in ihre Teile zerlegen, gilt auch hier nichts:

```pycon
>>> read_file('a.json', '[1, 2', '(List (Result Int))')
'a.json, Zeile 1: hier fehlt ‚,‘'
>>> read_file('termine.csv', 'zeit;was\n18:00;Führung', '(List (Result Termin))', '(defrecord Termin (um TimeOfDay) (was String))')
'termine.csv, Zeile 1: keine Spalte heißt um'
```

In einem Programm steht der Typ hinter `:type`; vor der ersten Fassung der Datei liest es `:else`:

```fuga clean value=0
(defrecord Termin (um TimeOfDay) (was String))
(File termine :file "termine.csv" :type (List (Result Termin)) :else (list (Result Termin)) :watch true)
(count (oks (file termine)))
```

## Modell

```python
def error(text, unfinished=False):
    """The Error with this text (FAIL-17)."""
    return Record('Error', (('text', text), ('unfinished', unfinished)))


def result_in(part, args, r):
    try:
        return Case('Ok', (value_of(args[0], part, r),))
    except Unreadable as wrong:
        return Case('Err', (error(message(r.file, wrong)),))


IN_A_FILE['Result'] = (result_in, '')
```
