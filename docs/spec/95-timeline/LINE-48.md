---
type: rule
id: LINE-48
title: "Die Blende eines rechnenden Clips"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`laid_in_turn` in [[95-timeline]], die Anteile in `clips_at`"
---
# LINE-48 Die Blende eines rechnenden Clips

> Ist der im Text späteste `Clip` einer solchen Spur, der an `k` gilt, in seiner Blende, ist `(track t.s k :else x)` `(lerp m v u)`, mit m dem, was ohne ihn dort gälte, v dem Wert seines `fn` und u dem Anteil aus [[LINE-34]], wo beide laufen dem Produkt der beiden.

Aus dem Dokument des Pakets ([[ADR-0195]]). Der erste `Clip` gilt, bis der zweite ganz da ist ([[LINE-15]]). Bei 5 s ist der zweite halb da: `(lerp 1.0 3.0 0.5)`. Bei 7 s gilt er allein, und bei 9 s ist er halb weg, über dem, was hinter `:else` steht: `(lerp 0.0 3.0 0.5)`.

```fuga clean value=[2.0|3.0|1.5]
(Timeline stueck
  (Track licht (Clip (fn [t] 1.0) 0:00) (Clip (fn [t] 3.0) 0:04 :until 0:10 :fade-in 2.0 :fade-out 2.0)))
(for-each [s [5.0 7.0 9.0]] (track stueck.licht (seconds s) :else 0.0))
```

Blendet auch der darunter, gilt unter dem späteren, was der gerade gibt. Bei 5 s ist das `(lerp 0.0 1.0 0.5)`, und darüber `(lerp 0.5 3.0 0.5)`:

```fuga clean value=1.75
(Timeline stueck
  (Track licht (Clip (fn [t] 1.0) 0:00 :until 0:06 :fade-out 2.0) (Clip (fn [t] 3.0) 0:04 :until 0:10 :fade-in 2.0)))
(track stueck.licht (seconds 5.0) :else 0.0)
```

Liegt ein späterer `Clip` ganz da, ist von der Blende darunter nichts zu sehen:

```fuga clean value=[0.25|5.0]
(Timeline stueck (Track licht (Clip (fn [t] 1.0) 0:00 :until 0:10 :fade-in 4.0) (Clip (fn [t] 5.0) 0:02)))
(for-each [s [1.0 2.0]] (track stueck.licht (seconds s) :else 0.0))
```

Laufen beide Blenden eines `Clip` zugleich, zählt ihr Produkt: bei 2 s ½ mal ½ von 4.

```fuga clean value=1.0
(Timeline stueck (Track licht (Clip (fn [t] 4.0) 0:00 :until 0:04 :fade-in 4.0 :fade-out 4.0)))
(track stueck.licht (seconds 2.0) :else 0.0)
```

Der `fn` läuft in der Blende weiter wie ein Film: Bei 1 s ist er 1 s alt, und die Hälfte davon ist da.

```fuga clean value=0.5
(Timeline stueck (Track licht (Clip (fn [t] (seconds t)) 0:00 :fade-in 2.0)))
(track stueck.licht (seconds 1.0) :else 0.0)
```

Was gemischt wird, sagt `Lerp` am Typ, auch an einem eigenen Record ([[IFACE-07]]) und an einer Farbe:

```fuga clean value=[0.5|0.5]
(Timeline stueck (Track licht (Clip (fn [t] (rgba 1.0 0.0 0.0 1.0)) 0:00 :fade-in 2.0)))
(let [c (track stueck.licht (seconds 1.0) :else (rgba 0.0 0.0 0.0 0.0))] [c.r c.a])
```
