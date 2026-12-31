---
type: rule
id: LINE-41
title: "Was ein rechnender Clip liest"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "der Leser schreibt den `fn` mit `fns_beside` in [[95-timeline]] hinter die Form, die die Spur liest; dort gelten für ihn die Regeln eines `fn` im Tick"
---
# LINE-41 Was ein rechnender Clip liest

> Der `fn` eines `Clip` liest, was ein `fn` im Tick lesen darf, und er liest es dort, wo `track`, `texture` oder `audio` die Spur liest.

Karte 2 des Pakets ([[ADR-0195]]): „Ja, auch Live-Werte“. Zwei Sekunden mal 0.5 und, sobald `hell` auf 0.25 steht, mal 0.25:

```fuga clean value=1.0,1.0,0.5,0.5
(Control hell :default 0.5)
(Timeline stueck (Track licht (Clip (fn [t] (* (control hell) (seconds t))) 0:00)))
(track stueck.licht (seconds 2.0) :else 0.0)
;; @ 2 hell 0.25
```

Dieselbe Stelle kann also nach einem Sprung zurück einen anderen Wert haben. Wer liest, ist nicht umgebungsfrei ([[PURE-58]]), und das gilt der Form, die die Spur liest:

```fuga finding=E-FREI-01@3
(Control hell :default 0.5)
(Timeline stueck (Track licht (Clip (fn [t] (control hell)) 0:01)))
(defisland a :tick 60 :out [(o Float :init (track stueck.licht (seconds 1.0) :else 0.0))] (send 1.0 -> o))
(port a o)
```

Eine Spur, deren `fn` nichts liest, darf dort stehen:

```fuga clean value=0.5,1.0
(Timeline stueck (Track licht (Clip (fn [t] (* 0.5 (seconds t))) 0:00)))
(defisland a :tick 60 :out [(o Float :init (track stueck.licht (seconds 1.0) :else 0.0))] (send 1.0 -> o))
(port a o)
```

Was ein `fn` nicht darf, darf auch dieser nicht. Zustand darin ist `E-REIN-01` wie in jedem `fn` ([[FN-02]]) und `E-REIN-03`, weil er in einer Deklaration steht ([[PURE-13]]); an einer Wirkung hält das Modell an (Kasten `effect-purity` in [[62-effects]]).

```fuga finding=E-REIN-01@1,E-REIN-03@1
(Timeline stueck (Track licht (Clip (fn [t] (let [x (+ 1.0 (prev x 0.0))] x)) 0:00)))
(track stueck.licht (seconds 5.0) :else 0.0)
```

```fuga clean open=effect-purity
(Timeline stueck (Track licht (Clip (fn [t] (do (send 1.0 -> q) 1.0)) 0:00)))
(track stueck.licht (seconds 5.0) :else 0.0)
```

Was er liest, ist ein Eingang der Form, die die Spur liest ([[INCR-09]]), und was er in jedem Tick teuer rechnet, meldet `check` an seiner Zeile ([[INCR-28]]):

```pycon
>>> tick_inputs(read('(Control hell :default 0.5)\n(Timeline stueck (Track licht (Clip (fn [t] (control hell)) 0:00)))\n(track stueck.licht (seconds 1.0) :else 0.0)'))
{'main': ('control hell',)}
```

```fuga finding=W-KOSTEN-02@3,W-KOSTEN-02@4
(Timeline stueck
  (Track v (Clip (fn [t]
    (fold 0.0
      [1.0 (seconds now)] (fn [a b] (+ a b)))) 0:00)))
(track stueck.v (seconds 1.0) :else 0.0)
```
