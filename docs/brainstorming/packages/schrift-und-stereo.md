# Schrift und Stereo: Fragen zum Entscheiden

Paket Schrift und Stereo, [Issue #654](https://github.com/fugator/fugator/issues/654). Stand vor der ersten Karte: 24.12.2026, geprüft an `main` bei 71cfd35. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5). Gebaut wird erst auf dein Wort.

## Kurz

1. Zwei Dinge kann Fuga noch nicht, die eine kleine Installation braucht: Worte ins Bild schreiben und einen Ton nach links oder rechts legen. Das PRD nennt „Schrift im Bild“; „Atem“ konnte „Geöffnet ab 10 Uhr“ nicht an die Wand schreiben und seine Tropfen nicht im Raum verteilen.
2. Vorgeschlagen ist ein Wort für jedes:

   ```fuga
   (Sound tropfen :file "ton/tropfen.wav")
   (AudioOut boxen)
   (output main  (over (texture wand) (text "Geöffnet ab 10 Uhr" :size 0.15 :at (vec2 0.0 -0.8))))
   (output boxen (pan (audio tropfen) 0.5))
   ```

   Der Text steht unten in der Mitte, der Tropfen klingt halb rechts.
3. Vier Punkte bekommen eine Karte (K1 bis K4), bei jedem empfehle ich A: wie man Text schreibt, welche Schrift ohne Angabe gilt, was beim Schieben aus einem Stereo-Ton wird, und ob vier Lautsprecher schon jetzt dazugehören.
4. Ohne Karte entscheidet dein Merge 7 Wurzeln und Konflikte, 13 kleine Fragen, 3 Fragen an die Werkzeuge und 6 Folgerungen. 57 Sätze kommen neu dazu; ihr Wortlaut steht unten.

## Worum es geht

**Umfang.** Schrift: eine Schriftdatei nennen, einen Text setzen, ihn ins Bild zeichnen. Ton: einen Ton zwischen zwei Lautsprecher legen, `Stereo` als Wert im Sample-Takt, und Lautsprecher mit Namen. Deine Karte vom 24.12.2026, 14:16:24 UTC, „Alle drei“: „Text im Bild und Ton links und rechts: Beides kann Fuga noch gar nicht. Hier entstehen nur Vorschläge mit Beispielen, danach kommen ein paar Karten.“

**Grenze.**

| Was | Wohin |
| --- | --- |
| Buchstaben, die sich einzeln bewegen oder färben | später; ein gesetzter Text ist hier schon ein Wert, dessen Zeichen eine Lage haben, und eine Liste daraus käme dazu, ohne einen Satz zu ändern |
| Farbige Emoji, Schrift entlang einer Kurve, mehrere Schriften in einem Satz, Silbentrennung | später; ein Emoji steht einfarbig da oder als Kästchen (N4, N5) |
| Text eintippen (Cursor, Auswahl, Eingabemethoden) | die Bedienoberfläche |
| `Block`, `rms`, `fft`, Klang erzeugen | das Paket zum Klang. Im ersten Bau hört Fugator und spielt Dateien ab (deine Karte vom 16.12., „Hören und abspielen, nicht erzeugen“) |
| Ein Mikrofon oder Mischpult mit mehr als zwei Kanälen | mit dem Paket zum Klang, nach dem Muster von K4 |
| Ein Klang, der von selbst durch einen Raum mit vielen Lautsprechern wandert | später; unter K4 A schreibt man es mit zwei `output` |
| Die Crates, die Schrift lesen, setzen und zeichnen | eine eigene Entscheidung vor dem Bau der Engine (AGENTS.md Regel 27) |

**Stand.** `python model/spec.py run` hält an `text`, `Font`, `layout`, `draw-text`, `pan`, `stereo` und dem Typ `Stereo` an (Kasten `library`); an zwei Kanälen im Sample-Takt hält es am Kasten `sound-types`. `(AudioOut boxen :channels 4)` ist `E-GERAET-02`. Sieben Programme des Korpus und der kleinen Installationen schreiben Text ins Bild, sechs weitere eine Zeile oben in der Ecke (`hud`), drei geben `Stereo` aus.

**Womit ich gerechnet habe.** Das Modell kennt nichts davon; die Ergebnisse habe ich von Hand aus den Sätzen gerechnet und mit einem kleinen Programm nachgerechnet, das neben dem Modell steht (unter „Belege“). Die Beispiele zur Schrift rechnen mit der Probeschrift aus T1: Jedes Zeichen ist ein gefülltes Quadrat, so hoch und breit wie `:size`, 0.8 davon über der Grundlinie und 0.2 darunter; Leerraum ist genauso breit und leer. Das Bild hat 4 × 2 Texel, zeigt also x von −2 bis 2 und y von −1 bis 1; ein Texel ist eine Einheit breit und hoch. `0 1 1 0 | 0 1 1 0` nennt je Texel, wie weit es gedeckt ist, erst die obere Reihe, dann die untere.

**So liest du es.** Nach ADR-0079 bekommt eine Karte, was man beim Schreiben oder auf der Bühne spürt. Alles andere steht hier mit Empfehlung und Grund, und dein Merge entscheidet es; die Entscheidung nennt dann jeden Punkt einzeln (ADR-0047 Satz 4).

**Zusagen.** [[ZS-10]] (Noch einmal gleich): Wo ein Zeichen steht, hängt nur am Text, an den Angaben und am Inhalt der Schriftdatei; der Inhalt einer Datei ist ein Eingang wie bei einem `Image`. Darum bringt Fugator unter K2 A eine Schrift mit und nimmt nicht die des Rechners: Sonst bräche derselbe Satz auf zwei Rechnern an verschiedenen Stellen um. Welche Kante ein Zeichen im Bild hat, rechnet die Engine auf der GPU wie bei einem Strich, mit derselben offenen Toleranz. [[ZS-26]] bis [[ZS-29]] (Swap und Neustart): `layout`, `draw-text`, `text`, `pan` und `stereo` haben keinen Zustand; die Stimme eines Tons bleibt, was sie ist ([[FILE-12]]). [[ZS-30]] (Gehalten gleich): Ein gesetzter Text ist nicht klein und bleibt stehen, solange sich Text und Angaben nicht ändern ([[INCR-07]]); er ist eine Funktion seiner Eingänge, also gibt Neurechnen dasselbe.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Karte | Programm von der Bühne | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| F1 Wie schreibt man Text ins Bild? | **K1** | SZ-07, `(over (text "Pause" :size 0.08))`; `36-bedienung`, der Gruß mit `layout` und `draw-text` | A: Beide laufen. B: `36` ist ein Fehler. C: SZ-07 und vier weitere sind ein Fehler | E12: „`draw-text` […] nativ mit demselben Slot-Vertrag“ |
| F2 Welche Schrift gilt, wenn keine genannt ist? | **K2** | SZ-07, „Pause“ ohne `:font` | A: überall dieselbe. B: auf jedem Rechner eine andere. C: ein Fehler, bis eine Schriftdatei dasteht | [[ZS-10]] unter B |
| F3 Was hörst du, wenn ein Stereo-Ton nach links rückt? | **K3** | `i03-sensor`, ein Film mit Ton an der linken Wand | A: den ganzen Ton, links. B: nur seine linke Hälfte | [[FILE-20]], zu ändern |
| F4 Mehr als zwei Lautsprecher? | **K4** | „Atem“ in einem Raum mit vier Boxen | A: jede Box hat einen Namen wie eine Lampe. B: ein Fehler, zwei sind die Grenze. C: Orte im Raum statt Kanäle | [[DEVICE-22]], unter A und C zu ändern |
| W1 bis W7 | keine | | Konflikte, die entschiedener Text beantwortet, und Folgen der Karten für entschiedene Sätze | jeweils genannt |
| P1 bis P13, T1 bis T3, Z1 bis Z6 | keine | | kleine Fragen, Werkzeuge, Folgerungen | |

K4 steht an keinem Szenario: Keines hat mehr als zwei Lautsprecher, und „Atem“ liegt nicht im Repo. Die Karte fragt nach dem Umfang des Pakets; ohne sie nähme ich A.

An vier Punkten ohne Karte zweifle ich, ob du sie spürst: W2 (die Größe zählt in der Welt, das Bild ist 2 hoch), P3 (ein zu langer Satz bricht um und wird nicht kleiner), P5 (Ziffern sind gleich breit) und P9 (in der Mitte ist ein Ton mit `pan` 3 dB leiser als ohne). Willst du für einen eine Karte, sag es.

## Was schon gilt

| Was gilt | Quelle | Regeln auf `main` |
| --- | --- | --- |
| „Geometrie (Kurve, Mesh, gesetzter Text) ist ein unveränderlicher Wert wechselnder Größe. Er entsteht auf der CPU oder in einem nativen Operator auf der GPU, wird nur bei anderem Wert neu hochgeladen und ist in Delegates nie lesbar.“ | `korpus/befunde.md` E12 | [[DRAW-01]], [[DRAW-04]], [[GPU-39]] |
| „`draw-strokes`, `draw-lines`, `draw-text`, `render` nativ mit demselben Slot-Vertrag“ | E12 | [[DRAW-54]], [[DRAW-55]] für `draw-strokes` |
| „Textsatz ist teuer und haengt nur am String und an der Breite. Ergebnis ist ein Wert wechselnder Groesse (Glyphen mit Lage)“; „Er darf nur bei Aenderung neu gerechnet werden“ | `befunde.md` N36.5, beantwortet am 03.12.2026 | [[INCR-07]] |
| „das Modul `text` bleibt dem Satz (`layout`, `Font`)“ | [[TEXT-01]], Text unter dem Satz | [[LIB-01]] nennt das Modul |
| Ohne `:camera` ist die Welt im Bild von y = −1 bis 1 hoch, die Mitte ist (0, 0), y zeigt nach oben | [[CAM-08]] | [[CAM-01]] bis [[CAM-08]] |
| Eine Quelle aus einer Datei: Pfad, neu lesen, da oder nicht da | [[ADR-0133]] | [[FILE-40]], [[FILE-63]] bis [[FILE-75]] |
| „`Float` klingt an einem Gerät der Art `AudioOut` auf allen Kanälen gleich.“, „An einem Gerät mit einem Kanal klingt `Stereo` als Mittel aus links und rechts.“ | [[ADR-0124]] | [[DEVICE-77]], [[DEVICE-78]] |
| „Ein Ton mit einem Kanal steht auf beiden.“ | Paket Dateien, P8 ([[ADR-0133]]) | keine |
| „Mehr als zwei Kanäle kommen mit dem Paket zum Ton.“ | Paket Geräte, P4 | [[DEVICE-22]] |
| Eine Lampe steht einmal oben, mit Namen und Kanal, und `(output licht.front hell)` spricht sie an | deine Karte 6 vom 22.12. | [[DEVICE-80]], [[PORT-47]] |

Ich frage nichts davon noch einmal.

## Wurzeln mit Karte

### F1 Wie schreibt man Text ins Bild? (K1)

**Warum es offen ist.** Der Korpus schreibt Text auf zwei Arten, und keine ist entschieden. Kurz, in einem Wort: `(over (text "Pause" :size 0.08))` in `16-abend`, `SZ-07`, `10-video`, `12-kunde` und `21-ablauf`. Lang, in zwei Schritten, in `36-bedienung` und `i04-uhr`: `layout` setzt den Text, `draw-text` zeichnet ihn.

**Antworten.**

- **A (Empfehlung) Ein Wort, und darunter zwei Schritte.** `(text "Pause" :size 0.2)` gibt ein Bild, das man mit `over` über ein anderes legt. Wer mehr braucht, setzt mit `layout` und zeichnet mit `draw-text`; `text` ist nichts anderes als beide hintereinander.
- **B Nur das eine Wort.**
- **C Nur die zwei Schritte.**

**An den Programmen.**

| | A | B | C |
| --- | --- | --- | --- |
| SZ-07, `(over (text "Pause" :size 0.08))` | läuft | läuft | ein Fehler; es heißt `(over (draw-text (layout "Pause" :size 0.08)))` |
| `36-bedienung`, Titel in Karten: `(layout k.titel :size 0.03 :width k.size.x)` | läuft | ein Fehler: Eine Karte kann ihren Titel nicht selbst zeichnen | läuft |
| Ein Kasten hinter dem Text, so breit wie er | mit `(extent satz)` | geht nicht: Niemand kennt die Breite | mit `(extent satz)` |
| 50 Namen auf einer Karte | ein `draw-text` über die Liste | 50 Bilder übereinander | ein `draw-text` über die Liste |

**Grund für A.** Das Übliche ist eine Zeile, und kein Programm des Korpus bekommt einen Fehler. Das kurze Wort braucht keine eigenen Regeln, weil es durch die langen erklärt ist.

**Sätze:** N8 bis N38 unter A. Unter B fallen `layout`, `Layout`, `draw-text` und `extent` weg, und N9 bis N24 stehen an `text`. Unter C fallen N34 und N35 weg, und `hud` (N36) ist aus `draw-text` gebaut.

**Beispiel unter A.** Ein Zeichen, `:size` 2, in der Mitte und um eins nach rechts:

```fuga
(text "a" :size 2.0)
(text "a" :size 2.0 :at (vec2 1.0 0.0))
```

Deckung: `0 1 1 0 | 0 1 1 0` und `0 0 1 1 | 0 0 1 1`. Dasselbe gibt `(draw-text (layout "a" :size 2.0) :at (vec2 1.0 0.0))`.

### F2 Welche Schrift gilt, wenn keine genannt ist? (K2)

**Warum es offen ist.** Fünf der sieben Programme mit Text nennen keine Schrift. Was dann gilt, sagt kein Text. Die Liste der Lizenzen aus [[ADR-0083]] gilt für Crates; eine Schriftdatei ist keine.

**Antworten.**

- **A (Empfehlung) Fugator bringt eine mit.** Sie ist auf jedem Rechner dieselbe. Vorschlag: Inter, dieselbe Schrift, die `36-bedienung` und `i04-uhr` als Datei nennen. Sie hat lateinische, griechische und kyrillische Buchstaben und Ziffern gleicher Breite und steht unter der SIL Open Font License 1.1; die erlaubt, sie mit einem Programm weiterzugeben, auch mit einem verkauften, wenn ihr Lizenztext dabeiliegt.
- **B Die Schrift des Rechners,** unter Windows Segoe UI.
- **C Keine.** Wer Text schreibt, nennt eine Schriftdatei.

**An SZ-07, „Pause“ ohne `:font`.**

| | A | B | C |
| --- | --- | --- | --- |
| auf deinem Rechner | Inter | Segoe UI | ein Fehler: `text` braucht `:font` |
| auf dem Rechner im Museum, Linux | Inter, dieselben Umbrüche | eine andere Schrift, der Satz bricht anders um | derselbe Fehler |
| die eigene Schriftdatei fehlt am Aufbauort | Inter springt ein, der Text steht da | Segoe UI springt ein | kein Text an der Wand |
| ein Zeichen, das die eigene Schrift nicht hat, etwa `ł` | kommt aus Inter | kommt aus einer Schrift des Rechners | ein Kästchen |

**Grund für A.** Der erste Text gelingt ohne Datei, und ein Bild sieht am Aufbauort aus wie zu Hause ([[ZS-10]]). Außerdem ist damit immer eine Schrift da, die einspringt.

**Sätze unter A:** N2 bis N4, dazu als Satz der Entscheidung, nicht der Sprache: „Fugator bringt die Schrift Inter mit, in einem Schnitt und mit dem Text ihrer Lizenz, der SIL Open Font License 1.1.“ Unter B: „Nennt ein Text keine Schrift, gilt die, die das System des Rechners für seine Oberfläche nimmt.“ Unter C: „Fehlt an `text` oder `layout` die Angabe `:font`, meldet der Prüfer `E-FORM-03`.“ Dann bleibt offen, was bei fehlender Datei dasteht.

**Beispiel unter A:** `(text "a" :size 2.0)` ohne `:font` und mit `:font schrift`, wenn `schrift` fehlt: beide `0 1 1 0 | 0 1 1 0`, gezeichnet mit der mitgebrachten Schrift. Unter B hängt die Breite am Rechner. Unter C ist die erste Zeile `E-FORM-03`.

### F3 Was hörst du, wenn ein Stereo-Ton nach links rückt? (K3)

**Warum es offen ist.** Ein Ton mit einem Kanal steht in beiden Lautsprechern. Ihn nach links zu legen heißt, ihn rechts leiser zu machen, da ist nichts zu fragen. Ein Film oder ein Musikstück hat zwei verschiedene Hälften: links vielleicht die Gitarre, rechts das Klavier. Was dann „nach links“ heißt, sagt kein Text. Mischpulte kennen beides, das eine als Panorama an einem Mono-Kanal, das andere als Balance an einem Stereo-Kanal.

**Antworten.** Beide schreiben sich `(pan (audio film t) -1.0)`, mit −1.0 für ganz links, 0.0 für die Mitte und 1.0 für ganz rechts, wie x im Bild.

- **A (Empfehlung) Der ganze Ton kommt von einer Stelle.** `pan` mischt beide Hälften und legt sie an die Stelle `p`. Beim Wandern bleibt der Ton gleich laut. Dafür ist er schmal: Auch in der Mitte kommt er aus einem Punkt. Wer die Breite des Stücks behalten will, lässt `pan` weg.
- **B Wie der Balance-Regler am Verstärker.** Die andere Seite wird leiser, bis sie still ist. Ganz links hört man nur, was in der Aufnahme links war.

**An den Programmen.** `film` ist eine Aufnahme mit der Stimme links und der Musik rechts, `tropfen` hat einen Kanal. Angegeben ist, was der linke und der rechte Lautsprecher spielen; S ist die Stimme, M die Musik, T der Tropfen.

| | A | B |
| --- | --- | --- |
| `(pan (audio film t) -1.0)` | links 0.5 S + 0.5 M, rechts still | links S, rechts still: Die Musik ist weg |
| `(pan (audio film t) 0.0)` | beide 0.35 S + 0.35 M | links S, rechts M, wie ohne `pan` |
| `(pan (audio tropfen t) -1.0)` | links T, rechts still | links T, rechts still |
| `(pan (audio tropfen t) 0.0)` | beide 0.71 T | beide T, wie ohne `pan` |
| der Tropfen wandert von links nach rechts | überall gleich laut | in der Mitte 3 dB lauter |

**Grund für A.** In einer Installation sitzt ein Klang an einem Ort: der Tropfen am Ring, der Film an seiner Wand. Unter A geht dabei nie etwas verloren, und dieselbe Vorstellung trägt später mehr Lautsprecher. B passt zum Mischen von Musik.

**Sätze:** N39 bis N43. Unter B heißt N40: „`(pan x p)` spielt links die linke Seite von `x` mal `(min 1.0 (- 1.0 p))` und rechts die rechte mal `(min 1.0 (+ 1.0 p))`.“

**Beispiel.** Ein Sample mit links 0.5 und rechts 0.25, im Sample-Takt:

| `p` | A | B |
| --- | --- | --- |
| −1.0 | (0.375, 0.0) | (0.5, 0.0) |
| 0.0 | (0.2652, 0.2652) | (0.5, 0.25) |
| 0.5 | (0.1435, 0.3465) | (0.25, 0.25) |
| 1.0 | (0.0, 0.375) | (0.0, 0.25) |

### F4 Mehr als zwei Lautsprecher? (K4)

**Warum es offen ist.** `:channels 4` ist heute ein Fehler ([[DEVICE-22]]), denn das Paket „Geräte und Ausgänge“ hat mehr Kanäle auf dieses hier verschoben. In einem Raum stehen oft vier Boxen, oder eine liegt unter der Bank. Kein Szenario braucht es, darum ist es deine Wahl, ob es jetzt dazugehört.

**Antworten.**

- **A (Empfehlung) Jede Box oder jedes Paar bekommt oben einen Namen, wie eine Lampe.**

  ```fuga
  (AudioOut boxen
    :in [(vorn Stereo :at 1) (bank Float :at 3)])
  (output boxen.vorn (audio musik t))
  (output boxen.bank (audio tropfen t))
  ```

  Die Musik klingt auf den Kanälen 1 und 2, der Tropfen aus Kanal 3 unter der Bank.
- **B Jetzt nur links und rechts.** `:channels 4` bleibt ein Fehler, bis jemand mehr braucht.
- **C Orte im Raum.** Oben steht, wo jede Box steht, `(bank :at (vec2 2.0 -1.0))`, und im Programm steht, wo ein Klang ist; Fugator verteilt ihn auf die nächsten Boxen.

**An „Atem“ in einem Raum mit vier Boxen.**

| | A | B | C |
| --- | --- | --- | --- |
| Atmen vorn, Tropfen hinten | zwei `output` | geht nicht | zwei Orte |
| Ein Tropfen wandert einmal um den Raum | von Hand, mit zwei Lautstärken | geht nicht | eine Lage, die sich ändert |
| Probe zu Hause am Laptop | alles klingt auf zwei Kanälen (N55) | wie im Raum | alles klingt auf zwei Kanälen |
| Aufwand | klein, dieselbe Form wie beim Licht | keiner | groß: Rechnen mit Orten, Abstand, Mitte des Raums |

**Grund für A.** Die Form kennst du vom Licht (deine Karte 6 vom 22.12., „Einmal oben, mit Namen“), und wer nur zwei Boxen hat, schreibt weiter `(AudioOut boxen)`. C kann später darauf aufbauen, weil es auch dafür Namen und Kanäle braucht.

**Sätze unter A:** N48 bis N56. Unter B keine; [[DEVICE-22]] bleibt. Unter C stünde an jedem Eintrag ein Ort und an `pan` eine `Vec2`; das wäre ein eigenes Paket.

**Beispiel unter A.** `musik` liefert links 0.5 und rechts 0.25, `tropfen` auf beiden 0.5. Kanäle 1 bis 3: 0.5, 0.25, 0.5. Unter B meldet der Prüfer am Text darüber `E-GERAET-01`, denn `AudioOut` kennt `:in` nicht. Unter C hinge das Ergebnis am Ort jeder Box.

## Wurzeln und Konflikte ohne Karte

**W1 `:size` heißt zweierlei.** `(text "Pause" :size 0.08)` meint die Buchstaben, `(draw g :size (rel 0.5))` das Raster, in das gezeichnet wird ([[DRAW-22]]), und nach E12 hat `draw-text` „denselben Slot-Vertrag“. Empfehlung: An `layout` und `text` ist es die Schrift, an `draw-text` das Ziel wie an `draw`. `text` hat keine Angabe für das Ziel: Sein Bild ist so groß wie die Bezugsgröße, oder es zeichnet mit `:into` in ein anderes. Wer ein kleineres Bild will, nimmt die zwei Schritte.

**W2 Woran man eine Schriftgröße misst.** Kein entschiedener Text sagt es für Text. Empfehlung: an der Welt, wie die Lage ([[CAM-02]]) und die Breite eines Strichs ([[DRAW-70]]). Das Bild ist 2 hoch, also ist `:size 0.2` ein Zehntel der Bildhöhe, von einer Zeile zur nächsten etwas mehr, und ein großes H ist etwa 0.7 davon. Dann sitzt Text neben Strichen richtig, und mit einer Kamera steht er im Raum und wird kleiner, wenn man sich entfernt. Die Gegenposition ist der Anteil an der Bildhöhe: So meinten es die Programme von vor [[ADR-0094]], als ein Bild von 0 bis 1 ging. „Pause“ mit `:size 0.08` ist jetzt halb so groß, wie es dort gedacht war; in `16-abend`, `SZ-07`, `10-video`, `12-kunde` und `21-ablauf` verdoppelt der Bau die Zahl, in `36-bedienung` und `i04-uhr` ebenso samt `:width`.

**W3 `pan` und der Satz über das Rechnen mit Ton.** [[FILE-20]] sagt: „Ein Wert vom Typ `Audio` lässt sich mit einer Zahl malnehmen und zu einem anderen addieren; jede andere Rechnung mit ihm ist `E-TYP-09`.“ `pan` ist eine andere. Empfehlung: der Satz bekommt die dritte Rechnung dazu (N43 ersetzt ihn). Alle seine Beispiele behalten ihr Ergebnis.

**W4 Vier Kanäle und [[DEVICE-22]].** Unter K4 A gilt „Eine Zahl hinter `:channels`, die nicht 1 oder 2 ist, meldet der Prüfer mit `E-GERAET-02`“ weiter für jedes Mikrofon und für ein `AudioOut` ohne `:in`; mit `:in` gilt N52. Das ist eine Ausnahme von einem entschiedenen Satz.

**W5 Ein Wert statt eines `fn`.** An `draw-strokes` steht hinter `:width` und `:color` immer ein `fn` ([[DRAW-59]]); `:width 0.5` ist `E-TYP-09`. `36-bedienung` schreibt `(draw-text gruss :at (vec2 0.0 0.8))`. Empfehlung: An `draw-text` darf beides stehen (N28), weil man dort meistens einen Text zeichnet und nicht viele. An `draw-strokes` ändert das Paket nichts.

**W6 Wo die Namen liegen.** [[TEXT-01]] hebt das Modul `text` für `layout` und `Font` auf. Empfehlung: Alle Namen dieses Teils liegen dort, auch `text`, `draw-text` und `hud`, und `pan`, `stereo` und `Stereo` in `audio`, das [[LIB-01]] schon nennt. Ohne `use` sieht jedes Modul sie trotzdem ([[MOD-05]]). `text` ist ein häufiger Name: `i04-uhr` bindet ihn selbst, `(let [text (str …)] …)`. Das bleibt gültig; dort meint er den eigenen Wert ([[LET-11]]).

**W7 Einen gesetzten Text lesen.** E12 sagt „in Delegates nie lesbar“, [[GPU-39]] genauer: in einem GPU-Körper ein Fehler, „in einem `fn` auf der CPU nicht“. `(extent satz)` liest, wie breit und hoch er ist (N23), und geht damit auf der CPU und in keinem GPU-Körper.

## Kleine Fragen

**P1 Eine Schrift nennen.** `(Font schrift :file "assets/Inter.ttf")` ist eine Quelle aus einer Datei wie `Image`: Pfad ab dem Ordner des Projekts, neu gelesen in `:develop`, in der Show nur mit `:watch true`, mit `ok?` und dem Hinweis `W-HINWEIS-24`, wenn sie fehlt. `:font schrift` nennt sie. Ein fetter Schnitt ist eine zweite Datei. Hinter `:font` steht ein Name im Text; wer zwischen zweien wählt, schreibt `(if fett (layout s :font a) (layout s :font b))`.

**P2 Es fehlt etwas.** Fehlt die Datei, springt die mitgebrachte Schrift ein, und der Host meldet es: Ein Text in der falschen Schrift ist auf der Bühne besser als keiner. Fehlt ein Zeichen, etwa ein polnisches `ł` in einer Zierschrift, kommt es aus der mitgebrachten; hat auch die es nicht, steht ein leeres Kästchen da. Tippt ein Besucher ein Emoji, ist es also ein Kästchen oder einfarbig. Die Gegenposition ist, solche Zeichen wegzulassen; dann sieht niemand, dass etwas fehlt.

**P3 Ein Satz, der zu lang ist.** Ohne `:width` steht alles in einer Zeile, auch über den Rand hinaus. Mit `:width` bricht der Text um, an der letzten Lücke, die passt: nach einem Leerzeichen oder einem `-`. Ein einzelnes Wort, das breiter ist, bricht mitten darin, denn sonst ragte es in das nächste hinein. Unicode hat dafür ein großes Regelwerk (UAX 14); Lücke und Bindestrich reichen für Sprachen mit Leerzeichen, und Chinesisch oder Japanisch, das keine setzt, bricht damit zwischen zwei Zeichen. Die Gegenposition ist, die Schrift zu verkleinern, bis es passt; das macht aus einer Reihe von Schildern eine mit lauter verschiedenen Größen. Wer es will, rechnet `:size` aus `(extent …)`.

**P4 Wo der Text steht.** Ohne Angaben liegt seine Mitte bei `:at`, ohne `:at` in der Mitte des Bilds; so meinen es `(text "Pause")` und `12-kunde`. `:align :left` und `:right` legen den Rand jeder Zeile dorthin, `:anchor :top` und `:bottom` den oberen oder unteren Rand des Ganzen. Untertitel stehen mit `:anchor :bottom` fest auf ihrer Unterkante, auch wenn sie zwei Zeilen haben. Der Zeilenabstand ist der der Schrift, `:line 1.2` macht ihn weiter.

**P5 Ziffern sind gleich breit,** wenn die Schrift solche hat. In den meisten Schriften ist die 1 schmaler. Eine Uhr oder ein Countdown in der Mitte ruckelt dann in jeder Sekunde hin und her (`i04-uhr`). Die Gegenposition: In einer festen Überschrift wirkt „2011“ mit gleich breiten Ziffern etwas löchrig. Dafür gibt es `:digits :natural`.

**P6 Andere Schriften der Welt.** Wie sich Buchstaben verbinden, sagt die Schriftdatei, und die Reihenfolge von Arabisch und Hebräisch sagt Unicode (UAX 9). Damit steht `(text "مرحبا" :font arabisch)` richtig, wenn die Datei die Zeichen hat. Inter hat sie nicht; ohne eigene Datei stehen Kästchen da.

**P7 Ein falsches Keyword** hinter `:align`, `:anchor` oder `:digits` ist `E-SCHRIFT-01`, wie `E-ZEICHNEN-10` hinter `:blend` ([[DRAW-95]], [[DRAW-96]]).

**P8 Eine Zeile für dich.** `(hud bild "Partikel: 5000")` steht in sechs Programmen des Korpus, und wie es aussieht, sagt keines. Empfehlung: klein, weiß, oben links auf dunklem Feld. Es ist Teil des Bilds, und an einem Ausgang sieht es jeder, denn alle sechs geben es dort aus. Eine Anzeige nur für den, der programmiert, gehört zur Bedienoberfläche.

**P9 Wie laut in der Mitte (unter K3 A).** Zwei Boxen mit demselben Ton klingen zusammen lauter als eine. Damit ein wandernder Ton nicht in der Mitte anschwillt, spielt jede dort nur 0.71 davon; so machen es die meisten Mischpulte und die Web Audio API. Die Folge: `(pan x 0.0)` ist 3 dB leiser als `x` allein. Ableton Live zieht es andersherum: In der Mitte bleibt es gleich, und ganz außen wird es 3 dB lauter. Dort schnitte ein `AudioOut` die Spitzen ab ([[DEVICE-79]]), darum nicht so.

**P10 `pan` gleitet.** Eine Stelle, die sich von Tick zu Tick ändert, springt nicht: Beide Lautstärken gehen über einen Tick in einer geraden Linie über, wie ein Faktor nach [[FILE-23]]. Unter −1.0 und über 1.0 gilt der Rand. `(pan (+ a b) p)` legt beide an dieselbe Stelle.

**P11 `Stereo` im Sample-Takt.** `(stereo l r)` baut ein Sample für zwei Boxen, `x.left` und `x.right` lesen es, und man rechnet damit wie mit einem Vektor aus zwei Zahlen. So läuft `(send (stereo ton ton) -> audio)` aus SZ-02, SZ-11 und `18-klang`, sobald das Modell die Sägezähne und Filter daneben kennt. Der Kasten `sound-types` behält nur `Block`.

**P12 Die Anlage hat weniger Kanäle (unter K4 A).** Das Programm nennt vier, der Laptop hat zwei. Dann klingt Kanal 3 auf 1 und 4 auf 2: Man hört beim Proben alles, und links bleibt links. Der Host meldet es. Die Gegenposition, die hinteren Boxen stumm zu lassen, wäre ehrlicher zum Raum und würde zu Hause Fehler verstecken.

**P13 Derselbe Ton aus zwei Boxen (unter K4 A).** Gibt ein Tick dieselbe Stimme an `boxen.vorn` und `boxen.bank` aus, laufen beide genau gleich. Ohne den Satz dürften sie nach [[FILE-08]] um bis zu 40 ms auseinander liegen, und das hört man als Echo.

## Fragen an die Werkzeuge

**T1 Eine Probeschrift im Modell.** Das Modell öffnet keine Datei und kennt die Umrisse von Inter nicht. Es rechnet jede Schrift mit denselben erfundenen Maßen: Jedes Graphem-Cluster ist ein gefülltes Quadrat von einem Geviert, 0.8 über der Grundlinie, 0.2 darunter; Leerraum ist leer und genauso breit; der Zeilenabstand ist ein Geviert; mit `:digits :natural` ist die 1 halb so breit. Das ist die Idee der Schrift „Ahem“, mit der die Browser ihre Tests vergleichen. `;; @ 0 schrift (Font)` im Drehbuch sagt, dass die Datei da ist; ohne Zeile fehlt sie. Damit sind Umbruch, Lage und Bild bestimmt.

**T2 Der Vergleich mit der Engine.** Für die Programme des Modells nimmt sie eine Schriftdatei mit genau diesen Maßen, auch als mitgebrachte. So sind Umbruch und Lage bitgleich zu vergleichen, und das Bild wie bei Strichen. Dass sie Inter richtig liest, zeigen Tests der Engine, die keinen Wert von Fuga nennen (AGENTS.md Regel 30).

**T3 Wie das Modell einen Ton mit `pan` zeigt.** Hinter der Stelle einer Stimme stehen die zwei Lautstärken in Klammern: `Ton[tropfen@1.0(0.38268343|0.9238795)]->boxen`. Eine Stimme ohne `pan` zeigt sich wie bisher.

## Folgerungen zum Bestätigen

- **Z1** `layout` wird neu gerechnet, wenn sich der Text, eine Angabe oder die Schriftdatei ändert, und sonst nicht ([[INCR-06]], [[INCR-07]]). `gruss` in `36-bedienung` bleibt stehen, bis jemand tippt.
- **Z2** `layout` und `text` mit `:font` lesen eine Quelle. In einem `defop` mit `:pure` stehen sie nur ohne ([[PURE-21]], [[PURE-49]]).
- **Z3** Ein `Layout` geht durch Bindungen, Records, Listen und Ports wie eine Kurve ([[DRAW-04]]); ein Texel ist es nicht.
- **Z4** `text` ist ein Raster aus `Color`: `(* 0.5 (text s))` blendet es, `(over bild (text s))` legt es darüber, und `:size` und `:into` am selben Aufruf von `draw-text` sind `E-ZEICHNEN-02`.
- **Z5** Zwei Islands dürfen an zwei Einträge desselben `AudioOut` ausgeben; an denselben ist es `E-PORT-01` ([[PORT-46]]). Ein Eintrag, an den niemand mehr ausgibt, blendet aus ([[DEVICE-64]]), ein Name zweimal ist `E-NAME-02` ([[DEVICE-95]]).
- **Z6** `(silence)` im Sample-Takt ist `(stereo 0.0 0.0)` ([[FILE-21]]), und `(audio q t)` dort hat die Felder `left` und `right` ([[FILE-19]]).

## Neuer Wortlaut

Hinter jedem Satz steht, wozu er gehört, dann ein Beispiel mit seinem Ergebnis, von Hand gerechnet. `schrift` ist `(Font schrift :file "assets/Inter.ttf")`. „Deckung“ ist das Bild mit 4 × 2 Texeln wie oben beschrieben; ohne `:color` ist jedes gedeckte Texel weiß.

### Schrift

- **N1 (P1)** „`(Font f :file pfad)` ist eine Quelle aus einer Datei, eine Schrift, mit den Angaben `:file`, `:watch` und `:preload`.“ `(ok? schrift)`: falsch, solange die Datei fehlt. `(Font schrift :file "a.ttf" :size 0.1)`: `E-GERAET-01`.
- **N2 (K2 A)** „Nennt ein Text keine Schrift, gilt die, die Fugator mitbringt.“ `(text "a" :size 2.0)`: `0 1 1 0 | 0 1 1 0`.
- **N3 (P2)** „Ist die Datei einer Schrift nicht da, noch nicht geladen oder keine Schrift, gilt an ihrer Stelle die mitgebrachte.“ `(text "a" :font schrift :size 2.0)` ohne die Datei: dasselbe Bild wie N2.
- **N4 (P2)** „Hat eine Schrift für ein Zeichen kein Bild, kommt es aus der mitgebrachten, und hat auch die keines, steht dort ihr Bild für ein fehlendes Zeichen, ein leeres Kästchen.“ `(text "🐋")` mit Inter: ein Kästchen.
- **N5 (Grenze)** „Ein Bild mit eigenen Farben zählt dabei wie keines.“ Eine Schrift, die 🐋 nur farbig hat: ein Kästchen.
- **N6 (P1)** „Steht hinter `:font` nicht der Name einer Deklaration `Font`, meldet der Prüfer `E-DATEI-03`.“ `(text "a" :font logo)` mit `(Image logo :file "logo.png")`: `E-DATEI-03`.
- **N7 (P1)** „Eine Schriftdatei endet auf `.ttf` oder `.otf`; eine andere Endung ist `E-DATEI-01`.“ `(Font f :file "inter.zip")`: `E-DATEI-01`.

### Setzen

- **N8 (K1 A)** „`(layout s …)` setzt den `String` `s`: Das Ergebnis, vom Typ `Layout`, sind seine Zeichen mit ihrer Lage, ein unveränderlicher Wert wechselnder Größe.“ `(layout 5)`: `E-TYP-09`; es heißt `(layout (str 5))`.
- **N9 (W2)** „`:size` ist die Größe der Schrift, ihr Geviert, in Einheiten der Welt; ohne Angabe ist sie 0.1.“ `(extent (layout "abc" :size 0.5))`: (1.5, 0.5).
- **N10 (P3)** „Ein Zeilenwechsel in `s` beginnt eine neue Zeile.“ `(text "a\nb" :size 1.0)`: `0 0.5 0.5 0 | 0 0.5 0.5 0`, zwei Quadrate übereinander, 1 breit.
- **N11 (P3)** „Mit `:width b` endet eine Zeile, die sonst breiter als `b` wäre, hinter der letzten Lücke, bis zu der sie passt; eine Lücke ist hinter Leerraum, der nicht geschützt ist, und hinter `-`.“ `(text "ab cd" :size 1.0 :width 2.0)`: zwei Zeilen, `ab` und `cd`, `0 1 1 0 | 0 1 1 0`. `(text "ab-cd" :size 1.0 :width 3.0)`: `ab-` und `cd`, `0.5 1 1 0.5 | 0 1 1 0`. Ohne `:width`: eine Zeile, 5 breit, über beide Ränder hinaus, `0.5 0.25 0.25 0.5 | 0.5 0.25 0.25 0.5`.
- **N12 (P3)** „Hat eine solche Zeile keine Lücke, endet sie vor dem ersten Graphem-Cluster, das nicht mehr passt, frühestens hinter ihrem ersten.“ `(text "abcd" :size 1.0 :width 2.0)`: `ab` und `cd`, `0 1 1 0 | 0 1 1 0`. Mit `:width 0.0` steht jedes Zeichen in einer Zeile.
- **N13 (P3)** „Leerraum am Ende einer Zeile zählt nicht zu ihrer Breite.“ `(extent (layout "ab cd" :size 1.0 :width 2.0))`: (2.0, 2.0), obwohl hinter `ab` ein Leerzeichen steht.
- **N14 (P4)** „Mit `:align :center` liegt die Mitte jeder Zeile bei x = 0, mit `:left` ihr linker Rand, mit `:right` ihr rechter; ohne Angabe gilt `:center`.“ `(text "a" :size 2.0 :align :left)`: `0 0 1 1 | 0 0 1 1`; mit `:right`: `1 1 0 0 | 1 1 0 0`.
- **N15 (P4)** „Mit `:anchor :middle` liegt die Mitte zwischen dem oberen Rand der ersten und dem unteren der letzten Zeile bei y = 0, mit `:top` jener obere Rand, mit `:bottom` jener untere; ohne Angabe gilt `:middle`.“ `(text "ab" :size 1.0 :anchor :top)`: `0 0 0 0 | 0 1 1 0`; mit `:bottom`: `0 1 1 0 | 0 0 0 0`.
- **N16 (P4)** „Wie hoch eine Zeile ist und wie weit die nächste unter ihr steht, sagt die Schrift; mit `:line k` ist es `k`-mal so weit.“ `(extent (layout "a\nb" :size 0.5 :line 2.0))`: (0.5, 1.5).
- **N17 (P7)** „Zeigt der Text hinter `:align`, `:anchor` oder `:digits` ein anderes Keyword als die aus N14, N15 und N19, ist es `E-SCHRIFT-01`.“ `(text "a" :align :links)`: `E-SCHRIFT-01`.
- **N18 (P7)** „Ist das Keyword dort erst im Lauf ein anderes, scheitert der Aufruf in diesem Tick.“
- **N19 (P5)** „Mit `:digits :fixed` nimmt `layout` die Ziffern gleicher Breite, wenn die Schrift solche hat, mit `:digits :natural` die, die sie sonst hat; ohne Angabe gilt `:fixed`.“ `(extent (layout "11" :size 1.0))`: (2.0, 1.0); mit `:digits :natural`: (1.0, 1.0).
- **N20 (P6)** „Welche Bilder für einen Text stehen, wie breit sie sind und wie sie sich verbinden, sagt die Schrift.“
- **N21 (P6)** „In welcher Folge die Zeichen einer Zeile von links nach rechts stehen, sagt Unicode Standard Annex 9.“ `(text "אב" :size 1.0)`: ב links, א rechts.
- **N22 (P3)** „Ein leerer Text hat eine Zeile ohne Zeichen.“ `(extent (layout "" :size 1.0))`: (0.0, 1.0).
- **N23 (W7)** „`(extent l)` ist die `Vec2` aus der Breite der breitesten Zeile und dem Abstand vom oberen Rand der ersten bis zum unteren der letzten.“ Beispiele an N9, N13, N16.
- **N24 (P3)** „Ist `:size` nicht größer als 0, zeichnet der Text nichts, und seine Ausdehnung ist (0, 0).“ So wächst ein Titel aus dem Nichts, `(text "a" :size (* 2.0 k))` mit `k` von 0 an.

### Zeichnen

- **N25 (K1 A)** „`draw-text` zeichnet je Element einer Sammlung einen gesetzten Text, mit `:size`, `:into`, `:blend`, `:order`, `:camera` und `:depth` wie `draw`.“
- **N26 (K1 A)** „`draw-text` liest von einem Element `text`, ein `Layout`, und, wenn es sie gibt, `at`, eine `Vec2` oder `Vec3`, `color`, eine `Color`, und `pose`, eine `Pose`; ohne `at` ist es der Nullpunkt, ohne `color` Weiß.“ `(draw-text [(Schild :text (layout "a" :size 1.0) :at (vec2 -0.5 0.5)) (Schild :text (layout "b" :size 1.0) :at (vec2 0.5 -0.5))])` mit `(defrecord Schild (text Layout) (at Vec2))`: `0 1 0 0 | 0 0 1 0`.
- **N27 (K1 A)** „Statt einer Sammlung nimmt `draw-text` auch ein `Layout`; das ist die Sammlung, in der nur es steht.“ `(draw-text (layout "a" :size 2.0))`: `0 1 1 0 | 0 1 1 0`.
- **N28 (W5)** „Hinter `:text`, `:at`, `:color` und `:pose` steht an `draw-text` ein `fn`, das je Element auf der CPU rechnet, oder ein Wert, der für jedes gilt.“ `(draw-text (layout "a" :size 2.0) :at (vec2 1.0 0.0))`: `0 0 1 1 | 0 0 1 1`. `(draw-text ["a" "b"] :text (fn [s] (layout s :size 1.0)) :at (fn [s] (vec2 (if (= s "a") -0.5 0.5) 0.5)))`: `0 1 1 0 | 0 0 0 0`.
- **N29 (W2)** „Ein gesetzter Text liegt in der Welt in einer Ebene mit z = const., sein Nullpunkt bei `at`, seine Zeilen in Richtung +x, mit +y nach oben; mit einer Pose `e` liegt jeder seiner Punkte q bei `(place e q)`.“ Mit `(pose :rot (turn (vec3 0.0 0.0 1.0) (* 0.5 pi)))` steht die Zeile senkrecht, von unten nach oben.
- **N30 (E12)** „Ein Text deckt einen Probepunkt, wenn der Strahl der Kamera durch ihn die Ebene des Textes zwischen `near` und `far` in einem Punkt trifft, der im Umriss eines seiner Zeichen liegt.“
- **N31 (E12)** „Jeder Probepunkt, den mehrere Zeichen eines Textes decken, mischt einmal.“ In einer Schreibschrift überlappen die Buchstaben; halb durchsichtig sieht man davon nichts.
- **N32 (E12)** „`draw-text`, `text` und `hud` stehen nur auf oberster Ebene; in einem GPU-Körper sind sie `E-ZEICHNEN-04`.“ `(generate (rel 1.0) (fn [p] (text "a")))`: `E-ZEICHNEN-04`.
- **N33 (E12)** „Hat ein Element kein Feld `text` und der Aufruf kein `:text`, ist es `E-ZEICHNEN-05` am Aufruf.“ `(draw-text ["a" "b"])`: `E-ZEICHNEN-05`.
- **N34 (K1 A)** „`(text s …)` ist `(draw-text (layout s …) …)`: `:font`, `:size`, `:width`, `:align`, `:anchor`, `:line` und `:digits` gelten für `layout`, `:at`, `:color`, `:pose`, `:into`, `:blend` und `:camera` für `draw-text`.“
- **N35 (K1 A)** „`:opacity x` an `text` nimmt die Farbe mal `x`.“ `(text "a" :size 2.0 :opacity 0.5)`: `0 0.5 0.5 0 | 0 0.5 0.5 0`.
- **N36 (P8)** „`(hud b s)` ist das Bild `b` und darüber der `String` `s` in Weiß mit `:size` 0.05, 0.05 vom linken und vom oberen Rand, linksbündig.“
- **N37 (P8)** „Hinter dem Text von `hud` liegt ein Feld in Schwarz, halb durchsichtig, auf jeder Seite 0.02 größer als er.“
- **N38 (W6)** „`Font`, `Layout`, `layout`, `extent`, `draw-text`, `text` und `hud` liegen in `text`.“

### Ton links und rechts

- **N39 (K3)** „`(pan x p)` legt ein `Audio` `x` an die Stelle `p`, eine `Float`: −1.0 ist ganz links, 0.0 die Mitte, 1.0 ganz rechts; das Ergebnis ist ein `Audio`.“ `(pan 0.5 0.0)` in `main`: `E-TYP-09`.
- **N40 (K3 A)** „`(pan x p)` spielt links cos((p + 1)·π/4) und rechts sin((p + 1)·π/4) mal das Mittel aus der linken und der rechten Seite von `x`.“ `p` = 0.5: 0.38268343 und 0.9238795; `p` = 0.0: beide 0.70710677; `p` = −1.0: 1.0 und 0.0.
- **N41 (P10)** „Ein `p` unter −1.0 zählt als −1.0, eines über 1.0 als 1.0.“ `(pan x 3.0)` ist `(pan x 1.0)`.
- **N42 (P10)** „An einem `Audio` gehen beide Faktoren vom vorigen Tick zu diesem in einer geraden Linie über.“ Von `p` = −1.0 zu 1.0 in einem Tick spielt in seiner Mitte jede Seite mit 0.5.
- **N43 (W3, ersetzt [[FILE-20]])** „Ein Wert vom Typ `Audio` lässt sich mit einer Zahl malnehmen, zu einem anderen addieren und mit `pan` an eine Stelle legen; jede andere Rechnung mit ihm ist `E-TYP-09`.“ `(+ (pan (audio a t) -1.0) (pan (audio b t) 1.0))`: a links, b rechts.
- **N44 (P11)** „`Stereo` ist ein Sample für zwei Lautsprecher, mit den Feldern `left` und `right` vom Typ `Float`; `(stereo l r)` baut es.“ `(stereo 0.5 0.25).right`: 0.25.
- **N45 (P11)** „Mit `Stereo` rechnen die Operatoren aus [[LIB-33]] wie mit einem Vektor aus `left` und `right`.“ `(* 0.5 (stereo 0.5 0.25))`: (0.25, 0.125).
- **N46 (P11)** „Die Bibliothek hat eine Instanz von `Lerp` für `Stereo`, die je Seite rechnet wie die für `Float`.“ `(mix (stereo 0.0 1.0) (stereo 1.0 0.0) 0.25)`: (0.25, 0.75).
- **N47 (K3)** „In einer Island im Sample-Takt nimmt `pan` ein `Float` oder ein `Stereo` und gibt ein `Stereo`; ein `Float` steht dabei auf beiden Seiten.“ `(pan 0.5 1.0)`: (0.0, 0.5). `(pan (stereo 0.5 0.25) -1.0)`: (0.375, 0.0).
- **N48 (K4 A)** „Ein Gerät der Art `AudioOut` kann seine Lautsprecher nennen: Hinter `:in` steht ein Vektor von Einträgen `(name Typ :at kanal)`.“
- **N49 (K4 A)** „Der Typ eines solchen Eintrags ist `Float`, für den Kanal hinter `:at`, oder `Stereo`, für ihn und den nächsten, links zuerst; ein anderer ist `E-GERAET-02`.“ `(bank Color :at 3)`: `E-GERAET-02`.
- **N50 (K4 A)** „An einem Eintrag klingt, was ein `AudioOut` mit so vielen Kanälen spielen würde.“ `(output boxen.bank x)` mit links 0.5 und rechts 0.25: Kanal 3 spielt das Mittel 0.375 ([[DEVICE-78]]).
- **N51 (K4 A)** „Liegt ein Kanal eines Eintrags unter 1, über der Zahl der Kanäle oder in zwei Einträgen zugleich, meldet der Prüfer `E-GERAET-02`.“ `:in [(vorn Stereo :at 1) (bank Float :at 2)]`: `E-GERAET-02`, Kanal 2 ist zweimal vergeben.
- **N52 (W4)** „An einem `AudioOut` mit `:in` steht hinter `:channels` eine Zahl von 1 bis 64; eine andere ist `E-GERAET-02`.“
- **N53 (K4 A)** „Ohne `:channels` hat ein `AudioOut` mit `:in` so viele Kanäle, wie der höchste seiner Einträge verlangt, und mindestens zwei.“ `:in [(vorn Stereo :at 1) (bank Float :at 3)]`: drei.
- **N54 (K4 A)** „Ein `AudioOut` mit `:in` nimmt nur an seinen Einträgen etwas an; `(output g x)` an es selbst ist `E-PORT-04`.“ Wie bei `DmxOut`.
- **N55 (P12)** „Hat die Anlage nur n Kanäle, spielt der Host einen Kanal k, den sie nicht hat, auf dem Kanal ((k − 1) mod n) + 1 mit.“ Kanal 3 und 4 an einem Laptop: 1 und 2.
- **N56 (P13)** „Gibt ein Tick dasselbe `audio` an mehrere Einträge eines Geräts aus, spielen sie es an derselben Stelle.“
- **N57 (W6)** „`Stereo`, `stereo` und `pan` liegen in `audio`.“

### Codes

| Code | wann | Sätze |
| --- | --- | --- |
| `E-SCHRIFT-01` (neu) | ein Keyword an `layout` oder `text`, das es dort nicht gibt | N17 |
| `E-DATEI-01`, `E-DATEI-03` | die Endung einer Schriftdatei; hinter `:font` steht keine Schrift | N7, N6 |
| `E-ZEICHNEN-04`, `E-ZEICHNEN-05` | in einem GPU-Körper; ein Element ohne Text | N32, N33 |
| `E-GERAET-02`, `E-PORT-04` | ein Eintrag oder eine Zahl der Kanäle; Ton an das Gerät statt an einen Eintrag | N49, N51, N52, N54 |
| `E-TYP-09` | ein Argument vom falschen Typ | N8, N39, N43 |

## Was das aus den Programmen macht

| Programm | was sich unter A ändert |
| --- | --- |
| `16-abend`, `SZ-07`, `10-video`, `21-ablauf` | `text` läuft; `:size` verdoppelt (W2) |
| `12-kunde` | `text` läuft; `:at (vec2 0.5 0.7)` wird `(vec2 0.0 -0.4)`, unter dem Logo |
| `36-bedienung` | `Font`, `layout` und `draw-text` laufen; `draw-cards`, `inside` und `start-karten` fehlen weiter |
| `i04-uhr` | läuft; es hielt nur an der Schrift an |
| `SZ-03`, `SZ-05`, `02-partikel`, `13-geraet`, `23-auswege`, `31-daten` | `hud` läuft |
| `SZ-02`, `SZ-11`, `18-klang` | `Stereo` und `stereo` laufen; Filter und Timeline fehlen weiter |
| „Atem“ | „Geöffnet ab 10 Uhr“ steht an der Wand, und jeder Tropfen klingt, wo sein Ring entsteht |

Was diese Programme sonst noch anhält, etwa `dim`, `blank`, `Timeline` und `Cues`, bleibt.

## Was der Bau an entschiedenen Regeln ändert

- [[FILE-20]]: durch N43 ersetzt; alle Beispiele behalten ihr Ergebnis.
- [[DEVICE-22]]: gilt für ein `AudioOut` mit `:in` nicht mehr (N52); die Beispiele behalten ihr Ergebnis.
- [[DEVICE-20]], [[DEVICE-76]], [[FILE-19]], [[FILE-21]]: Beispiele, die heute am Kasten `sound-types` anhalten, bekommen ein Ergebnis, soweit sie `Stereo` und nicht `Block` brauchen. Damit ist der Pull Request von der Klasse C, auch ohne neue Entscheidung über sie.
- [[62-effects]]: Ein Beispiel nimmt `Font` als Typ, den das Modell nicht kennt; es bekommt einen anderen Namen.

## Belege

Nachgerechnet am 24.12.2026 mit `probe.py`, das Umbruch, Lage und Deckung mit der Probeschrift aus T1 rechnet und die zwei Lautstärken aus N40 und aus K3 B; es liegt bei den Dateien des Projekts und gehört nicht zum Modell. Was heute geschieht, habe ich mit `python model/spec.py run` auf `main` bei 71cfd35 geprüft: `(AudioOut boxen :channels 4)` ist `E-GERAET-02`, `(AudioOut boxen :in […])` ist `E-GERAET-01`, `(output licht 0.5)` an einem `DmxOut` mit Einträgen ist `E-PORT-04`, und `:width 0.5` an `draw-strokes` ist `E-TYP-09`.

Von außen, gelesen am 24.12.2026:

- Inter: <https://rsms.me/inter/>, „over 2000 glyphs covering 147 languages“, `tnum` für Ziffern gleicher Breite, SIL Open Font License 1.1. Dass man eine solche Schrift mit einem Programm weitergeben und verkaufen darf, sagen die Fragen und Antworten zur Lizenz unter 1.4, <https://ctan.math.washington.edu/tex-archive/fonts/stix2-otf/OFL-FAQ.txt>.
- Ahem, die Probeschrift der Browser: 1000 Einheiten je Geviert, 800 über und 200 unter der Grundlinie, fast jedes Zeichen ein gefülltes Quadrat, <https://www.w3.org/Style/CSS/Test/Fonts/Ahem/README>.
- Web Audio, der Mono-Fall: `gainL = cos(π/2 · p')`, `gainR = sin(π/2 · p')`, <https://chromium.googlesource.com/external/w3c/web-platform-tests.git/+/HEAD/webaudio/resources/panner-formulas.js>. Ableton Live: in der Mitte 0 dB, ganz außen +3 dB, <https://ableton.com/ja/manual/audio-fact-sheet>.
