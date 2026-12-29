---
type: rule
id: PORT-51
title: "Eine Deklaration, die nichts liefert"
status: decided
decisions:
  - "[[ADR-0124]]"
diagnostic: E-PORT-03
---
# PORT-51 Eine Deklaration, die nichts liefert

> Liest `port` oder `:from` eine Deklaration, die keinen solchen Ausgang hat, meldet der Prüfer `E-PORT-03`.

Satz N106 ([[ADR-0124]]). Ein Control ist ein Ausgang von `show`; man liest es mit `control` ([[PORT-26]]). Ein `Stored` liest man mit `stored`.

```fuga finding=E-PORT-03@2
(Control hell :default 0.5)
(port hell wert)
```
```fuga finding=E-PORT-03@2
(AudioOut boxen)
(port boxen level)
```
```fuga finding=E-PORT-03@2
(Stored punkte :type Int :else 0)
(defisland a :tick 60 :in [(n Int :from punkte :init 0)] :out [(m Int :init 0)] (send n -> m))
```
Eine `Venue` liefert nichts, gleich wie viele `Output` sie nennt:

```fuga finding=E-PORT-03@2
(Venue saal (Output wand :display 1))
(port saal wand)
```
```fuga clean value=0.5
(Control hell :default 0.5)
(control hell)
```

Haben auch zwei Islands diesen Namen, zeigt erst die Reparatur, was gelesen wird ([[TYPE-33]]):

```fuga finding=E-NAME-02@2,E-NAME-02@3
(defisland saal :tick 60 :out [(n Int :init 0)] (send 1 -> n))
(defisland saal :tick 60 :out [(m Int :init 0)] (send 1 -> m))
(Venue saal (Output wand :display 1))
(port saal n)
```

## Modell

```python
@rule('PORT-51')
def source_without_outputs(facts):
    heads = heads_in(facts)
    for node, line, name, output in sources_named(facts):
        if name not in written_islands(facts.top) and name not in heads.devices and name not in heads.triggers and of_known_kind(name, facts):
            yield Finding('E-PORT-03', line, f'{name} hat keinen Ausgang {output}')
```
