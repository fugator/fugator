---
type: rule
id: PLUG-09
title: "Welche Wörter einer Zeile Zahlen sind"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "`written_number` hier, gelesen von `filled_from_text` in [[DEVICE-06]]"
---
# PLUG-09 Welche Wörter einer Zeile Zahlen sind

> Ein Wort einer Zeile ist eine Zahl, wenn es aus Ziffern von 0 bis 9 mit höchstens einem Punkt besteht, davor höchstens ein Vorzeichen `+` oder `-`, dahinter höchstens ein Exponent aus `e` oder `E`, höchstens einem Vorzeichen und Ziffern.

Zu #823, Punkt 1 ([[ADR-0176]]). [[DEVICE-06]] gibt dem k-ten Eintrag den k-ten Wert, und die Beispiele von [[DEVICE-07]] zeigen einige Wörter, die keine Zahl sind. So schreiben es `Serial.print`, das `0.40` gibt, und `printf` mit `%g`, das `1e+05` gibt:

```pycon
>>> def zahl(wort, typ='Float'):
...     werte = line_delivered(read(f'(Serial a :device "COM3" :out [(x {typ} :init 0)])')[0], wort)
...     return [show_value(v) for name, v in werte]
>>> [zahl(w) for w in ('0.40', '-3.00', '.5', '5.', '+5', '007', '1e5', '1E+05', '2.5e-1')]
[['0.4000000059604645'], ['-3.0'], ['0.5'], ['5.0'], ['5.0'], ['7.0'], ['100000.0'], ['100000.0'], ['0.25']]
>>> [zahl(w) for w in ('x', '.', '+', '0.4.1', '1_0', '1e', 'e5', '--5', '0x1F', '1/2', 'nan', 'inf', '٣')]
[[], [], [], [], [], [], [], [], [], [], [], [], []]
>>> [zahl(w, 'Int') for w in ('007', '+5', '-3', '5.', '1e2')]
[['7'], ['5'], ['-3'], [], []]
```

Wie viele Ziffern es sind, spielt keine Rolle; eine Zahl, die zu groß ist, passt an ihren Eintrag nicht ([[DEVICE-07]]):

```pycon
>>> def zahl(wort, typ='Float'):
...     werte = line_delivered(read(f'(Serial a :device "COM3" :out [(x {typ} :init 0)])')[0], wort)
...     return [show_value(v) for name, v in werte]
>>> zahl('0' * 5000 + '7', 'Int'), zahl('9' * 5000, 'Int'), zahl('9' * 5000), zahl('1e400')
(['7'], [], [], [])
```

An einen Eintrag vom Typ `Int` passt also nur ein Wort ohne Punkt und ohne Exponent.

## Modell

```python
def written_number(word):
    """The number this word of a line is; None for a word that is none. What Python reads besides, such as 1_0, digits of
    other scripts and inf, is none."""
    def digits(text):
        return text != '' and set(text) <= set('0123456789')

    def unsigned(text):
        return text[1:] if text[:1] in ('+', '-') else text
    number, e, exponent = unsigned(word).replace('E', 'e').partition('e')
    if not digits(number.replace('.', '', 1)) or e and not digits(unsigned(exponent)):
        return None
    if e or '.' in number:
        return float(word)
    whole = functools.reduce(lambda n, d: 10 * n + int(d), number, 0)       # int stops at 4300 digits
    return -whole if word[0] == '-' else whole
```
