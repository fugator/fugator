---
type: rule
id: GPU-58
title: "Der Startwert eines readback gilt wie der eines prev"
status: decided
decisions:
  - "[[ADR-0058]]"
implementation: "scan_readback in [[66-gpu]] schreibt ein readback als prev mit seinem Startwert auf; so melden [[PREV-06]], [[PREV-09]], [[EVERY-03]], [[ENTER-09]] und [[DEFOP-18]] Zustand darin mit E-REIN-05, und an einer Wirkung darin hält das Modell an (Kasten effect-purity in [[62-effects]])."
---
# GPU-58 Der Startwert eines readback gilt wie der eines prev

> Der Startwert eines `readback` gilt wie der Startwert eines `prev`: rein, Lesen erlaubt.

Satz N19 zu P15 ([[ADR-0058]]); der Code ist `E-REIN-05`, wie PORT-31 im Paket Islands es für `:init` an einem Leser sagt. Das Beispiel zu P15:

```fuga finding=E-REIN-05@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (readback (mean a :else 0.0) (let [n (+ (prev n 0.0) 1.0)] n)))
```

Lesen ist erlaubt, auch einen Namen mit Zustand ([[GPU-59]]). Der Lauf-Zustand eines `every-when` ([[EVERY-03]]) und ein Operator mit Zustand ([[PREV-09]]) sind dort ebenso `E-REIN-05`:

```fuga finding=E-REIN-05@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (readback (mean a :else 0.0) (every-when true 0.0)))
```

```fuga finding=E-REIN-05@3 size=2x1
(defop zaehler [] -> Float (let [n (+ (prev n 0.0) 1.0)] n))
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (readback (mean a :else 0.0) (zaehler)))
```
