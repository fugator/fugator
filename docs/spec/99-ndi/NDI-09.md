---
type: rule
id: NDI-09
title: "Ein NdiOut ist ein Bild-Ausgang"
status: decided
decisions:
  - "[[ADR-0204]]"
implementation: "`MORE_DEVICES` in [[86-devices]]"
---
# NDI-09 Ein NdiOut ist ein Bild-Ausgang

> Jeder `NdiOut` ist ein Bild-Ausgang mit seinem Namen, neben `main` oder den `Output` einer `Venue`.

Satz N9 zu F1 und W2 ([[ADR-0204]]), Antwort A der Karte 1, „Eigene Geräte: NdiIn und NdiOut“. Eine Ausnahme von [[DEVICE-72]] und [[DEVICE-73]]: Beide zählen die Bilder, die der eigene Rechner zeigt. Der Beamer zeigt Weiß, und über NDI geht Grau hinaus:

```fuga clean ticks=4 value=true,true,true,false effects=1x1[1.0]->wand;1x1[0.5]->sende,1x1[1.0]->wand;1x1[0.5]->sende,1x1[1.0]->wand;1x1[0.5]->sende,1x1[1.0]->wand;1x1[0.5]->sende
(Venue saal (Output wand :display 1))
(NdiOut sende)
(output wand  (generate (pixels 1 1) (fn [p] 1.0)))
(output sende (generate (pixels 1 1) (fn [p] 0.5)))
(ok? sende)
;; @ 4 sende :gone
```

Ohne `Venue` bleibt `main`, wie es ist:

```fuga clean value=() effects=1x1[1.0]->main;1x1[0.5]->sende size=1x1
(NdiOut sende)
(output main  (generate (rel 1.0) (fn [p] 1.0)))
(output sende (generate (rel 1.0) (fn [p] 0.5)))
```

```fuga finding=E-PORT-04@1
(output sende (generate (pixels 1 1) (fn [p] 0.5)))
```

`ok?` sagt, ob er schicken kann: Es ist falsch, wo NDI auf dem Rechner fehlt, und wahr, auch wenn gerade niemand zusieht. Er nimmt, was jeder Bild-Ausgang nimmt ([[DEVICE-67]]), und liefert nichts:

```fuga finding=E-TYP-09@2
(NdiOut sende)
(output sende 1.0)
```
```fuga finding=E-PORT-04@2
(NdiOut sende)
(send 1.0 -> sende)
```
```fuga finding=E-PORT-03@2
(NdiOut sende)
(port sende image)
```
```fuga finding=E-GERAET-03@2
(NdiOut sende)
(ready? sende)
```

`main` heißt er so wenig wie ein anderes Gerät ([[PORT-52]]):

```fuga finding=E-NAME-05@1
(NdiOut main)
1
```

Kommt nichts Neues, bleibt das letzte Bild stehen ([[DEVICE-63]]), auch im Modus `:installation`, denn die Vorgabe dort gilt für einen `Output` ([[FALLBACK-09]]):

```pycon
>>> [shown_after('(NdiOut sende)', 'sende', 60.0, mode) for mode in (':develop', ':rehearsal', ':show', ':installation')]
[':last-frame', ':last-frame', ':last-frame', ':last-frame']
```

`:fallback` an ihm sagt noch kein Satz (Kasten `fallback` in [[86-devices]]):

```fuga clean open=fallback
(NdiOut sende :fallback [:last-frame 2.0 :black])
(ok? sende)
```
