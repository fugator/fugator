---
type: rule
id: MATCH-08
title: "Kein Ausgang hängt davon ab"
status: decided
decisions:
  - "[[ADR-0036]]"
  - "[[ADR-0080]]"
implementation: "`covered` in [[58-match]] hält an (Kasten `holes`); die Modi kennt das Modell nicht"
---
# MATCH-08 Kein Ausgang hängt davon ab

> Außer in `:develop` darf, wie bei jeder Baustelle, kein Ausgang von einem `match` abhängen, dem Fälle fehlen.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Außer in `:develop` darf, wie bei jeder Baustelle, kein Ausgang davon abhängen.“, aus [[ADR-0036]]. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Bestätigt als Z12 ([[ADR-0036]]), nach `ne-abschluss.md` 6.1a F1 (b): "In `:develop` darf alles von einer Baustelle abhängen; was abhängt, wartet. In `:rehearsal`, `:show` und `:installation` darf kein Ausgang, keine Wirkung und kein Port von einer Baustelle abhängen". Hier hängt der Ausgang `main` an einem `match`, dem der Zweig für `(Aus)` fehlt. Läuft das Programm in `:develop`, ist das erlaubt; in `:rehearsal`, `:show` und `:installation` ist es ein Fehler. Das Modell kennt keine Modi und hält am `match` an (Kasten `holes` in [[58-match]]):

```fuga clean open=holes size=2x1
(defenum Modus (Ruhe) (Wild) (Aus))
(let [m (Ruhe)
      hell (match m
             ((Ruhe) 0.0)
             ((Wild) 1.0))]
  (output main (generate (rel 1.0) (fn [p] hell))))
```

Mit dem Zweig für `(Aus)` ist das `match` keine Baustelle, und der Ausgang darf in jedem Modus daran hängen:

```fuga clean value=() effects=2x1[0.0;0.0]->main size=2x1
(defenum Modus (Ruhe) (Wild) (Aus))
(let [m (Ruhe)
      hell (match m
             ((Ruhe) 0.0)
             ((Wild) 1.0)
             ((Aus) 0.0))]
  (output main (generate (rel 1.0) (fn [p] hell))))
```
