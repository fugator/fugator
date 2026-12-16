---
type: rule
id: FADE-25
title: "Was `:inactive :reset` umschreibt"
status: decided
decisions:
  - "[[ADR-0070]]"
implementation: "`in_branch` in [[63-transitions]] wie `eval_reset_when` in [[RESET-02]]; den Zustand nennt `fade_cells` in [[FADE-30]]"
---
# FADE-25 Was `:inactive :reset` umschreibt

> „`:inactive :reset`“ steht für „`(reset-when (entered?) k)`“.

Die Zeile von kern 1.2 ([[ADR-0070]], Z1.12); dieselbe Zeile nennt `:on-enter :reset`, und wo das steht, sagt kein Text. Jeder Zweig `k` steht dann für `(reset-when (entered?) k)`, mit `(entered?)` im Kontext des Zweigs ([[FADE-27]]). Ausgeschrieben mit einem `if` gibt es dieselben Werte wie das `xfade` unter [[FADE-24]]:

```fuga clean value=1.0,2.0,0.0,0.0,1.0,2.0
(defop zaehler [] -> Float (let [z (+ (prev z 0.0) 1.0)] z))
(let [t (+ (prev t 0) 1)
      a (if (< t 3) true (< 4 t))]
  (if a (reset-when (entered?) (zaehler)) 0.0))
```

Mit `:time` beginnt der Zweig neu, sobald sein Gewicht wieder über 0 steigt. `s` ist `(A)` in den Ticks 1 und 2, `(B)` in 3 bis 7 und danach wieder `(A)`; mit `:time 0.06666667` ist jeder Schritt in `main` 0.25 ([[FADE-29]]). Im achten Tick hat `(A)` das Gewicht 0.25, und `zaehler` beginnt bei 1:

```fuga clean value=1.0,2.0,2.25,2.0,1.25,0.0,0.0,0.25,1.0
(defenum Seite (A) (B))
(defop zaehler [] -> Float (let [z (+ (prev z 0.0) 1.0)] z))
(let [t (+ (prev t 0) 1)
      s (if (< t 3) (A) (if (< t 8) (B) (A)))]
  (xfade s :time 0.06666667 :inactive :reset ((A) (zaehler)) ((B) 0.0)))
```

Was der Zweig vor dem Eintritt schrieb und im Tick des Eintritts nicht wieder schreibt, ist danach weg, wie nach einem Reset ([[RESET-02]]). Hier zählt `n` in den geraden Ticks; im sechsten Tick beginnt es wieder bei 1 und nicht bei 2:

```fuga clean value=0.0,1.0,0.0,0.0,0.0,1.0,0.0,2.0
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (if (< t 5) (Dunkel) (Hell)))]
  (xfade l :inactive :reset
    ((Hell) (if (= (mod t 2) 0) (let [n (+ (prev n 0.0) 1.0)] n) 0.0))
    ((Dunkel) 0.0)))
```

Darum hat ein `xfade` mit `:inactive :reset` Zustand: In einem `fn` ist es `E-REIN-01` ([[FN-02]]), wie `(let [f (fn [x] (if x (reset-when (entered?) 1) 0))] (f true))`:

```fuga finding=E-REIN-01@4
(defenum Look (Hell) (Dunkel))
(let [t (+ (prev t 0) 1)
      l (if (< t 3) (Hell) (Dunkel))]
  (let [f (fn [x] (xfade x :inactive :reset ((Hell) 1.0) ((Dunkel) 0.25)))]
    (f l)))
```
