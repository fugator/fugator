---
type: rule
id: DEVICE-06
title: "Eine Zeile am seriellen Kabel"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-06 Eine Zeile am seriellen Kabel

> Ein Gerät der Art `Serial` trennt jede Zeile an Komma, Semikolon, Tabulator und Leerzeichen, wobei mehrere hintereinander als einer zählen, und sein k-ter Eintrag nimmt den k-ten Wert.

Satz N6 zu P3 ([[ADR-0124]]). Auf der anderen Seite genügen `Serial.print` mit einem Komma dazwischen und `Serial.println`; eine Zeile endet mit LF oder CR LF.

```pycon
>>> arduino, = read('(Serial a :device "COM3" :out [(wert Float :init 0.0) (taste Bool :init false)])')
>>> line_delivered(arduino, '0.4, 1')
[('wert', 0.4000000059604645), ('taste', True)]
>>> line_delivered(arduino, ' -3;\t0\r')
[('wert', -3.0), ('taste', False)]
>>> tuer, = read('(Serial t :device "COM3" :out [(wer (Events String)) (stufe (Events Int))])')
>>> line_delivered(tuer, 'anna 7')
[('wer', 'anna'), ('stufe', 7)]
```

## Modell

```python
def line_delivered(tree, line):
    """What a Serial delivers for a line, its k-th entry the k-th value; nothing where one does not fit (DEVICE-07)."""
    for between in ',;\t\r':
        line = line.replace(between, ' ')
    words, listed = line.split(), own_entries(tree)
    values = [filled_from_text(e, word) for e, word in zip(listed, words)]
    return [] if len(words) != len(listed) or None in values else [(e.name.text, v) for e, v in zip(listed, values)]


def filled_from_text(entry, word):
    """A word of a line as the value of an entry; None where it does not fit."""
    if text_of(carried(entry)) == 'String':
        return word
    if text_of(carried(entry)) in CALENDAR:
        return as_time(word, text_of(carried(entry)))
    if '_' in word or not word.isascii():                  # Python reads 1_0 and digits of other scripts as a number
        return None
    try:
        number = float(word) if '.' in word or 'e' in word.lower() else int(word)
    except ValueError:
        return None
    whole = all_filled((carried(entry),), [number], Defined())
    return None if whole is None else whole[0]
```
