---
type: rule
id: PORT-21
title: ":read und :init nur an Wert-Ports"
status: decided
decisions:
  - "[[ADR-0056]]"
diagnostic: E-FORM-03
---
# PORT-21 :read und :init nur an Wert-Ports

> `:read` und `:init` stehen nur an Wert-Ports; an Events meldet der Prüfer `E-FORM-03`.

Aus P3 ([[ADR-0056]]), als Satz N29. Vor der ersten Nachricht liest ein Event-Port keine Events ([[PORT-05]]); einen Startwert braucht er nicht.

Am Eingang (das Beispiel des Dokuments):

```fuga finding=E-FORM-03@2
(defisland welt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defisland b :tick 60 :in [(e (Events Int) :from welt :init 0)] :out [(m Int :init 0)] (send 1 -> m))
```

An `port`:

```fuga finding=E-FORM-03@2
(defisland welt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(count (port welt e :read :all))
```

Am Ausgang:

```fuga finding=E-FORM-03@1
(defisland welt :tick 120 :out [(e (Events Int) :init 0)] (send 1 -> e))
```

```fuga clean value=0,2,2
(defisland welt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(count (port welt e))
```

## Modell

Am Eintrag im Kopf legt der Prüfer `:read` und `:init` an Events zu den Formen, die nicht so geschrieben sind (`entries` in [[60-islands]]); am Leser meldet er sie hier.

```python
@rule('PORT-21')
def options_at_events(facts):
    heads = island_heads(facts.top)
    for node in facts.notes.get('port-reads', []):
        (q, n), pairs = read_parts(node, 2)
        entry = output_of(heads, q.text, n.text)
        if entry is not None and is_events(entry) and (option(pairs, ':read') or option(pairs, ':init')):
            yield Finding('E-FORM-03', node.line, f':read und :init stehen nur an Wert-Ports, nicht an (port {q.text} {n.text})')
```
