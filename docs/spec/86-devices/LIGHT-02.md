---
type: rule
id: LIGHT-02
title: "sACN ohne Adresse"
status: proposed
decisions:
  - "[[ADR-0152]]"
---
# LIGHT-02 sACN ohne Adresse

> Ohne `:address` geht sACN an alle Lichtgeräte im Netz.

Johannes' Antwort vom 24.12.2026 ([[ADR-0152]]). Die Norm nennt für jedes Universum eine Adresse, an der jedes Gerät mithören kann. So leuchtet eine Lampe, sobald ihr Gerät auf dieses Universum eingestellt ist, und seine eigene Adresse braucht niemand zu wissen. Steht eine da, geht das Licht nur dorthin:

```pycon
>>> alle, eines = read('''(DmxOut alle :universe 1 :in [(front Float :at 1)])
... (DmxOut eines :universe 1 :address "10.0.0.7" :in [(front Float :at 1)])''')
>>> receivers(alle), receivers(eines)
('alle', '10.0.0.7')
```

Darum fehlt einem `DmxOut` ohne `:address` nichts, und er ist eingerichtet ([[DEVICE-58]]):

```fuga clean value=true
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(ok? licht)
```

Wohin Art-Net ohne Adresse geht, sagt der Satz nicht ([[NR-219]]).

## Modell

```python
def receivers(tree):
    """To which devices for light a DmxOut sends: to the one at its address, or to all."""
    written = option(read_parts(tree, 1)[1], ':address')
    if written is None and protocol_of(tree) == 'Art-Net':
        open_question('NR-219', f'{given_name(tree)} in Zeile {tree.line}')
    return 'alle' if written is None else string_of(written.text)
```
