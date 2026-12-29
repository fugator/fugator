---
type: rule
id: PLUG-11
title: "Was getippt ist"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "`typed` hier, gelesen von `keys_delivered` in [[DEVICE-29]]"
---
# PLUG-11 Was getippt ist

> `text` eines `Keyboard` liefert, was ein Tastendruck sichtbar schreibt, auch ein Leerzeichen, und nichts bei Enter, Tab, Rücktaste und bei einer Taste, die mit Strg ohne Alt oder mit der Taste des Systems gedrückt ist.

Zu #823, Punkt 3 ([[ADR-0176]]). [[DEVICE-29]] sagt, `text` liefere, was getippt ist. Das System gibt auch zu Enter und Tab ein Zeichen und zu Strg-S ein S. Wer aus `text` ein Wort zusammensetzt, will beides nicht darin haben; `pressed` nennt weiter jede Taste:

```pycon
>>> strg_s = [('down', 'ControlLeft', 'Control', ''), ('down', 'KeyS', 's', 's')]
>>> keys_delivered([('down', 'Enter', 'Enter', '\r')]), keys_delivered(strg_s)[2:]
([('pressed', 'Enter'), ('held', ('Enter',))], [('pressed', 's'), ('held', ('Control', 's'))])
>>> [typed(text, held) for text, held in ((' ', [' ']), ('\t', ['Tab']), ('\x7f', ['Delete']), ('ß', ['ß']), ('c', ['Meta', 'c']))]
[True, False, False, True, False]
```

Windows meldet AltGr als Strg und Alt zusammen. Damit schreibt man `@` und `€`, und die zählen:

```pycon
>>> typed('@', ['Control', 'Alt', '@']), typed('@', ['Control', 'AltGraph', '@']), typed('@', ['AltGraph', '@'])
(True, True, True)
```

Im Programm steht dann nur, was man sieht:

```fuga clean value="","","h","ho","ho"
(Keyboard tasten)
(defisland zeile :tick 60
  :in  [(text (Events String) :from tasten)]
  :out [(wort String :init "")]
  (let [w (fold (prev w "") text (fn [w t] (str w t)))]
    (send w -> wort)))
(port zeile wort)
;; @ 1 tasten text "h"
;; @ 1 tasten pressed "h"
;; @ 2 tasten text "o"
;; @ 2 tasten pressed "o"
;; @ 3 tasten pressed "Enter"
```

## Modell

```python
def typed(text, held):
    """Is this text, which the system gives for a key, typed while these keys are held? No sign that only steers, and
    nothing where the key gives a command."""
    command = 'Control' in held and not {'Alt', 'AltGraph'} & set(held) or 'Meta' in held
    return text != '' and not command and all(c >= ' ' and not '\x7f' <= c < '\xa0' for c in text)
```
