---
type: rule
id: PLUG-11
title: "Was getippt ist"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "keiner: Was ein Tastendruck schreibt, sagt das System dem Host"
---
# PLUG-11 Was getippt ist

> `text` eines `Keyboard` liefert, was ein Tastendruck sichtbar schreibt, auch ein Leerzeichen, und nichts bei Enter, Tab, Rücktaste und bei einer Taste, die mit Strg oder der Taste des Systems gedrückt ist.

Zu #823, Punkt 3 ([[ADR-0176]]). [[DEVICE-29]] sagt, `text` liefere, was getippt ist. Das System gibt auch zu Enter und Tab ein Zeichen und zu Strg-S ein S. Wer aus `text` ein Wort zusammensetzt, will beides nicht darin haben; `pressed` nennt weiter jede Taste, auch Enter:

```fuga clean value="","","h","ho","ho"
(Keyboard tasten)
(defisland zeile :tick 60
  :in  [(text (Events String) :from tasten)]
  :out [(wort String :init "")]
  (let [w (fold (prev w "") text (fn [w t] (str w t)))]
    (send w -> wort)))
(port zeile wort)
;; @ 1 tasten text "h"
;; @ 1 tasten pressed "h"
;; @ 2 tasten text "o"
;; @ 2 tasten pressed "o"
;; @ 3 tasten pressed "Enter"
```
