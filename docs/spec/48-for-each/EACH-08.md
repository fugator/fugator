---
type: rule
id: EACH-08
title: ":index und :key beziehen sich auf die erste Sammlung"
status: decided
source: "kern 5.2 Nr. 2 (E2, W4)"
decisions:
  - "[[ADR-0052]]"
implementation: "folgt aus `bound` in [[EACH-13]] und `key_of` in [[EACH-25]]: Beide nehmen Position und Element der ersten Sammlung"
---
# EACH-08 `:index` und `:key` beziehen sich auf die erste Sammlung

> `:index` und `:key` beziehen sich auf die erste.

Der Rest des dritten Satzes von kern 5.2 Nr. 2, wörtlich ([[ADR-0052]], Z15). Der Index ist die Position in der ersten Sammlung, auch wenn eine weitere im Kreis gelesen wird:

```fuga clean value=[7|18|27|38]
(for-each [i (range 4) c [7 8] :wrap true :index k]
  (+ (* 10 k) c))
```

Der Schlüssel gehört zum Element der ersten Sammlung. Hier hängt der Zustand an `x`:

```fuga clean value=[1|2],[2|4],[3|6]
(for-each [x [5 6] y [1 2] :key x]
  (let [n (+ (prev n 0) y)] n))
```
