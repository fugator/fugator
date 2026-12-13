---
type: rule
id: READ-10
title: "Backslash in einem String"
status: proposed
decisions:
  - "[[ADR-0036]]"
diagnostic: E-READ-01
implementation: "`string_end` ([[READ-05]]) ruft `escape_end`; die Meldung entsteht in `check_text` (Kapitel 90)"
---
# READ-10 Backslash in einem String

> Ein Backslash nimmt das nächste Zeichen in den String; erlaubt sind `\"`, `\\`, `\n`, `\r` und `\t`, jede andere Folge ist ein Fehler.

P5 aus [[ADR-0036]], die Antwort auf die erste Hälfte von [[NR-29]]; auf der Karte hieß sie „Escape wie in Clojure, JSON, Rust“. Der Korpus schreibt so `"%1POWR 1\r"` in `13-geraet`, das einen Projektor über PJLink schaltet. Was `\n`, `\r` und `\t` im Wert eines Strings sind, rechnet das Modell nicht aus, denn es rechnet mit keinem String (Kasten `values` in [[20-expressions]]).

Das Zeichen nach dem Backslash beendet den String nicht, auch wenn es ein Anführungszeichen ist. Ohne den Satz endete der String unten am mittleren Anführungszeichen, und das letzte finge einen String ohne Ende an:

```fuga clean value=1
(if false "a\"b" 1)
```

Ein Backslash, den ein Backslash in den String nimmt, nimmt selbst kein Zeichen mehr; das Anführungszeichen danach beendet den String:

```fuga clean value=1
(if false "a\\" 1)
```

```fuga clean value=1
(if false "\n\r\t" 1)
```

```pycon
>>> [text_of(t) for t in read(r'"\"" "\\" x')]
['"\\""', '"\\\\"', 'x']
>>> [t.line for t in read('1\n"a\nb\\"" x')]
[1, 2, 3]
```

Jede andere Folge ist der Fehler `E-READ-01`, wie jeder Text, der sich nicht lesen lässt ([[READ-04]], [[READ-05]]); danach liest der Prüfer nichts mehr vom Programm, auch nicht in einem Zweig, der nie läuft. Der Befund steht in der Zeile des Backslashs:

```fuga finding=E-READ-01@1
(if false "a\qb" 1)
```

```fuga finding=E-READ-01@3
(+ 1 2)
"eine Zeile
und \a noch eine"
```

Ebenso ein Backslash vor einem einfachen Anführungszeichen, einer Ziffer, einem `u`, einem Leerzeichen und einem Zeilenende; vor einem Zeilenende steht der Befund in der Zeile des Backslashs, nicht in der nächsten:

```pycon
>>> def reading_error(text):
...     try:
...         read(text)
...     except ReadError as stop:
...         return stop.line
>>> [reading_error(t) for t in ('"\\\'"', '"\\0"', '"\\u0041"', '"\\ "', '"a\n\\\n"')]
[1, 1, 1, 1, 2]
```

Wer einen Backslash und ein `q` meint, schreibt `\\q`:

```fuga clean value=1
(if false "a\\qb" 1)
```

## Modell

```python
ESCAPES = ('"', '\\', 'n', 'r', 't')     # what may follow a backslash in a string


def escape_end(text, j, line):
    """Where the sequence that the backslash at j begins ends: it takes the next character into the string."""
    after = text[j + 1:j + 2]
    if after and after not in ESCAPES:
        raise ReadError(line, f'nach \\ steht in einem String {after!r}; erlaubt sind " \\ n r t')
    return j + 2
```
