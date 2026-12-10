---
type: rule
id: MATCH-08
title: "Kein Ausgang hängt davon ab"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell kennt `match` nicht (Kasten `patterns` in [[58-match]]) und weder Modi noch Ausgänge"
---
# MATCH-08 Kein Ausgang hängt davon ab

> Außer in `:develop` darf, wie bei jeder Baustelle, kein Ausgang davon abhängen.

Bestätigt als Z12 ([[ADR-0036]]), nach `ne-abschluss.md` 6.1a F1 (b): "In `:develop` darf alles von einer Baustelle abhängen; was abhängt, wartet. In `:rehearsal`, `:show` und `:installation` darf kein Ausgang, keine Wirkung und kein Port von einer Baustelle abhängen". Hängt ein Ausgang an diesem `match`, dem `(Aus)` fehlt, ist das in `:develop` erlaubt und sonst ein Fehler. Das Modell kennt weder Modi noch Ausgänge und kein `match`:

```fuga clean open=library
(defenum Modus (Ruhe) (Wild) (Aus))
(let [m (Ruhe)]
  (match m
    ((Ruhe) 0.0)
    ((Wild) 1.0)))
```
