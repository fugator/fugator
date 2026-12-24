---
type: rule
id: DEVICE-05
title: "Ein Bündel"
status: decided
decisions:
  - "[[ADR-0124]]"
---
# DEVICE-05 Ein Bündel

> Die Nachrichten eines OSC-Bündels liefert das Gerät in ihrer Reihenfolge und zur selben Zeit.

Satz N5 zu F1 ([[ADR-0124]]). So kommen um 20:15 zwei Befehle in einem Tick an, der erste zuerst; im Drehbuch sind es zwei Zeilen mit demselben `k`:

```pycon
>>> trees = read('(defenum Befehl (Go) (Szene (name String)))\n(OscIn pult :port 8000 :out [(op (Events Befehl) :at "/pult")])')
>>> [(name, str(value)) for name, value in from_bundle(trees, [('/pult/Szene', ['Finale']), ('/pult/Go', [])])]
[('op', '(Szene "Finale")'), ('op', '(Go)')]
```

```fuga clean value=0,0,21
(OscIn pult :port 8000 :out [(ziffer (Events Int))])
(fold 0 (port pult ziffer) (fn [n z] (+ (* 10 n) z)))
;; @ 3 pult ziffer 2
;; @ 3 pult ziffer 1
```

## Modell

```python
def from_bundle(trees, messages):
    """What the messages (address, arguments) of a bundle deliver, all of it at the time of the bundle."""
    return [sent for address, args in messages for sent in delivered(trees, address, args)]
```
