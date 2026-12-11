---
type: rule
id: READ-19
title: "Ein U+000D allein"
status: proposed
decisions:
  - "[[ADR-0051]]"
diagnostic: E-READ-01
implementation: "die Prüfung steht in `read` ([[READ-01]]) und `string_end` ([[READ-05]]), die Meldung entsteht in `check_text` (Kapitel 90)"
---
# READ-19 Ein U+000D allein

> Ein U+000D ohne U+000A danach ist überall ein Fehler beim Lesen, auch in Strings und Kommentaren.

Ein U+000D vor einem U+000A gehört zum Zeilenumbruch, wie unter Windows ([[READ-16]]). Jedes andere U+000D ist ein Fehler: zwischen Blättern, in einem Kommentar, in einem String und am Ende des Textes. Der Prüfer meldet ihn als `E-READ-01` in der Zeile des U+000D, gezählt an den U+000A davor, und wie bei anderem Leerraum ([[READ-17]]) nur den ersten Fehler, auf den das Lesen trifft: Eine falsche Klammer davor meldet er; eine Klammer und einen String, die nie schließen, findet das Lesen erst am Ende des Textes, also nach dem U+000D; und in einem String kommt das U+000D vor einem Backslash in einer späteren Zeile, nach dem eine Folge steht, die [[READ-10]] nicht erlaubt. Einen Wagenrücklauf in einem String schreibt man als `\r` ([[READ-10]]). Was die Frage war und was die anderen Antworten gekostet hätten, steht in [[NR-63]].

Die Notizen dieser Ablage liest das Modell mit den Zeilenenden, die Python daraus macht; ein U+000D allein erreicht das Lesen nur über `run` und die Blöcke `pycon`. Darum stehen die Beispiele hier als `pycon`, mit der Zeile und dem Text des Fehlers:

```pycon
>>> def reading_error(text):
...     try:
...         read(text)
...     except ReadError as stop:
...         return stop.line, str(stop)
>>> reading_error('(+ 1\r2)')
(1, 'Zeichen U+000D ohne U+000A danach')
>>> reading_error('(+ 1 2)\n; a\r(+ 3 4)')
(2, 'Zeichen U+000D ohne U+000A danach')
>>> reading_error('(f "a\nb\rc")')
(2, 'Zeichen U+000D ohne U+000A danach')
>>> reading_error('(+ 1 2)\r')
(1, 'Zeichen U+000D ohne U+000A danach')
>>> reading_error(') (+ 1\r2)')
(1, ') schließt nichts')
>>> reading_error('(+ 1 2\n(+ 3\r4)')
(2, 'Zeichen U+000D ohne U+000A danach')
>>> reading_error('"a\nb\rc')
(2, 'Zeichen U+000D ohne U+000A danach')
>>> reading_error('"a\rb\n\\q"')
(1, 'Zeichen U+000D ohne U+000A danach')
```

Vor einem U+000A ist ein U+000D kein Fehler, auch nicht in einem Kommentar oder einem String, und `\r` in einem String ist eine der Folgen, die [[READ-10]] erlaubt:

```pycon
>>> [text_of(t) for t in read('(+ 1\r\n2) ; a\r\n(if false "a\r\nb" 1)')]
['(+ 1 2)', '(if false "a\r\nb" 1)']
>>> [text_of(t) for t in read('"a\\rb"')]
['"a\\rb"']
```

## Modell

`read` ([[READ-01]]) fragt zwischen Blättern und an jedem Zeichen eines Kommentars, `string_end` ([[READ-05]]) an jedem Zeichen eines Strings, das kein Backslash ist und keinem folgt:

```python
def no_lone_cr(text, k, line):
    """READ-19: a U+000D at k that no U+000A follows is an error in the line given."""
    if text[k] == '\r' and text[k + 1:k + 2] != '\n':
        raise ReadError(line, 'Zeichen U+000D ohne U+000A danach')
```
