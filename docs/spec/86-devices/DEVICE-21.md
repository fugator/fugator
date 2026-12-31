---
type: rule
id: DEVICE-21
title: "Nur eine Island im Takt des Tons liest audio"
status: decided
decisions:
  - "[[ADR-0124]]"
diagnostic: E-TYP-09
---
# DEVICE-21 Nur eine Island im Takt des Tons liest audio

> Liest eine andere Island `audio`, meldet der Prüfer `E-TYP-09`.

Satz N21 zu P4 ([[ADR-0124]]). Eine Island mit 120 Hz und `main` lesen `level`.

```fuga finding=E-TYP-09@2
(AudioIn mic)
(port mic audio)
```
```fuga finding=E-TYP-09@2
(AudioIn mic)
(defisland bild :tick 60 :in [(audio Float :from mic)] :out [(laut Float :init 0.0)]
  (send audio -> laut))
```
```fuga finding=E-TYP-09@3
(AudioIn mic)
(defop hoeren [] -> Float
  (port mic audio))
(hoeren)
```
```fuga finding=E-TYP-09@3
(AudioIn mic)
(defop hoeren [] -> Float
  (port mic audio))
(defisland a :tick 60 :out [(x Float :init 0.0)] (send (hoeren) -> x))
(hoeren)
```
```fuga clean value=0.0
(AudioIn mic)
(port mic level)
```

Es zählt die Island, die liest, auch wenn eine zweite im Sample-Takt denselben Namen hat ([[ISLAND-16]]):

```fuga finding=E-NAME-02@3,E-TYP-09@3
(AudioIn mic)
(defisland a :tick 48000 :block 256 :out [(x Float :init 0.0)] (send (port mic audio) -> x))
(defisland a :tick 60 :out [(x Float :init 0.0)] (send (port mic audio) -> x))
```

```fuga finding=E-NAME-02@3,E-TYP-09@3
(AudioIn mic)
(defisland a :tick 48000 :block 256 :out [(x Float :init 0.0)] (send 1.0 -> x))
(defisland a :tick 60 :in [(audio Float :from mic)] :out [(x Float :init 0.0)] (send audio -> x))
```

## Modell

```python
@rule('DEVICE-21')
def audio_elsewhere(facts):
    for head, line, mic in audio_reads(facts):
        if sample_clocked(head) is None:
            yield Finding('E-TYP-09', line, f'audio liest nur eine Island im Sample- oder Block-Takt; hier liest man (port {given_name(mic)} level)')
```
