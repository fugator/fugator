---
type: rule
id: PLUG-03
title: "Ein Port im Netz"
status: proposed
decisions:
  - "[[ADR-0176]]"
diagnostic: E-GERAET-02
---
# PLUG-03 Ein Port im Netz

> Steht hinter `:port` keine ganze Zahl von 1 bis 65535, meldet der Prüfer `E-GERAET-02`.

Antwort 1 auf [[NR-243]] ([[ADR-0176]]), für `OscIn` und `OscOut` wie [[LIGHT-08]] für das Licht. Eine andere Nummer hat ein Port im Netz nicht, und ohne den Fehler käme nie etwas an.

```fuga finding=E-GERAET-02@1
(OscIn sensor :port 70000 :out [(abstand Float :at "/abstand" :init 0.0)])
(port sensor abstand)
```

```fuga clean value=0.0
(OscIn sensor :port 9000 :out [(abstand Float :at "/abstand" :init 0.0)])
(port sensor abstand)
```

```fuga finding=E-GERAET-02@1
(OscOut pult :address "10.0.0.7" :port 0)
1
```

```pycon
>>> [[f.code for f in port_not_there(gather(read(f'(OscOut pult :address "10.0.0.7" :port {n})')))] for n in ('1', '65535', '65536', '-1', '80.5', '"80"', '_')]
[[], [], ['E-GERAET-02'], ['E-GERAET-02'], ['E-GERAET-02'], ['E-GERAET-02'], []]
```

## Modell

```python
@rule('PLUG-03')
def port_not_there(facts):
    return number_off(facts.notes.get('devices', []), ':port', 65535)


def number_off(devices, word, last):
    """E-GERAET-02 where one of these devices has something else behind this option than a whole number from 1 to the last one."""
    for d in devices:
        number = option(read_parts(d, 1)[1], word) if word in DEVICES[d.items[0].text].options else None
        if number is not None and not is_blank(number) and not (is_whole(number) and integer(number.text) in range(1, last + 1)):
            yield Finding('E-GERAET-02', number.line, f'hinter {word} steht eine ganze Zahl von 1 bis {last}, nicht {text_of(number)}')
```
