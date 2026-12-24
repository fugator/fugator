---
type: rule
id: NATIVE-34
title: "In einer exakten Island nur mit Snapshot"
status: decided
diagnostic: E-EXAKT-02
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-34 In einer exakten Island nur mit Snapshot

> In einer `:exact`-Island ist ein Aufruf, der einen mit `defnative` erklärten Operator mit `:state :opaque` und ohne `:snapshot` erreicht, `E-EXAKT-02`, und der Fehler nennt den Weg.

Satz N34 zu P7 ([[ADR-0131]]), aus `kern.md` 9.4: „mit Zustand nur mit Snapshot“. Eine exakte Island rechnet nach einem Neustart weiter ([[STORE-24]]) und muss ihren ganzen Zustand sichern können. So steht es in F67 der Probe:

```fuga finding=E-EXAKT-02@6 open=native-code
(defnative fluss [(x Float)] -> Float
  :crate "fugator-test" :symbol "Fluss"
  :deterministic :state :opaque)
(defisland welt :tick 120 :replicate :exact
  :out [(wert Float :init 0.0)]
  (send (fluss 1.0) -> wert))
(port welt wert)
```

```fuga clean open=native-code
(defnative fluss [(x Float)] -> Float
  :crate "fugator-test" :symbol "Fluss"
  :deterministic :state :opaque :snapshot)
(defisland welt :tick 120 :replicate :exact
  :out [(wert Float :init 0.0)]
  (send (fluss 1.0) -> wert))
(port welt wert)
```

Fehlt auch `:deterministic`, sind es zwei Fehler, denn jeder verlangt eine eigene Angabe ([[NATIVE-33]]):

```fuga finding=E-EXAKT-02@6,E-EXAKT-02@6 open=native-code
(defnative fluss [(x Float)] -> Float
  :crate "fugator-test" :symbol "Fluss" :state :opaque)
(defop weiter [(x Float)] -> Float (fluss x))
(defisland welt :tick 120 :replicate :exact
  :out [(wert Float :init 0.0)]
  (send (weiter 1.0) -> wert))
(port welt wert)
```

## Modell

```python
@rule('NATIVE-34')
def state_not_saved(facts):
    for line, way, island in calls_reaching(lambda options: ':state' in options and ':snapshot' not in options, is_exact, facts):
        yield Finding('E-EXAKT-02', line, f'{way} hat Zustand ohne :snapshot und läuft in der exakten Island {island}')
```
