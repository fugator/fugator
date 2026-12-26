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
>>> netz = {'10.0.0.7': [], '10.0.0.8': [1]}    # die Lichtgeräte im Netz; was in den Klammern steht, zählt nur für Art-Net
>>> receivers(alle, netz), receivers(eines, netz)
(['10.0.0.7', '10.0.0.8'], ['10.0.0.7'])
```

Darum fehlt einem `DmxOut` ohne `:address` nichts, und er ist eingerichtet ([[DEVICE-58]]):

```fuga clean value=true
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(ok? licht)
```

Wohin Art-Net ohne Adresse geht, sagt [[LIGHT-06]].

## Modell

```python
WITHOUT_ADDRESS = {'sACN': lambda tree, net: list(net)}
SACN_NUMBERS = range(1, 64000)      # the universes there are (ANSI E1.31)


def receivers(tree, net):
    """The addresses to which a DmxOut sends that is set up (DEVICE-58). `net` has the address of every device for light
    in the net and, for each, the universes it answers to take with Art-Net."""
    if protocol_of(tree) == 'sACN' and integer(options_of(tree)[':universe']) not in SACN_NUMBERS:
        open_question('NR-243', f':universe {options_of(tree)[":universe"]} mit sACN an {tree.items[1].text}')
    address, everyone = options_of(tree).get(':address'), WITHOUT_ADDRESS[protocol_of(tree)]
    return everyone(tree, net) if address is None else [string_of(address)]
```
