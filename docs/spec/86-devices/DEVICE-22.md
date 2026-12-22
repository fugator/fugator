---
type: rule
id: DEVICE-22
title: "Ein oder zwei Kanäle"
status: decided
decisions:
  - "[[ADR-0124]]"
diagnostic: E-GERAET-02
---
# DEVICE-22 Ein oder zwei Kanäle

> Eine Zahl hinter `:channels`, die nicht 1 oder 2 ist, meldet der Prüfer mit `E-GERAET-02`.

Satz N22 zu P4 ([[ADR-0124]]).

```fuga finding=E-GERAET-02@1
(AudioIn mic :channels 4)
(port mic level)
```
```fuga finding=E-GERAET-02@1
(AudioOut boxen :channels 0)
(ok? boxen)
```
```fuga finding=E-GERAET-02@1
(AudioIn mic :channels -1)
(port mic level)
```
```fuga finding=E-GERAET-02@1
(AudioIn mic :channels 1.5)
(port mic level)
```
```fuga clean value=0.0
(AudioIn mic :channels 2)
(port mic level)
```

## Modell

```python
@rule('DEVICE-22')
def one_or_two_channels(facts):
    for d in facts.notes.get('devices', []):
        if d.items[0].text in ('AudioIn', 'AudioOut') and number_option(d, ':channels', 1) not in (1, 2, None):
            yield Finding('E-GERAET-02', d.line, f'{d.items[1].text} hat 1 oder 2 Kanäle')
```
