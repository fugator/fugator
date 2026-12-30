---
type: rule
id: LINE-55
title: "Die Aufrufstelle im fn eines Clip"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`sites_in` in [[RAND-02]]; das Wort `clip:n` trägt, was der Leser mit `fns_beside` in [[95-timeline]] hinter die Form schreibt"
---
# LINE-55 Die Aufrufstelle im fn eines Clip

> Die Aufrufstelle eines Aufrufs im `fn` eines `Clip` ist die der Form, die die Spur liest, dahinter `/clip:n` mit der Nummer n des `Clip` in seiner Spur, ab 0, und dahinter der Weg im `fn`; `track`, `texture` und `audio` über einer Spur sind dabei eine Art.

Aus der Durchsicht des Pull Requests ([[ADR-0195]], Nachtrag 1). [[RAND-02]] sagt es für Module, Islands und Operatoren; vor einem Aufruf im `fn` steht die Form, die ihn rechnet, wie vor einem im Operator dessen Aufruf:

```pycon
>>> text = '''(Timeline stueck (Track a (Clip (fn [t] 0.0) 0:00)
...   (Clip (fn [t] (let [x (random)] (+ x (random)))) 0:05)))
... (let [y (+ (track stueck.a (seconds 0) :else 0.0) (track stueck.a (seconds 9) :else 0.0))] y)'''
>>> [site for line, site in site_texts(text) if line == 2]
['/main/y#0/clip:1/x#0', '/main/y#0/clip:1#0', '/main/y#1/clip:1/x#0', '/main/y#1/clip:1#0']
```

Was daneben steht, zählt weiter für sich. Ein `Clip`, der dazukommt, ändert keinen Wurf neben der Form:

```fuga clean value=true
(Timeline stueck (Track a (Clip (fn [t] 0.0) 0:00) (Clip (fn [t] (random)) 5:00)))
(let [x (+ (track stueck.a (seconds 1.0) :else 0.0) (random))]
  (= x (hash-float 0 (hash "/main/x#0") 0 0)))
```

```fuga clean value=true
(Timeline stueck (Track a (Clip (fn [t] (random 1)) 0:00)))
(let [x (track stueck.a (seconds 1.0) :else 0.0)]
  (= x (hash-float 0 (hash "/main/x#0/clip:0#0") 0 0 1)))
```

Liest der `fn` selbst eine Spur, steht die Stelle davon dazwischen, und ein Operator bringt die seine mit wie überall:

```fuga clean value=true
(defop wurf [] -> Float (random 1))
(Timeline klein (Track b (Clip (fn [t] (wurf)) 0:00)))
(Timeline gross (Track a (Clip (fn [t] (track klein.b t :else 0.0)) 0:00)))
(let [x (track gross.a (seconds 1.0) :else 0.0)]
  (= x (hash-float 0 (hash "/main/x#0/clip:0#0/clip:0#0/wurf#0") 0 0 1)))
```
