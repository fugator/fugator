---
type: rule
id: EVERY-24
title: "Die Zahl hinter `:phase`"
status: decided
decisions:
  - "[[ADR-0113]]"
diagnostic: E-FORM-03
---
# EVERY-24 Die Zahl hinter `:phase`

> Die Zahl hinter `:phase` ist eine ganze Zahl im Text, mindestens 0; anderes meldet der Prüfer mit `E-FORM-03`.

Satz N35 zu P6 ([[ADR-0113]]), wie n in [[EVERY-21]]. Ein Loch dort ist kein Fehler, sondern macht den ganzen Aufruf unfertig ([[HOLE-05]]).

```fuga clean value=true,false,true
(pulse-every 2 :phase 0)
```

```fuga finding=E-FORM-03@1
(pulse-every 2 :phase -1)
```

```fuga finding=E-FORM-03@1
(pulse-every 2 :phase 1.0)
```

```fuga finding=E-FORM-03@2
(let [k 1]
  (pulse-every 2 :phase k))
```

```fuga finding=E-FORM-03@1
(pulse-every 2 :phase true)
```

n bleibt daneben, was es ist:

```fuga finding=E-FORM-03@1
(pulse-every 0 :phase 1)
```

Für das, was um sie steht, ist die Form dann ein Loch ([[FIND-12]]): Dass `pulse-every` ein `Bool` gibt und `+` eine Zahl nimmt, ist kein zweiter Befund.

```fuga finding=E-FORM-03@1
(+ 1 (pulse-every 2 :phase -1))
```

Eine andere Angabe als `:phase` nimmt `pulse-every` nicht ([[EVERY-14]]):

```fuga finding=E-AUFRUF-01@1
(pulse-every 2 :pause 1)
```

## Modell

```python
@rule('EVERY-24')
def phase_in_text(facts):
    for node in facts.notes.get('misphased', []):
        yield Finding('E-FORM-03', node.line, f'hinter :phase steht eine ganze Zahl im Text, mindestens 0, nicht {text_of(node.items[3])}')
```
