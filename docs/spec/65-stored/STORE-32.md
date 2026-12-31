---
type: rule
id: STORE-32
title: "Ein `Save`, das nicht ausgeführt wird"
status: decided
decisions:
  - "[[ADR-0162]]"
implementation: "`eval_save` in [[STORE-01]]"
---
# STORE-32 Ein `Save`, das nicht ausgeführt wird

> Ein `Save`, in dessen Wert eine Zahl nicht endlich ist, wird nicht ausgeführt.

Satz N11 zu W3 ([[ADR-0162]]): `Save` ist ein Befehl, und einem Befehl, dem sein Wert fehlt, folgt nichts. Gespeichert bleibt, was gespeichert war:

```fuga clean value=0.0,1.0,2.0 effects=1.0->hoch,2.0->hoch,-
(Stored hoch :type Float :else 0.0)
(let [t (+ (prev t 0) 1)
      v (stored hoch)]
  (Save hoch (if (= t 1) 1.0 2.0))
  v)
;; === restart 2
(Stored hoch :type Float :else 0.0)
(let [v (stored hoch)]
  (Save hoch (/ 1.0 0.0))
  v)
```

Auch wenn nur ein Teil des Werts nicht endlich ist; anders als eine Zelle nimmt ein `Save` keinen Teil an:

```fuga clean value=[0.0],[0.0] effects=-,-
(Stored paar :type (List Float) :else [0.0])
(let [v (stored paar)]
  (Save paar [1.0 (/ 0.0 0.0)])
  v)
;; === restart 1
```

Ebenso, wo die Zahl in einer Nachricht für ein Gerät steht ([[DEVICE-91]]):

```fuga clean value=/a,/a,/a effects=-,-,-
(Stored m :type OscMessage :else (osc "/a"))
(let [n (+ (prev n 0) 1)
      v (stored m)]
  (when (= n 1) (Save m (osc "/b" (/ 1.0 0.0))))
  v)
```
