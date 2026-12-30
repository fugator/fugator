---
type: rule
id: DEVICE-57
title: "Eine Angabe, die die Art nicht kennt"
status: decided
decisions:
  - "[[ADR-0124]]"
  - "[[ADR-0202]]"
diagnostic: E-GERAET-01
---
# DEVICE-57 Eine Angabe, die die Art nicht kennt

> Eine Angabe, die die Art eines Geräts nicht kennt, meldet der Prüfer mit `E-GERAET-01`.

Satz N57 zu P17 ([[ADR-0124]]). Welche Angaben eine Art kennt, sagt die Tabelle in [[86-devices]].

```fuga finding=E-GERAET-01@1
(OscIn sensor :prot 9000 :port 9000 :out [(abstand Float :init 3.0)])
(port sensor abstand)
```
```fuga finding=E-GERAET-01@2
(AudioOut boxen
  :timeout 2.0)
(ok? boxen)
```
```fuga clean value=true
(AudioOut boxen :device "Saal" :channels 2 :rate 44100)
(ok? boxen)
```

`:guard` und `:arm` bringt ein anderes Paket, und was `:fallback` an einem Gerät heißt, sagt noch kein Satz ([[FALLBACK-01]]); dort hält das Modell an (Kasten `fallback` in [[86-devices]]).

## Modell

```python
@rule('DEVICE-57')
def unknown_option(facts):
    for d in facts.notes.get('devices', []):
        kind = d.items[0].text
        for key, value in read_parts(d, 1)[1]:
            if key.text not in DEVICES[kind].options + ELSEWHERE:
                yield Finding('E-GERAET-01', key.line, f'{kind} kennt keine Angabe {key.text}; es gibt {", ".join(DEVICES[kind].options)}')
```
