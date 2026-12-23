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

## Modell

```python
@rule('DEVICE-21')
def audio_elsewhere(facts):
    seen_ = []
    for name, line, mic in audio_reads(facts):
        if sample_clocked(name, facts) is None and line not in seen_:
            seen_.append(line)
            yield Finding('E-TYP-09', line, f'audio liest nur eine Island im Sample- oder Block-Takt; hier liest man (port {given_name(mic)} level)')
```
