---
type: rule
id: NATIVE-33
title: "In einer exakten Island nur deterministisch"
status: decided
diagnostic: E-EXAKT-02
decisions:
  - "[[ADR-0131]]"
---
# NATIVE-33 In einer exakten Island nur deterministisch

> In einer `:exact`-Island ist ein Aufruf, der einen mit `defnative` erklärten Operator ohne `:deterministic` erreicht, `E-EXAKT-02`, und der Fehler nennt den Weg.

Satz N33 zu P7 ([[ADR-0131]]), aus `kern.md` 9.4: In einer `:exact`-Island „läuft nativer Code nur, wenn er sich als deterministisch ausweist“. So steht es in F32 der Probe:

```fuga finding=E-EXAKT-02@5 open=native-code
(defnative rausche [(x Float)] -> Float
  :crate "fugator-test" :symbol "rausche" :pure)
(defisland welt :tick 120 :replicate :exact
  :out [(wert Float :init 0.0)]
  (send (rausche 1.0) -> wert))
(port welt wert)
```

Mit der Angabe und in einer Island, die nicht exakt ist, gibt es keinen Befund:

```fuga clean open=native-code
(defnative rausche [(x Float)] -> Float
  :crate "fugator-test" :symbol "rausche" :pure :deterministic)
(defisland welt :tick 120 :replicate :exact
  :out [(wert Float :init 0.0)]
  (send (rausche 1.0) -> wert))
(port welt wert)
```

```fuga clean open=native-code
(defnative rausche [(x Float)] -> Float
  :crate "fugator-test" :symbol "rausche" :pure)
(defisland welt :tick 120
  :out [(wert Float :init 0.0)]
  (send (rausche 1.0) -> wert))
(+ (rausche 1.0) (port welt wert))
```

Durch einen Operator hindurch steht der Befund am Aufruf in der Island, und er nennt den Weg; ebenso am bloßen Namen, der für einen Aufruf steht ([[FN-05]]):

```fuga finding=E-EXAKT-02@6 open=native-code
(defnative rausche [(x Float)] -> Float
  :crate "fugator-test" :symbol "rausche")
(defop laut [(x Float)] -> Float (* 2.0 (rausche x)))
(defisland welt :tick 120 :replicate :exact
  :out [(wert Float :init 0.0)]
  (send (laut 1.0) -> wert))
(port welt wert)
```

```fuga finding=E-EXAKT-02@6 open=native-code
(defnative rausche [(x Float)] -> Float
  :crate "fugator-test" :symbol "rausche")
(defop zweimal [(g (Fn [Float] Float)) (x Float)] -> Float (g (g x)))
(defisland welt :tick 120 :replicate :exact
  :out [(wert Float :init 0.0)]
  (send (zweimal rausche 1.0) -> wert))
(port welt wert)
```

```pycon
>>> wege = gather(read("""(defnative rausche [(x Float)] -> Float :crate "a" :symbol "r")
... (defop laut [(x Float)] -> Float (* 2.0 (rausche x)))
... (defisland welt :tick 120 :replicate :exact :out [(wert Float :init 0.0)]
...   (send (laut 1.0) -> wert))"""))
>>> [f.text for f in not_deterministic(wege)]
['laut, rausche weist sich nicht als deterministisch aus und läuft in der exakten Island welt']
```

`delay` ist auch dort erlaubt ([[NATIVE-01]]).

## Modell

```python
@rule('NATIVE-33')
def not_deterministic(facts):
    for line, way, island in calls_reaching(lambda options: ':deterministic' not in options, is_exact, facts):
        yield Finding('E-EXAKT-02', line, f'{way} weist sich nicht als deterministisch aus und läuft in der exakten Island {island}')
```
