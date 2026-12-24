---
type: rule
id: PORT-48
title: "send an eine Lampe"
status: decided
decisions:
  - "[[ADR-0124]]"
diagnostic: E-PORT-04
---
# PORT-48 send an eine Lampe

> Ein `send` an einen Ausgang für Bild, Ton oder Licht meldet der Prüfer mit `E-PORT-04`.

Satz N95 zu F5 ([[ADR-0124]]). Eine Lampe nimmt keine Nachrichten an, sie leuchtet; es heißt `(output licht.front 0.5)`.

```fuga finding=E-PORT-04@2
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(send 0.5 -> licht.front)
```
```fuga finding=E-PORT-04@2
(AudioOut boxen)
(defisland klang :tick 48000 :block 256 (send 0.5 -> boxen))
```
```fuga clean value=() effects=0.5->licht.front
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(output licht.front 0.5)
```

`main` ist der Bild-Ausgang eines Programms ohne `Venue` ([[DEVICE-72]]):

```fuga finding=E-PORT-04@1
(send 0.5 -> main)
```

## Modell

```python
@rule('PORT-48')
def send_to_an_output(facts):
    for node, target, how in named_targets(facts):
        if how == 'send' and shows(target, facts):
            yield Finding('E-PORT-04', node.line, f'{target} nimmt keine Nachrichten; es heißt (output {target} …)')
```
