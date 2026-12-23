---
type: rule
id: COLL-30
title: "Die Delegates bekommen die Codes des fn"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "folgt aus [[FN-02]]: Ein Delegate ist ein `fn`, und der Prüfer meldet ihn als Delegate (`scan_operation` in [[64-collections]])"
---
# COLL-30 Die Delegates bekommen die Codes des `fn`

> Die Delegates von `filter`, `fold`, `iterate`, `iterate-until` und `iterate-all` bekommen die Codes des `fn`, `E-REIN-01` und `E-REIN-02`.

Der erste Satz von Z11 ([[ADR-0052]]), nach kern 9.1: „jeder Delegate (`fn`): kein eigener Zustand, kein `send`“. Eigener Zustand ist `E-REIN-01`, wie für einen `fn` ([[FN-02]]):

```fuga finding=E-REIN-01@1
(filter [1 2] (fn [x] (< (prev x 0) x)))
```

```fuga finding=E-REIN-01@2
(iterate-until 0 (fn [x i] (+ x 1))
                 (fn [x] (< (prev x 0) 3)) :max 5)
```

Ein Delegate, der nur rechnet, ist rein:

```fuga clean value=[2]
(filter [1 2] (fn [x] (< 1 x)))
```

Eine Wirkung im Delegate wäre `E-REIN-02`; als unrein meldet das Modell keine Wirkung ([[PURE-06]]). Es hält an ihr an, wie an jeder Wirkung im Körper eines `fn` (Kasten `effect-purity` in [[62-effects]]), auch wo der Delegate ein `let` ist, das einen `fn` gibt:

```fuga clean open=effect-purity
(filter [1 2] (let [a 1] (send a -> p) (fn [x] true)))
```

```fuga clean open=effect-purity
(fold 0 [1 2] (let [a 1] (send a -> p) (fn [b x] b)))
```

Was ein Delegate an seinem Ort liest, sagen [[FN-17]] bis [[FN-26]] und [[PURE-11]].
