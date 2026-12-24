---
type: rule
id: DEVICE-50
title: "Nach einem Gerät fragen ist lesen"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`reads_by_name` in [[PORT-22]] und `tick_inputs` in [[ISLAND-34]]"
---
# DEVICE-50 Nach einem Gerät fragen ist lesen

> `ok?`, `ready?` und `age` lesen.

Satz N50 zu Z7 ([[ADR-0124]]). In einem `:init` im Kopf einer Island ist es darum `E-FREI-01` ([[PORT-22]]). Ein Operator mit `:pure` darf es, denn er darf lesen ([[PURE-18]]), und in einem `every-when` darf es stehen, denn es sind Werte, keine Events ([[EVERY-09]]).

```fuga finding=E-FREI-01@2
(Gpio knopf :pin 17)
(defisland a :tick 60 :out [(an Bool :init (ok? knopf))] (send true -> an))
```
```fuga finding=E-FREI-01@2
(Gpio knopf :pin 17)
(defisland a :tick 60 :out [(an Bool :init (ready? knopf))] (send true -> an))
```
```fuga clean value=true,true
(Gpio knopf :pin 17)
(every-when true (ok? knopf))
```
```fuga clean value=true,true
(Gpio knopf :pin 17)
(defop da [] -> Bool :pure (ok? knopf))
(da)
```
```pycon
>>> tick_inputs(read('(Gpio knopf :pin 17)\n[(ok? knopf) (ready? knopf)]\n(age knopf)'))
{'main': ('age knopf', 'ok? knopf', 'ready? knopf')}
```
