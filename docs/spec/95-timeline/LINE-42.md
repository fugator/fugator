---
type: rule
id: LINE-42
title: "Wann ein Clip rechnet"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`clips_at` und `laid_in_turn` in [[95-timeline]] fragen nur den `fn`, dessen Wert sie brauchen"
---
# LINE-42 Wann ein Clip rechnet

> Der `fn` eines `Clip` rechnet nur, wenn sein `Clip` an `k` gilt und sein Wert in das eingeht, was die Form gibt.

Aus dem Dokument des Pakets ([[ADR-0195]]), wie der Zweig eines `if`, der nicht genommen wird. Scheitert er, fehlt der Wert also nur so lange ([[FAIL-02]]). Hier scheitert der zweite `Clip`; in ihm sendet die Form nicht:

```fuga finding=W-HINWEIS-30@6 effects=1.0->p,1.0->p,-,-,9.0->p
(Timeline stueck
  (Track licht
    (Clip (fn [t] 1.0) 0:00 :until 0:01)
    (Clip (fn [t] (raise "leer")) 0:01 :until 0:02)))
(let [s (+ (prev s -0.5) 0.5)]
  (send (track stueck.licht (seconds s) :else 9.0) -> p))
```

Liegt ein anderer ganz über ihm, geht sein Wert nicht ein: Ab 4 s ist nichts mehr zu merken. In der Blende von 2 s bis vor 4 s geht er ein:

```fuga finding=W-HINWEIS-30@6 effects=-,-,-,-,2.0->p,2.0->p
(Timeline stueck
  (Track licht
    (Clip (fn [t] (raise "leer")) 0:00 :until 0:10)
    (Clip (fn [t] 2.0) 0:02 :fade-in 2.0)))
(let [s (+ (prev s -1.0) 1.0)]
  (send (track stueck.licht (seconds s) :else 9.0) -> p))
```

An `texture` und `audio` geht jeder `Clip` ein, der gilt, denn dort liegen alle übereinander ([[LINE-17]], [[LINE-18]]). Auch unter einem Bild, das ihn ganz verdeckt, fehlt mit seinem Wert der der Form:

```fuga clean value=true size=1x1
(Timeline stueck
  (Track v
    (Clip (fn [t] (raise "leer")) 0:00 :until 0:10)
    (Clip (fn [t] (generate (rel 1.0) (fn [p] (rgba 1.0 1.0 1.0 1.0)))) 0:01)))
(= "leer" (match (catch (texture stueck.v (seconds 5.0))) ((Ok v) "da") ((Err f) f.text)))
```
