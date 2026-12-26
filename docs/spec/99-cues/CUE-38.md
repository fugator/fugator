---
type: rule
id: CUE-38
title: "Wohin Send nicht geht"
status: decided
decisions:
  - "[[ADR-0170]]"
diagnostic: E-PORT-04
---
# CUE-38 Wohin Send nicht geht

> Nennt `Send` keinen Eingang einer Island, einen mit `:from` oder ein Gerät, das keine Nachrichten nimmt, meldet der Prüfer `E-PORT-04`.

Satz N38 zu P6 ([[ADR-0170]]). Der Reihe nach: ein Eingang, den es nicht gibt, einer, der schon von einem Gerät liest, eine Island ohne Eingang, `main`, ein Gerät, das nur liefert, ein Name, den nichts erklärt, und ein Gerät mit einem Eingang:

```fuga finding=E-PORT-04@6,E-PORT-04@7,E-PORT-04@8,E-PORT-04@9,E-PORT-04@10,E-PORT-04@11,E-PORT-04@12,E-PORT-04@13
(OscIn knopf :port 9000 :out [(druck (Events Int))])
(OscOut saal :address "10.0.0.5" :port 9000)
(defisland welt :tick 120 :in [(cmd (Events Int)) (druck (Events Int) :from knopf)]
  (+ (count cmd) (count druck)))
(Cues M (Cue 1 :do [
  (Send welt cdm 1)
  (Send welt druck 1)
  (Send welt 1)
  (Send main x 1)
  (Send knopf (osc "/a"))
  (Send nirgends 1)
  (Send saal x (osc "/a"))
  (Send saal x 1)]))
```

Hinter einer Taste gilt dasselbe, und kann der Name aus einem Modul kommen, das nicht im Programm steht, meldet ihn der Prüfer nicht ([[MOD-52]]):

```fuga finding=E-PORT-04@1
(Bindings Desk (Bind (key :a) (Send welt cmd 1)))
```

```fuga finding=E-MODUL-01@1
(use buehne)
(Bindings Desk (Bind (key :a) (Send welt cmd 1)))
```

Eine Island oder ein Gerät aus einem anderen Modul braucht `use` (P3 in [[ADR-0170]], [[MOD-14]]):

```fuga finding=E-NAME-07@4,E-NAME-07@5
(module haupt)
(use mitte)
(Cues M (Cue 1
  :do [(Send welt cmd 1)]
  :then [(Send saal (osc "/ende"))]))
;; ---
(module mitte)
(use buehne)
;; ---
(module buehne)
(OscOut saal :address "10.0.0.5" :port 9000)
(defisland welt :tick 120 :in [(cmd (Events Int))] (count cmd))
```

```fuga clean
(module haupt)
(use buehne)
(Cues M (Cue 1
  :do [(Send welt cmd 1)]
  :then [(Send saal (osc "/ende"))]))
;; ---
(module buehne)
(OscOut saal :address "10.0.0.5" :port 9000)
(defisland welt :tick 120 :in [(cmd (Events Int))] (count cmd))
```

An einen Eingang ohne `:from` und an ein Gerät, das Nachrichten nimmt:

```fuga clean
(OscOut saal :address "10.0.0.5" :port 9000)
(defisland welt :tick 120 :in [(cmd (Events Int))] (count cmd))
(Bindings Desk (Bind (key :a) (Send welt cmd 1)) (Bind (key :b) (Send saal (osc "/a"))))
```

Was ein anderer Befund oder ein Kasten schon sagt, meldet der Prüfer hier nicht noch einmal: einen Namen, den es zweimal gibt ([[ISLAND-16]]), eine Island, die falsch geschrieben ist ([[FIND-12]]), und eine Deklaration, die das Modell nicht kennt (Kasten `library` in [[20-expressions]]):

```fuga finding=E-NAME-02@2
(defisland welt :tick 60 1)
(defisland welt :tick 120 :in [(cmd (Events Int))] (count cmd))
(Cues M (Cue 1 :do [(Send welt cmd 1)]))
```

```fuga finding=E-NAME-02@2
(OscIn saal :port 9000 :out [(druck (Events Int))])
(OscOut saal :address "10.0.0.5" :port 9001)
(Cues M (Cue 1 :do [(Send saal cmd 1)]))
```

```fuga finding=E-FORM-03@1
(defisland welt :tick 120 :foo 1 :in [(cmd (Events Int))] (count cmd))
(Cues M (Cue 1 :do [(Send welt cmd 1)]))
```

```fuga open=library
(Actor beamer :transport (Tcp :address "10.0.0.20" :port 4352))
(Cues Technik (Cue 1 "Projektor an" :do [(Send beamer (PowerOn))]))
```

## Modell

```python
@rule('CUE-38')
def send_to_nothing(facts):
    heads = heads_in(facts)
    for action in [a for a in actions_in(facts.top) if send_of(a) is not None]:
        target, port, value = send_of(action)
        entry = input_named(heads, target, port)
        fits_there = takes_messages(heads, target) if port is None else entry is not None and entry.get(':from') is None
        if not fits_there and not from_elsewhere(target, facts) and not told_there(target.text, facts):
            yield Finding('E-PORT-04', action.line, f'{text_of(action)}: ' + ('dieses Gerät gibt es nicht, oder es nimmt keine Nachrichten' if port is None
                                                                             else f'{target.text} hat keinen Eingang {port.text}, an den show schicken kann'))


def told_there(name, facts):
    """Does something else already say that this name means nothing certain? Two of the name (ISLAND-16, MOD-15), an
    island written wrongly, which is a hole (FIND-12), or a declaration the model does not know (box library)."""
    islands = written_islands(facts.top).count(name)
    declared = [t for t in declaring(facts.top) if text_of(t.items[1]) == name]
    return islands + len(declared) > 1 or islands == 1 and name not in heads_in(facts) \
        or len(declared) == 1 and not of_known_kind(name, facts)
```
