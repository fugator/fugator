---
type: rule
id: LIGHT-02
title: "Licht ohne Adresse"
status: proposed
decisions:
  - "[[ADR-0152]]"
---
# LIGHT-02 Licht ohne Adresse

> Ohne `:address` sendet ein `DmxOut` an alle Lichtgeräte im Netz.

Johannes' Antwort vom 24.12.2026 ([[ADR-0152]]). So leuchtet eine Lampe, sobald ihr Gerät auf dasselbe Universum hört; seine Adresse braucht niemand zu wissen. Mit `:address` geht das Licht nur dorthin:

```pycon
>>> alle, eines, artnet = read('''(DmxOut alle :universe 1 :in [(front Float :at 1)])
... (DmxOut eines :universe 1 :address "10.0.0.7" :in [(front Float :at 1)])
... (DmxOut artnet :universe 2 :protocol :art-net :in [(front Float :at 1)])''')
>>> receivers(alle), receivers(eines), receivers(artnet)
('alle', '10.0.0.7', 'alle')
```

Darum fehlt einem `DmxOut` ohne `:address` nichts, und er ist eingerichtet ([[DEVICE-58]]):

```fuga clean value=true
(DmxOut licht :universe 1 :in [(front Float :at 1)])
(ok? licht)
```

## Modell

```python
def receivers(tree):
    """To which devices for light a DmxOut sends: to the one at its address, or to all."""
    written = option(read_parts(tree, 1)[1], ':address')
    return 'alle' if written is None else string_of(written.text)
```
