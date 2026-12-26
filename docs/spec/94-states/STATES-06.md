---
type: rule
id: STATES-06
title: "Wann eine Zeile zutrifft"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`Tick` in [[94-states]]"
---
# STATES-06 Wann eine Zeile zutrifft

> Eine Zeile trifft zu, wenn das Muster ihrer Gruppe auf den Zustand passt und alles zutrifft, was hinter ihrem Ziel steht.

S5 des Pakets ([[ADR-0145]], Karte 1). Hier muss die Zeit um sein und `n` bei 10 stehen:

```fuga clean value=1,1,1,1,1,1,1,1,1,1,2
(defenum Z (A) (B))
(let [n (+ (prev n -1) 1)]
  (match (states (A) ((A) (to (B) :after 0.1 :when (>= n 10)))) ((A) 1) ((B) 2)))
```

```fuga clean value=1,1,1,1,1,1,2
(defenum Z (A) (B))
(let [n (+ (prev n -1) 1)]
  (match (states (A) ((A) (to (B) :after 0.1 :when (>= n 2)))) ((A) 1) ((B) 2)))
```

`_` und ein Name passen auf jeden Zustand, ein Fall mit einem Fall im Payload nur auf diesen:

```fuga clean value=1,2,3,3
(defenum Akt (Intro) (Malen))
(defenum Z (Aus) (Show Akt))
(match (states (Aus)
         ((Aus) (to (Show (Intro)) :when true))
         ((Show (Intro)) (to (Show (Malen)) :when true)))
  ((Aus) 1) ((Show (Intro)) 2) ((Show (Malen)) 3))
```

Trifft keine Zeile zu, gilt der Zustand weiter; er darf auch einer ohne Gruppe sein:

```fuga clean value=1,2,2,2
(defenum Z (A) (B))
(match (states (A) ((A) (to (B) :when true))) ((A) 1) ((B) 2))
```
