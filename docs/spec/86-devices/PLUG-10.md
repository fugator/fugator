---
type: rule
id: PLUG-10
title: "Die erste Zeile nach dem Öffnen"
status: proposed
decisions:
  - "[[ADR-0176]]"
implementation: "keiner: Wann ein Gerät offen ist und wann eine Zeile kommt, weiß der Host; ein Drehbuch schreibt, was das Gerät liefert"
---
# PLUG-10 Die erste Zeile nach dem Öffnen

> Kommt der Anfang der ersten Zeile an ein Gerät der Art `Serial` weniger als 50 Millisekunden, nachdem es offen ist, liefert das Gerät aus ihr nichts.

Zu #823, Punkt 2 ([[ADR-0176]]). Steckt jemand das Kabel ein, während der Arduino gerade schreibt, fehlt der ersten Zeile ihr Anfang. Hat sie dann weniger Wörter, fällt sie nach [[DEVICE-07]] weg; bei einem einzigen Eintrag passt sie aber immer. Aus `10.25` wird so `25`:

```pycon
>>> abstand, = read('(Serial arduino :device "COM3" :out [(abstand Float :init 0.0)])')
>>> line_delivered(abstand, '10.25'), line_delivered(abstand, '25')
([('abstand', 10.25)], [('abstand', 25.0)])
```

Dass vorn etwas fehlt, sieht man der Zeile nicht an, nur ihrer Zeit. Es zählt ihr erstes Zeichen: Eine lange Zeile kann nach 50 Millisekunden erst zu Ende sein und doch mittendrin begonnen haben. Eine ganze Zeile, die so früh kommt, fällt mit weg: Ein Arduino, der beim Öffnen nur einmal sagt, wie es steht, wartet so lange. Jedes Mal, wenn das Gerät neu da ist, zählt es von vorn.

```fuga clean value=0.0,10.25
(Serial arduino :device "COM3" :out [(abstand Float :init 0.0)])
(port arduino abstand)
;; @ 1 arduino abstand 10.25
```
