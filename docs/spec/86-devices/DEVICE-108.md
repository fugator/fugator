---
type: rule
id: DEVICE-108
title: "Zwei Einträge mit einem Namen"
status: decided
decisions:
  - "[[ADR-0124]]"
diagnostic: E-NAME-02
---
# DEVICE-108 Zwei Einträge mit einem Namen

> Nennt ein Gerät zwei Einträge gleich, meldet der Prüfer `E-NAME-02`.

Satz N108 ([[ADR-0124]]). Wie an einer Island ([[PORT-02]]).

```fuga finding=E-NAME-02@2
(OscIn a :port 9000 :out [(x Float :init 0.0)
  (x Float :at "/y" :init 0.0)])
(ok? a)
```
```fuga finding=E-NAME-02@1
(DmxOut licht :universe 1 :in [(front Float :at 1) (front Float :at 2)])
(ok? licht)
```
```fuga clean value=true
(OscIn a :port 9000 :out [(x Float :init 0.0) (y Float :init 0.0)])
(ok? a)
```

## Modell

```python
@rule('DEVICE-108')
def entries_of_one_name(facts):
    for d in facts.notes.get('devices', []):
        names = [e.name.text for e in own_entries(d) or ()]
        for k, e in enumerate(own_entries(d) or ()):
            if e.name.text in names[:k]:
                yield Finding('E-NAME-02', e.node.line, f'{d.items[1].text} hat schon einen Eintrag {e.name.text}')
```
