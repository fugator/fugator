---
type: rule
id: SRC-23
title: "port an einem Trigger"
status: decided
decisions:
  - "[[ADR-0099]]"
diagnostic: E-PORT-03
implementation: "`port_at_trigger` in [[SRC-23]] meldet jedes `(port t n)`, dessen `t` ein Trigger ist"
---
# SRC-23 `port` an einem Trigger

> `(port t n)` mit einem Trigger `t` ist `E-PORT-03`.

Aus F2, Antwort 1 ([[ADR-0099]], Karte zu [[NR-69]]): Ein Trigger hat keine Ausgänge; er ist selbst einer, an `show` ([[SRC-19]]). Gelesen wird er mit `(port show t)` oder mit einem Eingang `:from t` ([[SRC-22]]). Die Meldung sagt, wie es richtig heißt.

Ein Name hinter dem Trigger, den es nicht gibt:

```fuga finding=E-PORT-03@2
(Trigger leeren)
(count (port leeren x))
```

Auch der Name des Triggers selbst ist hinter ihm kein Ausgang:

```fuga finding=E-PORT-03@2
(Trigger leeren)
(count (port leeren leeren))
```

Über `show` liest `port` den Trigger, auch ohne dass er auslöst:

```fuga clean value=0,0,0
(Trigger leeren)
(count (port show leeren))
```

So in `korpus/35-speichern.fuga`, Zeile 40: `(for-each [_ (port foto fired)] …)` mit dem Trigger `foto` ist `E-PORT-03`; [[ADR-0099]] nennt es unter `expects`.

## Modell

```python
@rule('SRC-23')
def port_at_trigger(facts):
    heads = island_heads(facts.top)
    for node in facts.notes.get('port-reads', []):
        (q, n), pairs = read_parts(node, 2)
        if q.text in heads.triggers:
            yield Finding('E-PORT-03', node.line, f'{q.text} ist ein Trigger; lies ihn mit (port show {q.text})')
```
