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

Satz N46 zu F5 ([[ADR-0133]]). Zu F5. Wer die übrigen Zeilen will, sagt es im Typ; `oks` nimmt dann die heilen. `Result`, seine Fälle und `oks` bringt das Paket „Löcher und Fehler“. In einem Programm hält das Modell an diesem Typ an (Kasten `library` in [[20-expressions]]); was aus der Datei wird, rechnet es:

```pycon
>>> print(read_file('termine.csv', 'um;was\n18:00;Führung\n19:3o;Konzert\n21:00;Nachtführung', '(List (Result Termin))', '(defrecord Termin (um TimeOfDay) (was String))'))
[(Ok (Termin :um 18:00:00 :was "Führung"))|(Err "termine.csv, Zeile 3: ‚19:3o‘ ist keine Uhrzeit")|(Ok (Termin :um 21:00:00 :was "Nachtführung"))]
>>> read_file('a.json', '[1, "2", 3]', '(List (Result Int))')
'[(Ok 1)|(Err "a.json, Zeile 1: ‚2‘ ist keine ganze Zahl")|(Ok 3)]'
```

Lässt sich die Datei nicht in ihre Teile zerlegen, gilt auch hier nichts:

```pycon
>>> read_file('a.json', '[1, 2', '(List (Result Int))')
'a.json, Zeile 1: hier fehlt ‚,‘'
>>> read_file('termine.csv', 'zeit;was\n18:00;Führung', '(List (Result Termin))', '(defrecord Termin (um TimeOfDay) (was String))')
'termine.csv, Zeile 1: keine Spalte heißt um'
```

```fuga clean open=library
(defrecord Termin (um TimeOfDay) (was String))
(File termine :file "termine.csv" :type (List (Result Termin)) :else (list (Result Termin)) :watch true)
(count (file termine))
```

## Modell

```python
def result_in(part, args, r):
    try:
        return Case('Ok', (value_of(args[0], part, r),))
    except Unreadable as wrong:
        return Case('Err', (message(r.file, wrong),))


IN_A_FILE['Result'] = (result_in, '')
```
