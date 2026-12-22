---
type: rule
id: PORT-50
title: "Der Startwert eines eigenen Eintrags"
status: decided
decisions:
  - "[[ADR-0124]]"
implementation: "`no_start_value` in [[PORT-07]]; den Eintrag gibt `output_of` in [[61-ports]]"
---
# PORT-50 Der Startwert eines eigenen Eintrags

> [[PORT-07]] gilt auch für einen Eintrag unter `:out`.

Satz N17 zu F2 ([[ADR-0124]]). Deine Antwort „Ein Startwert muss dastehen“ auf Karte 2: Ein `Float`, den niemand gesetzt hat, wäre beim Einschalten 0.0, und bei einem Abstandssensor heißt das, dass jemand direkt davor steht. Mikrofon, Tasten und Kamera bringen ihren Startwert mit ([[DEVICE-37]]).

```fuga finding=E-PORT-02@2
(OscIn sensor :port 9000 :out [(abstand Float)])
(< (port sensor abstand) 1.0)
;; @ 6 sensor abstand 3.0
```
```fuga clean value=false,false,false
(OscIn sensor :port 9000 :out [(abstand Float :init 3.0)])
(< (port sensor abstand) 1.0)
;; @ 6 sensor abstand 3.0
```

Der Startwert darf auch am Leser stehen, und wer den Eintrag nicht mit `:latest` liest, braucht keinen:

```fuga clean value=3.0,3.0
(OscIn sensor :port 9000 :out [(abstand Float)])
(port sensor abstand :init 3.0)
```
```fuga clean value=0,1,0
(OscIn sensor :port 9000 :out [(abstand Float)])
(count (port sensor abstand :read :all))
;; @ 1 sensor abstand 3.0
```
```fuga finding=E-PORT-02@2
(OscIn sensor :port 9000 :out [(abstand Float)])
(defisland a :tick 60 :in [(abstand Float :from sensor)] :out [(n Float :init 0.0)] (send abstand -> n))
(port a n)
```
