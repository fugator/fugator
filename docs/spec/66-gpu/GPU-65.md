---
type: rule
id: GPU-65
title: "Ein Aufruf in einer :exact-Island, der GPU-Zustand erreicht"
status: decided
diagnostic: E-EXAKT-01
decisions:
  - "[[ADR-0058]]"
implementation: "E-EXAKT-01 meldet das Modell nur für den Zustand eines nativen Operators ([[89-native]]); sonst hält es an einer Island außer main an, die über einen Aufruf einen Wert auf der GPU oder readback erreicht (Kasten island-rasters in [[67-rasters]]); den Weg durch Aufrufe sucht es wie bei [[GPU-23]]."
---
# GPU-65 Ein Aufruf in einer :exact-Island, der GPU-Zustand erreicht

> In einer `:exact`-Island ist ein Aufruf, der GPU-Zustand, einen GPU-Pool oder `readback` erreicht, `E-EXAKT-01`; der Fehler steht am Aufruf und nennt den Weg.

Folgerung Z8 ([[ADR-0058]]), Probe F45. `pegel` liest zurück; aufgerufen in einer Island mit `:replicate :exact` ist das `E-EXAKT-01` am Aufruf, und der Satz nennt `pegel` und `readback`. Eine Rechnung auf der GPU ohne Zustand bleibt dort erlaubt. Für beides prüft das Modell `E-EXAKT-01` nicht; es hält an der Island an (Kasten `island-rasters` in [[67-rasters]]):

```fuga open=island-rasters size=2x1
(defop pegel [] -> Float (readback (mean (generate (rel 1.0) (fn [p] 1.0)) :else 0.0) 0.0))
(defisland sim :tick 120 :replicate :exact
  (pegel))
```

```fuga open=island-rasters size=2x1
(defisland sim :tick 120 :replicate :exact
  (generate (rel 1.0) (fn [p] 0.5)))
```

Der Zustand eines nativen Operators mit `:domain :gpu` ([[NATIVE-31]]) liegt auch auf der GPU, und den zeigt seine Definition. Dort meldet das Modell den Fehler, auch wenn der Operator sich als deterministisch ausweist und einen Snapshot kann; ohne Zustand bleibt es dabei, dass er dort rechnen darf:

```fuga finding=E-EXAKT-01@8 open=native-code
(defnative wirbel [(x Float)] -> (GpuValue Float)
  :crate "fugator-test" :symbol "Wirbel"
  :deterministic :state :opaque :snapshot :domain :gpu)
(defop weiter [(x Float)] -> (GpuValue Float) (wirbel x))
(defisland sim :tick 120 :replicate :exact
  :out [(wert Float :init 0.0)]
  (send 0.5 -> wert)
  (weiter 1.0))
(port sim wert)
```

```fuga clean open=native-code
(defnative wirbel [(x Float)] -> (GpuValue Float)
  :crate "fugator-test" :symbol "wirbel"
  :deterministic :domain :gpu)
(defisland sim :tick 120 :replicate :exact
  :out [(wert Float :init 0.0)]
  (send 0.5 -> wert)
  (wirbel 1.0))
(port sim wert)
```

## Modell

```python
EXACT_ON_GPU = []     # functions(facts) -> (line, way, name of the island) for each call in an exact island that reaches state on the GPU; chapter 89 adds that of native operators


@rule('GPU-65')
def gpu_state_reached(facts):
    for line, way, island in [found for calls in EXACT_ON_GPU for found in calls(facts)]:
        yield Finding('E-EXAKT-01', line, f'{way} hat Zustand auf der GPU und läuft in der exakten Island {island}')
```
