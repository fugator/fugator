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
3. Vier Punkte bekommen eine Karte (K1 bis K4), bei jedem empfehle ich A: wie man Text schreibt, woran man seine Größe misst, welche Schrift ohne Angabe gilt, und was beim Schieben aus einem Stereo-Ton wird.
4. Ohne Karte entscheidet dein Merge 6 Wurzeln und Konflikte, 11 kleine Fragen, 3 Fragen an die Werkzeuge und 6 Folgerungen. 61 Sätze kommen neu dazu; ihr Wortlaut steht unten.
5. Mehr als zwei Lautsprecher sind nicht dabei (W6). Hast du einen Raum mit vier Boxen im Kopf, sag es, dann kommt dafür eine Karte.

## Worum es geht

**Umfang.** Schrift: eine Schriftdatei nennen, einen Text setzen, ihn ins Bild zeichnen. Ton: einen Ton zwischen zwei Lautsprecher legen, und `Stereo` als Wert im Sample-Takt. Deine Karte vom 24.12.2026, 14:16:24 UTC, „Alle drei“: „Text im Bild und Ton links und rechts: Beides kann Fuga noch gar nicht. Hier entstehen nur Vorschläge mit Beispielen, danach kommen ein paar Karten.“

**Grenze.**

| Was | Wohin |
| --- | --- |
| Buchstaben, die sich einzeln bewegen oder färben | später; ein gesetzter Text ist hier schon ein Wert, dessen Zeichen eine Lage haben, und eine Liste daraus käme dazu, ohne einen Satz zu ändern |
| Farbige Emoji, Schrift entlang einer Kurve, mehrere Schriften in einem Satz, Silbentrennung | später; ein Emoji steht einfarbig da oder als Kästchen (N4, N5) |
| Text eintippen (Cursor, Auswahl, Eingabemethoden) | die Bedienoberfläche |
| Mehr als zwei Lautsprecher | später, siehe W6 |
| `Block`, `rms`, `fft`, Klang erzeugen | das Paket zum Klang. Im ersten Bau hört Fugator und spielt Dateien ab (deine Karte vom 16.12., „Hören und abspielen, nicht erzeugen“) |
| Die Crates, die Schrift lesen, setzen und zeichnen | eine eigene Entscheidung vor dem Bau der Engine (AGENTS.md Regel 27) |

**Stand.** `python model/spec.py run` hält an `text`, `Font`, `layout`, `draw-text`, `pan`, `stereo` und dem Typ `Stereo` an (Kasten `library`); an zwei Kanälen im Sample-Takt hält es am Kasten `sound-types`. Sieben Programme des Korpus und der kleinen Installationen schreiben Text ins Bild, sechs weitere eine Zeile oben in der Ecke (`hud`), drei geben `Stereo` aus. Keines legt einen Ton zur Seite, weil es dafür kein Wort gibt.

**Womit ich gerechnet habe.** Das Modell kennt nichts davon; die Ergebnisse habe ich von Hand aus den Sätzen gerechnet und mit einem kleinen Programm nachgerechnet, das neben dem Modell steht (unter „Belege“). Die Beispiele zur Schrift rechnen mit der Probeschrift aus T1: Jedes Zeichen ist ein gefülltes Quadrat, so hoch und breit wie `:size`; ein Leerzeichen ist genauso breit und leer. Das Bild hat 4 × 2 Texel, zeigt also x von −2 bis 2 und y von −1 bis 1; ein Texel ist eine Einheit breit und hoch. `0 1 1 0 | 0 1 1 0` nennt je Texel, wie weit es gedeckt ist, erst die obere Reihe, dann die untere.

**So liest du es.** Nach ADR-0079 bekommt eine Karte, was man beim Schreiben oder auf der Bühne spürt. Alles andere steht hier mit Empfehlung und Grund, und dein Merge entscheidet es; die Entscheidung nennt dann jeden Punkt einzeln (ADR-0047 Satz 4).

**Zusagen.** [[ZS-10]] (Noch einmal gleich): Wo ein Zeichen steht, hängt nur am Text, an den Angaben und am Inhalt der Schriftdatei; der Inhalt einer Datei ist ein Eingang wie bei einem `Image`. Darum bringt Fugator unter K3 A eine Schrift mit und nimmt nicht die des Rechners: Sonst bräche derselbe Satz auf zwei Rechnern an verschiedenen Stellen um. Welche Kante ein Zeichen im Bild hat, rechnet die Engine auf der GPU wie bei einem Strich, mit derselben offenen Toleranz. [[ZS-26]] bis [[ZS-29]] (Swap und Neustart): `layout`, `draw-text`, `text`, `pan` und `stereo` haben keinen Zustand; die Stimme eines Tons bleibt, was sie ist ([[FILE-12]]). [[ZS-30]] (Gehalten gleich): Ein gesetzter Text ist nicht klein und bleibt stehen, solange sich Text und Angaben nicht ändern ([[INCR-07]]), außer in einem `fn` an `draw-text` (Z1); er ist eine Funktion seiner Eingänge, also gibt Neurechnen dasselbe.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Karte | Programm von der Bühne | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| F1 Wie schreibt man Text ins Bild? | **K1** | SZ-07, `(over (text "Pause" :size 0.08))`; `36-bedienung`, der Gruß mit `layout` und `draw-text` | A: Beide laufen. B: `36` ist ein Fehler. C: SZ-07 und vier weitere sind ein Fehler | E12: „`draw-strokes`, `draw-lines`, `draw-text`, `render` nativ mit demselben Slot-Vertrag“ |
| F2 Woran misst man die Größe? | **K2** | SZ-07, „Pause“ mit `:size 0.08` | A: Die Schrift ist ein Fünfundzwanzigstel der Bildhöhe groß. B: doppelt so groß | keiner; [[CAM-02]], [[DRAW-70]] sprechen für A |
| F3 Welche Schrift gilt, wenn keine genannt ist? | **K3** | SZ-07, „Pause“ ohne `:font` | A: überall dieselbe. B: auf jedem Rechner eine andere. C: ein Fehler, bis eine Schriftdatei dasteht | [[ZS-10]] unter B |
| F4 Was hörst du, wenn ein Stereo-Ton nach links rückt? | **K4** | `i03-sensor`, der Film mit Ton, seine Wand steht links | A: den ganzen Ton, links. B: ebenso, aber auch in der Mitte schmal. C: nur seine linke Hälfte | [[FILE-20]], unter jeder Antwort zu ändern |
| W1 bis W6 | keine | | Konflikte, die entschiedener Text beantwortet, Folgen der Karten für entschiedene Sätze, und der Umfang | jeweils genannt |
| P1 bis P11, T1 bis T3, Z1 bis Z6 | keine | | kleine Fragen, Werkzeuge, Folgerungen | |

K4 steht an einem Programm, das heute kein `pan` hat; so eines gibt es noch nicht. Die Karte kommt, weil du Karten zu genau diesem Punkt haben wolltest, „Ton links und rechts“ (ADR-0079 Satz 5).

An vier Punkten ohne Karte zweifle ich, ob du sie spürst: P3 (ein zu langer Satz bricht um und wird nicht kleiner), P5 (Ziffern sind gleich breit), P8 (die Zeile in der Ecke sieht auch das Publikum) und P9 (ein Ton mit einem Kanal ist mit `pan` in der Mitte 3 dB leiser als ohne). Willst du für einen eine Karte, sag es.

## Was schon gilt

| Was gilt | Quelle | Regeln auf `main` |
| --- | --- | --- |
| „Geometrie (Kurve, Mesh, gesetzter Text) ist ein unveränderlicher Wert wechselnder Größe. Er entsteht auf der CPU oder in einem nativen Operator auf der GPU, wird nur bei anderem Wert neu hochgeladen und ist in Delegates nie lesbar.“ | `korpus/befunde.md` E12 | [[DRAW-01]], [[DRAW-04]], [[GPU-39]] |
| „`draw-strokes`, `draw-lines`, `draw-text`, `render` nativ mit demselben Slot-Vertrag“ | E12 | [[DRAW-54]], [[DRAW-55]] für `draw-strokes` |
| „Textsatz ist teuer und haengt nur am String und an der Breite. Ergebnis ist ein Wert wechselnder Groesse (Glyphen mit Lage)“; „Er darf nur bei Aenderung neu gerechnet werden“ | `36-bedienung`, N36.5 | [[INCR-07]] |
| „beantwortet für `gruss`; in Funktionen, die nativer Code aufruft, bleibt nichts stehen, der Satz je Karte gehört in ein `for-each … :key`“ | `befunde.md`, NF Schritt 3, zu N36.5 | [[INCR-21]], [[INCR-31]] |
| „`hud` und andere Anzeigen auf dem Weg zum Ausgang sollten ihren Inhalt fangen (als Umschreibung), sonst hält ein Fehler im Anzeigetext das Bild an.“ | `ne-abschluss.md` 5.2b, Präzisierung 10 | keine |
| „das Modul `text` bleibt dem Satz (`layout`, `Font`)“ | [[TEXT-01]], Text unter dem Satz | [[LIB-01]] nennt das Modul |
| Ohne `:camera` ist die Welt im Bild von y = −1 bis 1 hoch, die Mitte ist (0, 0), y zeigt nach oben | [[CAM-08]] | [[CAM-01]] bis [[CAM-08]] |
| Eine Quelle aus einer Datei: Pfad, neu lesen, da oder nicht da | [[ADR-0133]] | [[FILE-40]], [[FILE-63]] bis [[FILE-75]] |
| „`Float` klingt an einem Gerät der Art `AudioOut` auf allen Kanälen gleich.“, „An einem Gerät mit einem Kanal klingt `Stereo` als Mittel aus links und rechts.“ | [[ADR-0124]] | [[DEVICE-77]], [[DEVICE-78]] |
| „Ein Ton mit einem Kanal steht auf beiden.“ | Paket Dateien, P8 ([[ADR-0133]]) | keine |
| Die Namen „für Bild, Film und Ton in `media`“ | [[ADR-0133]] | [[FILE-93]] |

Ich frage nichts davon noch einmal.

## Wurzeln mit Karte

### F1 Wie schreibt man Text ins Bild? (K1)

**Warum es offen ist.** Der Korpus schreibt Text auf zwei Arten, und keine ist entschieden. Kurz, in einem Wort: `(over (text "Pause" :size 0.08))` in `16-abend`, `SZ-07`, `10-video`, `12-kunde` und `21-ablauf`. Lang, in zwei Schritten, in `36-bedienung` und `i04-uhr`: `layout` setzt den Text, das heißt, es legt jedes Zeichen an seinen Platz, und `draw-text` zeichnet ihn.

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

**Sätze:** N8 bis N46 unter A. Unter B fallen `layout`, `Layout`, `draw-text` und `extent` weg, und N9 bis N29 stehen an `text`. Unter C fallen N41 und N42 weg, und `hud` ist aus `draw-text` gebaut.

**Beispiel unter A.** Ein Zeichen, `:size` 2, in der Mitte und um eins nach rechts:

```fuga
(text "a" :size 2.0)
(text "a" :size 2.0 :at (vec2 1.0 0.0))
```

Deckung: `0 1 1 0 | 0 1 1 0` und `0 0 1 1 | 0 0 1 1`. Dasselbe gibt `(draw-text (layout "a" :size 2.0) :at (vec2 1.0 0.0))`. Unter B laufen die zwei Zeilen, und die letzte ist ein Fehler, denn es gibt `draw-text` nicht; unter C ist es umgekehrt.

### F2 Woran misst man die Größe der Schrift? (K2)

**Warum es offen ist.** Kein entschiedener Text sagt es. Die Programme im Korpus meinten mit `:size 0.08` acht Hundertstel der Bildhöhe; damals ging das Bild von 0 bis 1. Seit [[ADR-0094]] geht es von −1 bis 1, ist also 2 hoch, und Orte und Strichbreiten misst man darin.

**Antworten.**

- **A (Empfehlung) Wie alles andere im Bild.** Das Bild ist 2 hoch; `:size 0.2` ist ein Zehntel davon. Text, Striche und Orte haben ein Maß, und mit einer Kamera steht der Text im Raum und wird kleiner, wenn man sich entfernt.
- **B Als Anteil an der Bildhöhe.** `:size 0.1` ist ein Zehntel. Die Zahlen im Korpus bleiben, aber in derselben Zeile zählt `:size` anders als `:at` und `:width`.

**An den Programmen,** auf einem Bild von 1920 × 1080:

| | A | B |
| --- | --- | --- |
| SZ-07, `(text "Pause" :size 0.08)`, wie es dasteht | 43 Pixel hoch | 86 Pixel hoch |
| dieselbe Größe wie bisher gedacht | `:size 0.16` | `:size 0.08` |
| `36-bedienung`, der Titel so breit wie seine Karte: `:size 0.03 :width k.size.x` | ein Maß für beides | zwei Maße in einer Zeile |
| ein Strich, so dick wie die Schrift groß ist | dieselbe Zahl bei beiden | die doppelte Zahl beim Strich |
| Beschriftung an einem Gegenstand im Raum, mit Kamera | wird mit ihm kleiner | bleibt gleich groß, oder der Satz braucht eine Ausnahme |

Die Größe einer Schrift ist nicht die ihrer Buchstaben: Ein großes H ist etwa 0.7 davon, und von einer Zeile zur nächsten ist es etwas mehr.

**Grund für A.** Man lernt ein Maß, und ein Text sitzt neben dem Strich, neben den man ihn setzt. Der Preis: Die sieben Programme mit Text sind mit der halben Zahl geschrieben; was der Bau daran ändert, steht unter „Was das aus den Programmen macht“.

**Sätze:** N9. Unter B heißt er: „`:size` ist die Größe der Schrift als Anteil an der Höhe des Bilds.“

**Beispiel.** `(text "a" :size 1.0)`: unter A ein Quadrat, halb so hoch wie das Bild, `0 0.25 0.25 0 | 0 0.25 0.25 0`; unter B so hoch wie das Bild, `0 1 1 0 | 0 1 1 0`. Alle anderen Beispiele hier rechnen mit A.

### F3 Welche Schrift gilt, wenn keine genannt ist? (K3)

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

**Sätze unter A:** N2 bis N4, dazu als Satz der Entscheidung, nicht der Sprache: „Fugator bringt die Schrift Inter mit, in einem Schnitt und mit dem Text ihrer Lizenz, der SIL Open Font License 1.1.“ Unter B: „Nennt ein Text keine Schrift, gilt die, die das System des Rechners für seine Oberfläche nimmt.“ Unter C: „Fehlt an `text` oder `layout` die Angabe `:font`, meldet der Prüfer `E-FORM-03`.“ und „Ist die Datei einer Schrift nicht da, zeichnet der Text nichts.“

**Beispiel unter A:** `(text "a" :size 2.0)` ohne `:font` und mit `:font schrift`, wenn `schrift` fehlt: beide `0 1 1 0 | 0 1 1 0`, gezeichnet mit der mitgebrachten Schrift. Unter B hängt die Breite am Rechner. Unter C ist die erste Zeile `E-FORM-03`, und die zweite gibt `0 0 0 0 | 0 0 0 0`.

### F4 Was hörst du, wenn ein Stereo-Ton nach links rückt? (K4)

**Warum es offen ist.** Ein Ton mit einem Kanal, etwa ein Tropfen, steht in beiden Lautsprechern. Ihn nach links zu legen heißt, ihn rechts leiser zu machen; da ist nichts zu fragen. Ein Film oder ein Musikstück hat zwei verschiedene Hälften: links vielleicht die Stimme, rechts die Musik. Was dann „nach links“ heißt, sagt kein Text, und Programme für Ton machen es verschieden.

**Antworten.** Alle schreiben sich `(pan (audio film t) -1.0)`, mit −1.0 für ganz links, 0.0 für die Mitte und 1.0 für ganz rechts, wie x im Bild.

- **A (Empfehlung) Die andere Hälfte rückt mit.** In der Mitte klingt der Film, wie er ist. Je weiter er nach links geht, desto mehr kommt die rechte Hälfte in die linke Box dazu; ganz links kommt alles aus ihr. So macht es die Web Audio API der Browser.
- **B Alles aus einem Punkt.** Beide Hälften werden erst gemischt und dann an ihre Stelle gelegt. Auch in der Mitte klingt der Film dann schmal, wie aus einer einzigen Box, und leiser als ohne `pan`.
- **C Wie der Balance-Regler am Verstärker.** Die andere Seite wird nur leiser, bis sie still ist. Ganz links fehlt, was in der Aufnahme rechts war.

**An den Programmen.** `film` ist der Film aus `i03-sensor`, mit einer Stimme links (S) und Musik rechts (M); `tropfen` hat einen Kanal (T). Angegeben ist, was der linke und der rechte Lautsprecher spielen.

| | A | B | C |
| --- | --- | --- | --- |
| `(pan (audio film t) -1.0)` | links S + M, rechts still | links 0.5 S + 0.5 M, rechts still | links S, rechts still: Die Musik ist weg |
| `(pan (audio film t) -0.5)` | links S + 0.71 M, rechts 0.71 M | links 0.46 S + 0.46 M, rechts 0.19 S + 0.19 M | links S, rechts 0.5 M |
| `(pan (audio film t) 0.0)` | links S, rechts M, wie ohne `pan` | beide 0.35 S + 0.35 M | links S, rechts M, wie ohne `pan` |
| `(pan (audio tropfen t) -1.0)` | links T, rechts still | links T, rechts still | links T, rechts still |
| `(pan (audio tropfen t) 0.0)` | beide 0.71 T | beide 0.71 T | beide T, wie ohne `pan` |
| der Tropfen wandert von links nach rechts | überall gleich laut | überall gleich laut | in der Mitte 3 dB lauter |

**Grund für A.** Es geht nie etwas verloren, und wer `pan` mit einem Regler bei 0.0 dazuschreibt, hört an einem Film erst einmal keinen Unterschied. Der Preis: Ganz außen liegen zwei Hälften in einer Box übereinander. Sind sie laut und fast gleich, wird es dort lauter, und das Gerät schneidet die Spitzen ab ([[DEVICE-79]]); dagegen hilft `(* 0.7 …)`. B hat das nicht, macht dafür jedes Musikstück schmal. C passt zum Mischen von Musik, nicht dazu, einen Klang an einen Ort zu stellen.

**Sätze:** N47 bis N55. Unter B gilt N48 für jede Stimme, bei zwei Kanälen für das Mittel aus beiden, und N49 und N51 fallen weg. Unter C heißt N48: „`(pan x p)` spielt links die linke Seite von `x` mal `(min 1.0 (- 1.0 p))` und rechts die rechte mal `(min 1.0 (+ 1.0 p))`“, und N49 fällt weg.

**Beispiel.** Ein Sample mit links 0.5 und rechts 0.25, im Sample-Takt:

| `p` | A | B | C |
| --- | --- | --- | --- |
| −1.0 | (0.75, 0.0) | (0.375, 0.0) | (0.5, 0.0) |
| 0.0 | (0.5, 0.25) | (0.2652, 0.2652) | (0.5, 0.25) |
| 0.5 | (0.3536, 0.6036) | (0.1435, 0.3465) | (0.25, 0.25) |
| 1.0 | (0.0, 0.75) | (0.0, 0.375) | (0.0, 0.25) |

## Wurzeln und Konflikte ohne Karte

**W1 `:size` heißt zweierlei.** `(text "Pause" :size 0.08)` meint die Buchstaben, `(draw g :size (rel 0.5))` das Raster, in das gezeichnet wird ([[DRAW-22]]), und nach E12 steht `draw-text` „mit demselben Slot-Vertrag“ neben `draw-strokes`. Empfehlung: An `layout` und `text` ist es die Schrift, an `draw-text` das Ziel wie an `draw`. `text` hat keine Angabe für das Ziel: Sein Bild ist so groß wie die Bezugsgröße, oder es zeichnet mit `:into` in ein anderes. Auch `:order` und `:depth` hat es nicht: Das eine ordnet mehrere Texte, und `text` hat einen; das andere braucht man, wenn Text im Raum hinter etwas verschwinden soll, und wer das will, nimmt die zwei Schritte. `:fragment` hat auch `draw-text` nicht: Ein Text hat eine Farbe; ein Muster darin kommt später.

**W2 `pan` und der Satz über das Rechnen mit Ton.** [[FILE-20]] sagt: „Ein Wert vom Typ `Audio` lässt sich mit einer Zahl malnehmen und zu einem anderen addieren; jede andere Rechnung mit ihm ist `E-TYP-09`.“ `pan` ist eine andere. Empfehlung: Der Satz bekommt die dritte Rechnung dazu (N55 ersetzt ihn). Alle seine Beispiele behalten ihr Ergebnis.

**W3 Ein Wert statt eines `fn`.** An `draw-strokes` steht hinter `:width` und `:color` immer ein `fn` ([[DRAW-59]]); `:width 0.5` ist `E-TYP-09`. `36-bedienung` schreibt `(draw-text gruss :at (vec2 0.0 0.8))`. Empfehlung: An `draw-text` darf beides stehen (N33), weil man dort meistens einen Text zeichnet und nicht viele. An `draw-strokes` ändert das Paket nichts.

**W4 Wo die Namen liegen.** [[TEXT-01]] hebt das Modul `text` für `layout` und `Font` auf. Empfehlung: Alle Namen zur Schrift liegen dort, auch `text`, `draw-text` und `hud`. `pan`, `stereo` und `Stereo` liegen in `media`, neben `audio` und `Audio`, denn [[FILE-93]] legt die Namen „für Bild, Film und Ton“ dorthin; das Modul `audio` aus [[LIB-01]] bleibt für das Paket zum Klang. Ohne `use` sieht jedes Modul sie trotzdem ([[MOD-05]]). `text` ist ein häufiger Name: `i04-uhr` bindet ihn selbst, `(let [text (str …)] …)`. Das bleibt gültig; dort meint er den eigenen Wert ([[LET-11]]).

**W5 Einen gesetzten Text lesen.** E12 sagt „in Delegates nie lesbar“, [[GPU-39]] genauer: in einem GPU-Körper ein Fehler, „in einem `fn` auf der CPU nicht“. `(extent satz)` liest, wie breit und hoch er ist (N27), und geht damit auf der CPU und in keinem GPU-Körper.

**W6 Mehr als zwei Lautsprecher: nicht jetzt.** `:channels 4` bleibt `E-GERAET-02` ([[DEVICE-22]]). Das Paket „Geräte und Ausgänge“ hat mehr Kanäle auf das Paket zum Ton verschoben (P4: „Mehr als zwei Kanäle kommen mit dem Paket zum Ton.“), und kein Szenario und kein Programm im Repo braucht sie. Empfehlung: erst mit dem ersten Stück, das sie braucht. Dann böte sich an, was du vom Licht kennst, jede Box oben mit einem Namen: `(AudioOut boxen :in [(vorn Stereo :at 1) (bank Float :at 3)])` und `(output boxen.bank (audio tropfen t))`. Das änderte [[DEVICE-22]] und beträfe [[DEVICE-82]] und [[DEVICE-89]], die für alle Einträge unter `:in` sprechen und nur an Lampen dachten. Nichts in diesem Paket steht dem im Weg: `pan` legt einen Ton zwischen zwei Boxen, gleich, wie das Paar heißt.

## Kleine Fragen

**P1 Eine Schrift nennen.** `(Font schrift :file "assets/Inter.ttf")` ist eine Quelle aus einer Datei wie `Image`: Pfad ab dem Ordner des Projekts, neu gelesen in `:develop`, in der Show nur mit `:watch true`, mit `ok?` und dem Hinweis `W-HINWEIS-24`, wenn sie fehlt. `:font schrift` nennt sie. Ein fetter Schnitt ist eine zweite Datei. Hinter `:font` steht ein Name im Text; wer zwischen zweien wählt, schreibt `(if fett (layout s :font a) (layout s :font b))`.

**P2 Es fehlt etwas.** Fehlt die Datei, springt die mitgebrachte Schrift ein, und der Host meldet es: Ein Text in der falschen Schrift ist auf der Bühne besser als keiner. Fehlt ein Zeichen, etwa ein polnisches `ł` in einer Zierschrift, kommt es aus der mitgebrachten; hat auch die es nicht, steht ein leeres Kästchen da. Tippt ein Besucher ein Emoji, ist es also ein Kästchen oder einfarbig. Die Gegenposition ist, solche Zeichen wegzulassen; dann sieht niemand, dass etwas fehlt.

**P3 Ein Satz, der zu lang ist.** Ohne `:width` steht alles in einer Zeile, auch über den Rand hinaus. Mit `:width` bricht der Text um, an der letzten Lücke, die passt: vor einem Leerzeichen oder hinter einem `-`. Ein einzelnes Wort, das breiter ist, bricht mitten darin, denn sonst ragte es in das nächste hinein. Unicode hat dafür ein großes Regelwerk (UAX 14); Lücke und Bindestrich reichen für Sprachen mit Leerzeichen, und Chinesisch oder Japanisch, das keine setzt, bricht damit zwischen zwei Zeichen. Die Gegenposition ist, die Schrift zu verkleinern, bis es passt; das macht aus einer Reihe von Schildern eine mit lauter verschiedenen Größen. Wer es will, rechnet `:size` aus `(extent …)`.

**P4 Wo der Text steht.** Ohne Angaben liegt seine Mitte bei `:at`, ohne `:at` in der Mitte des Bilds; so meinen es `(text "Pause")` und `12-kunde`. `:align :left` und `:right` legen den Rand jeder Zeile dorthin, `:anchor :top` und `:bottom` den oberen oder unteren Rand des Ganzen. Untertitel stehen mit `:anchor :bottom` fest auf ihrer Unterkante, auch wenn sie zwei Zeilen haben. Der Zeilenabstand ist der der Schrift, `:line 1.2` macht ihn weiter.

**P5 Ziffern sind gleich breit,** wenn die Schrift solche hat. In den meisten Schriften ist die 1 schmaler. Eine Uhr oder ein Countdown in der Mitte ruckelt dann in jeder Sekunde hin und her (`i04-uhr`). Die Gegenposition: In einer festen Überschrift wirkt „2011“ mit gleich breiten Ziffern etwas löchrig. Dafür gibt es `:digits :natural`.

**P6 Andere Schriften der Welt.** Wie sich Buchstaben verbinden, sagt die Schriftdatei, und die Reihenfolge von Arabisch und Hebräisch sagt Unicode (UAX 9). Damit steht `(text "مرحبا" :font arabisch)` richtig, wenn die Datei die Zeichen hat. Inter hat sie nicht; ohne eigene Datei stehen Kästchen da.

**P7 Ein falsches Keyword** hinter `:align`, `:anchor` oder `:digits` ist `E-SCHRIFT-01`, wie `E-ZEICHNEN-10` hinter `:blend` ([[DRAW-95]], [[DRAW-96]]).

**P8 Eine Zeile für dich.** `(hud bild "Partikel: 5000")` steht in sechs Programmen des Korpus, und wie es aussieht, sagt keines. Empfehlung: klein, weiß, oben links auf dunklem Feld. Es ist Teil des Bilds, und an einem Ausgang sieht es jeder, denn alle sechs geben es dort aus. Eine Anzeige nur für den, der programmiert, gehört zur Bedienoberfläche. Scheitert der Text, läuft das Bild ohne die Zeile weiter; so verlangt es deine Entscheidung vom 02.12.2026 („Was schon gilt“).

**P9 Wie laut in der Mitte.** Zwei Boxen mit demselben Ton klingen zusammen lauter als eine. Damit ein wandernder Tropfen nicht in der Mitte anschwillt, spielt jede dort nur 0.71 davon; so machen es die meisten Mischpulte und die Web Audio API. Die Folge: Ein Ton mit einem Kanal ist mit `(pan x 0.0)` 3 dB leiser als ohne `pan`, und an einem einzigen Lautsprecher (`:channels 1`) am Rand noch einmal 3 dB leiser als in der Mitte. Ableton Live zieht es andersherum: In der Mitte bleibt es gleich, und ganz außen wird es 3 dB lauter. Dort schnitte ein `AudioOut` die Spitzen ab ([[DEVICE-79]]), darum nicht so.

**P10 `pan` gleitet, und man kann es schachteln.** Eine Stelle, die sich von Tick zu Tick ändert, springt nicht: Die Lautstärken gehen über einen Tick in einer geraden Linie über, wie ein Faktor nach [[FILE-23]]. Unter −1.0 und über 1.0 gilt der Rand. `(pan (+ a b) p)` legt beide an dieselbe Stelle. Was `pan` gibt, hat zwei Kanäle; ein zweites `pan` darum mit 0.0 ändert nichts mehr.

**P11 `Stereo` im Sample-Takt.** `(stereo l r)` baut ein Sample für zwei Boxen, `x.left` und `x.right` lesen es, und man rechnet damit wie mit einem Vektor aus zwei Zahlen. So läuft `(send (stereo ton ton) -> audio)` aus SZ-02, `(send (stereo mix mix) -> audio)` aus `18-klang` und `(stereo 0.0 0.0)` aus SZ-11, sobald das Modell die Sägezähne, Filter und Spuren daneben kennt. Der Kasten `sound-types` behält nur `Block`.

## Fragen an die Werkzeuge

**T1 Eine Probeschrift im Modell.** Das Modell öffnet keine Datei und kennt die Umrisse von Inter nicht. Es rechnet jede Schrift mit denselben erfundenen Maßen: Jedes Zeichen ist ein gefülltes Quadrat, so hoch und breit wie die Schriftgröße, 0.8 davon über der Linie, auf der die Buchstaben stehen, 0.2 darunter; ein Leerzeichen ist leer und genauso breit; die nächste Zeile steht eine Schriftgröße tiefer; mit `:digits :natural` ist die 1 halb so breit. Das ist die Idee der Schrift „Ahem“, mit der die Browser ihre Tests vergleichen. `;; @ 0 schrift (Font)`, eine Zeile, mit der ein Beispiel vorgibt, was von außen kommt, sagt, dass die Datei da ist; ohne die Zeile fehlt sie. Damit sind Umbruch, Lage und Bild bestimmt.

**T2 Der Vergleich mit der Engine.** Für die Programme des Modells nimmt sie eine Schriftdatei mit genau diesen Maßen, auch als mitgebrachte. So sind Umbruch und Lage bitgleich zu vergleichen, und das Bild wie bei Strichen. Dass sie Inter richtig liest, zeigen Tests der Engine, die keinen Wert von Fuga nennen (AGENTS.md Regel 30).

**T3 Wie das Modell einen Ton mit `pan` zeigt.** Hinter der Stelle einer Stimme steht in Klammern, wohin sie gelegt ist: `Ton[tropfen@1.0(0.5)]->boxen`, bei zweien hintereinander beide, die innere zuerst. Wie viele Kanäle eine Datei hat, weiß das Modell nicht; die Lautstärken rechnet es im Sample-Takt. Eine Stimme ohne `pan` zeigt sich wie bisher.

## Folgerungen zum Bestätigen

- **Z1** `layout` wird neu gerechnet, wenn sich der Text, eine Angabe oder die Schriftdatei ändert, und sonst nicht ([[INCR-06]], [[INCR-07]]). `gruss` in `36-bedienung` bleibt stehen, bis jemand tippt. Steht `layout` in einem `fn` an `draw-text`, bleibt es nicht stehen, denn dort ruft nativer Code die Funktion auf ([[INCR-21]]): Bewegt sich ein Schild von fünfzig, werden alle fünfzig neu gesetzt, und `check` sagt es mit `W-KOSTEN-03` ([[INCR-31]]). Dafür gibt es den Weg aus N36.5: `(draw-text (for-each [k karten :key k.id] (Schild :text (layout k.titel) :at k.pos)))` setzt nur neu, wessen Titel sich ändert.
- **Z2** `layout` und `text` mit `:font` lesen eine Quelle, ohne `:font` nicht. In einem `defop` mit `:pure` geht beides ([[PURE-18]]); wo umgebungsfrei verlangt ist, etwa in einer Methode, ist es mit `:font` `E-FREI-01` ([[PURE-21]]).
- **Z3** Ein `Layout` geht durch Bindungen, Records, Listen und Ports wie eine Kurve ([[DRAW-04]]); ein Texel ist es nicht.
- **Z4** `text` ist ein Raster aus `Color`: `(* 0.5 (text s))` blendet es, `(over bild (text s))` legt es darüber, und `:size` und `:into` am selben Aufruf von `draw-text` sind `E-ZEICHNEN-02`.
- **Z5** Gibt niemand einen Ton mehr aus, blendet er mit seinem `pan` aus, an der Stelle, an der er zuletzt war ([[FILE-12]]).
- **Z6** `(silence)` im Sample-Takt ist `(stereo 0.0 0.0)` ([[FILE-21]]), und `(audio q t)` dort hat die Felder `left` und `right` ([[FILE-19]]).

## Neuer Wortlaut

Hinter jedem Satz steht, wozu er gehört, dann ein Beispiel mit seinem Ergebnis, von Hand gerechnet. `schrift` ist `(Font schrift :file "assets/Inter.ttf")`. „Deckung“ ist das Bild mit 4 × 2 Texeln wie oben beschrieben; ohne `:color` ist jedes gedeckte Texel weiß. Ein Zeichen heißt in den Sätzen, was man als eines sieht, auch wenn es aus mehreren Codepunkten besteht (ein Graphem-Cluster, wie bei `chars` in [[82-text]]).

### Schrift

- **N1 (P1)** „`(Font f :file pfad)` ist eine Quelle aus einer Datei, eine Schrift, mit den Angaben `:file`, `:watch` und `:preload`.“ `(Font schrift :file "assets/Inter.ttf" :watch true)` und `(ok? schrift)`: falsch, solange die Datei fehlt, und wahr ab dem Tick, in dem sie geladen ist.
- **N2 (K3 A)** „Nennt ein Text keine Schrift, gilt die, die Fugator mitbringt.“ `(text "a" :size 2.0)`: `0 1 1 0 | 0 1 1 0`.
- **N3 (P2)** „Ist die Datei einer Schrift nicht da, noch nicht geladen oder keine Schrift, gilt an ihrer Stelle die mitgebrachte.“ `(text "a" :font schrift :size 2.0)` ohne die Datei: dasselbe Bild wie N2.
- **N4 (P2)** „Hat eine Schrift für ein Zeichen kein Bild, kommt es aus der mitgebrachten, und hat auch die keines, steht dort ihr Bild für ein fehlendes Zeichen, ein leeres Kästchen.“ `(text "🐋")` mit Inter: ein Kästchen.
- **N5 (Grenze)** „Ein Bild mit eigenen Farben zählt dabei wie keines.“ `(text "🐋" :font emoji)`, und die Datei hat den Wal nur farbig: ein Kästchen; hat sie ihn auch als Umriss: der Umriss, in Weiß.
- **N6 (P1)** „Steht hinter `:font` nicht der Name einer Deklaration `Font`, meldet der Prüfer `E-DATEI-03`.“ `(text "a" :font logo)` mit `(Image logo :file "logo.png")`: `E-DATEI-03`.
- **N7 (P1)** „Eine Schriftdatei endet auf `.ttf` oder `.otf`; eine andere Endung ist `E-DATEI-01`.“ `(Font f :file "inter.zip")`: `E-DATEI-01`.

### Setzen

- **N8 (K1 A)** „`(layout s …)` setzt den `String` `s`: Das Ergebnis, vom Typ `Layout`, sind seine Zeichen mit ihrer Lage, ein unveränderlicher Wert wechselnder Größe.“ `(layout 5)`: `E-TYP-09`; es heißt `(layout (str 5))`.
- **N9 (K2 A)** „`:size` ist die Größe der Schrift, die Höhe des Felds, in das ihre Zeichen gezeichnet sind, in Einheiten der Welt; ohne Angabe ist sie 0.1.“ `(extent (layout "abc" :size 0.5))`: (1.5, 0.5). Ohne Angabe sind es auf 1080 Zeilen 54 Pixel, etwa die Größe eines Untertitels.
- **N10 (P3)** „Ein Zeilenwechsel (U+000A) in `s` beginnt eine neue Zeile.“ `(text "a\nb" :size 1.0)`: `0 0.5 0.5 0 | 0 0.5 0.5 0`, zwei Quadrate übereinander, 1 breit.
- **N11 (P3)** „Ein Tabulator steht wie ein Leerzeichen, und jedes andere Steuerzeichen, als wäre es nicht da.“ Ein Text aus einer Datei von Windows mit `a`, U+000D, U+000A und `b`: zwei Zeilen, dasselbe Bild wie bei N10.
- **N12 (P3)** „Mit `:width b` endet eine Zeile, die sonst breiter als `b` wäre, an der letzten Lücke, bis zu der sie passt; eine Lücke ist zwischen einem Zeichen und dem Leerraum dahinter und hinter `-`.“ `(text "ab cd" :size 1.0 :width 2.0)`: zwei Zeilen, `ab` und `cd`, `0 1 1 0 | 0 1 1 0`. `(text "ab-cd" :size 1.0 :width 3.0)`: `ab-` und `cd`, `0.5 1 1 0.5 | 0 1 1 0`. Ohne `:width`: eine Zeile, 5 breit, über beide Ränder hinaus, `0.5 0.25 0.25 0.5 | 0.5 0.25 0.25 0.5`.
- **N13 (P3)** „Passt sie bis zu keiner Lücke, endet sie vor dem ersten Zeichen, das nicht mehr passt, frühestens hinter ihrem ersten.“ `(text "abcd" :size 1.0 :width 2.0)`: `ab` und `cd`, `0 1 1 0 | 0 1 1 0`. `(layout "abcd ef" :size 1.0 :width 2.0)`: `ab`, `cd` und `ef`. `(text "  abc" :size 1.0 :width 3.0)`, mit zwei Leerzeichen am Anfang: `  a` und `bc`, `0 0 0.5 0.5 | 0 1 1 0`. Mit `:width 0.0` steht jedes Zeichen in einer Zeile.
- **N14 (P3)** „Leerraum hinter der Stelle, an der eine Zeile so endet, gehört noch zu ihr.“ `(layout "a b" :size 1.0 :width 0.0)`: zwei Zeilen, `a` und `b`, nicht drei.
- **N15 (P3)** „Leerraum am Ende einer Zeile zählt nicht zu ihrer Breite.“ `(extent (layout "ab cd" :size 1.0 :width 2.0))`: (2.0, 2.0), obwohl hinter `ab` ein Leerzeichen steht.
- **N16 (P3)** „Leerraum ist, was nach Unicode Leerraum ist (White_Space), außer den geschützten Leerzeichen U+00A0 und U+202F.“ `(layout "5 m" :size 1.0 :width 2.0)` mit einem geschützten Leerzeichen: `5` mit dem Leerzeichen und `m`, nach N13, und die erste Zeile ist 2 breit; mit einem gewöhnlichen ist sie 1 breit.
- **N17 (P4)** „Mit `:align :center` liegt die Mitte jeder Zeile bei x = 0, mit `:left` ihr linker Rand, mit `:right` ihr rechter; ohne Angabe gilt `:center`.“ `(text "a" :size 2.0 :align :left)`: `0 0 1 1 | 0 0 1 1`; mit `:right`: `1 1 0 0 | 1 1 0 0`.
- **N18 (P4)** „Mit `:anchor :middle` liegt die Mitte zwischen dem oberen Rand der ersten und dem unteren der letzten Zeile bei y = 0, mit `:top` jener obere Rand, mit `:bottom` jener untere; ohne Angabe gilt `:middle`.“ `(text "ab" :size 1.0 :anchor :top)`: `0 0 0 0 | 0 1 1 0`; mit `:bottom`: `0 1 1 0 | 0 0 0 0`.
- **N19 (P4)** „Wie hoch eine Zeile ist und wie weit die nächste unter ihr steht, sagt die Schrift.“ `(extent (layout "a\nb" :size 0.5))`: (0.5, 1.0) mit der Probeschrift.
- **N20 (P4)** „Mit `:line k` steht die nächste Zeile `k`-mal so weit unter ihr.“ `(extent (layout "a\nb" :size 0.5 :line 2.0))`: (0.5, 1.5).
- **N21 (P7)** „Zeigt der Text hinter `:align`, `:anchor` oder `:digits` ein anderes Keyword als die aus N17, N18 und N23, ist es `E-SCHRIFT-01`.“ `(text "a" :align :links)`: `E-SCHRIFT-01`.
- **N22 (P7)** „Ist das Keyword dort erst im Lauf ein anderes, scheitert der Aufruf in diesem Tick.“ `(let [art (fn [k] k)] (text "a" :align (art :links)))`: kein Fehler des Prüfers, und das Bild hat in diesem Tick keinen Wert, wie bei [[DRAW-96]].
- **N23 (P5)** „Mit `:digits :fixed` nimmt `layout` die Ziffern gleicher Breite, wenn die Schrift solche hat, mit `:digits :natural` die, die sie sonst hat; ohne Angabe gilt `:fixed`.“ `(extent (layout "11" :size 1.0))`: (2.0, 1.0); mit `:digits :natural`: (1.0, 1.0).
- **N24 (P6)** „Welche Bilder für einen Text stehen, wie breit sie sind und wie sie sich verbinden, sagt die Schrift.“ `(extent (layout "fi" :size 1.0))`: (2.0, 1.0) mit der Probeschrift; mit einer Schrift, die `fi` zu einem Bild verbindet, dessen Breite.
- **N25 (P6)** „In welcher Folge die Zeichen einer Zeile von links nach rechts stehen, sagt Unicode Standard Annex 9.“ `(text "אב" :size 1.0)`: ב links, א rechts.
- **N26 (P3)** „Ein leerer Text hat eine Zeile ohne Zeichen.“ `(extent (layout "" :size 1.0))`: (0.0, 1.0).
- **N27 (W5)** „`(extent l)` ist die `Vec2` aus der Breite der breitesten Zeile und dem Abstand vom oberen Rand der ersten bis zum unteren der letzten.“ `(extent (layout "ab-cd" :size 1.0 :width 3.0))`: (3.0, 2.0).
- **N28 (P3)** „Ist `:size` nicht größer als 0, zeichnet der Text nichts.“ `(text "a" :size 0.0)`: `0 0 0 0 | 0 0 0 0`. So wächst ein Titel aus dem Nichts, `(text "a" :size (* 2.0 k))` mit `k` von 0 an.
- **N29 (P3)** „Ist `:size` nicht größer als 0, ist seine Ausdehnung (0, 0).“ `(extent (layout "a\nb" :size -1.0))`: (0.0, 0.0).

### Zeichnen

- **N30 (K1 A)** „`draw-text` zeichnet je Element einer Sammlung einen gesetzten Text, mit `:size`, `:into`, `:blend`, `:order`, `:camera` und `:depth` wie `draw`.“ `(draw-text [(layout "a" :size 1.0) (layout "b" :size 1.0)] :text (fn [l] l) :size (rel 0.5))`: ein Bild mit 2 × 1 Texeln, beide Zeichen übereinander in der Mitte, `0.125 0.125`.
- **N31 (K1 A)** „`draw-text` liest von einem Element `text`, ein `Layout`, und, wenn es sie gibt, `at`, eine `Vec2` oder `Vec3`, `color`, eine `Color`, und `pose`, eine `Pose`; ohne `at` ist es der Nullpunkt, ohne `color` Weiß.“ `(draw-text [(Schild :text (layout "a" :size 1.0) :at (vec2 -0.5 0.5)) (Schild :text (layout "b" :size 1.0) :at (vec2 0.5 -0.5))])` mit `(defrecord Schild (text Layout) (at Vec2))`: `0 1 0 0 | 0 0 1 0`.
- **N32 (K1 A)** „Statt einer Sammlung nimmt `draw-text` auch ein `Layout`; das ist die Sammlung aus einem Element, dessen `text` es ist.“ `(draw-text (layout "a" :size 2.0))`: `0 1 1 0 | 0 1 1 0`.
- **N33 (W3)** „Hinter `:text`, `:at`, `:color` und `:pose` steht an `draw-text` ein `fn`, das je Element auf der CPU rechnet, oder ein Wert, der für jedes gilt.“ `(draw-text (layout "a" :size 2.0) :at (vec2 1.0 0.0))`: `0 0 1 1 | 0 0 1 1`. `(draw-text ["a" "b"] :text (fn [s] (layout s :size 1.0)) :at (fn [s] (vec2 (if (= s "a") -0.5 0.5) 0.5)))`: `0 1 1 0 | 0 0 0 0`, mit dem Hinweis `W-KOSTEN-03` (Z1).
- **N34 (F2)** „Ein gesetzter Text liegt in der Welt in einer Ebene mit z = const., sein Nullpunkt bei `at`, seine Zeilen in Richtung +x, mit +y nach oben.“ `(text "ab" :size 1.0 :at (vec2 0.0 0.5))`: `0 1 1 0 | 0 0 0 0`.
- **N35 (F2)** „Mit einer Pose `e` liegt jeder Punkt q eines Textes bei `(place e q)`.“ `(text "ab" :size 1.0 :pose (pose :rot (turn (vec3 0.0 0.0 1.0) (* 0.5 pi))))`: Die Zeile steht senkrecht, a unten, b oben, `0 0.5 0.5 0 | 0 0.5 0.5 0`.
- **N36 (E12)** „Ein Text deckt einen Probepunkt, wenn der Strahl der Kamera durch ihn die Ebene des Textes zwischen `near` und `far` in einem Punkt trifft, der im Umriss eines seiner Zeichen liegt.“ `(text "a" :size 1.0)`: je vier der sechzehn Probepunkte der mittleren Texel, `0 0.25 0.25 0 | 0 0.25 0.25 0`.
- **N37 (E12)** „Liegt der Punkt genau auf dem Umriss, zählt er wie bei einem Dreieck nur an dessen oberen und linken Kanten.“ `(text "a" :size 1.75)`, dessen vier Kanten durch Probepunkte laufen: `0 1 0.75 0 | 0 0.75 0.5625 0`, wie zwei Dreiecke derselben Größe ([[DRAW-41]]).
- **N38 (E12)** „Jeder Probepunkt, den mehrere Zeichen eines Textes decken, mischt einmal.“ Zwei Buchstaben einer Schreibschrift, die sich überlappen, mit `:color (rgba 1.0 1.0 1.0 0.5)`: 0.5 auch dort, wo beide liegen, nicht 0.75.
- **N39 (E12)** „`draw-text`, `text` und `hud` stehen nur auf oberster Ebene; in einem GPU-Körper sind sie `E-ZEICHNEN-04`.“ `(let [l (layout "a")] (generate (rel 1.0) (fn [p] (let [t (draw-text l)] 1.0))))`: `E-ZEICHNEN-04` für den Aufruf und `E-GPU-03` für das `Layout` im GPU-Körper ([[GPU-39]]).
- **N40 (E12)** „Hat ein Element kein Feld `text` und der Aufruf kein `:text`, ist es `E-ZEICHNEN-05` am Aufruf.“ `(draw-text ["a" "b"])`: `E-ZEICHNEN-05`; ebenso `(draw-text [(layout "a") (layout "b")])`, denn ein `Layout` in einer Liste ist ein Element wie jedes andere.
- **N41 (K1 A)** „`(text s …)` ist `(draw-text (layout s …) …)`: `:font`, `:size`, `:width`, `:align`, `:anchor`, `:line` und `:digits` gelten für `layout`, `:at`, `:color`, `:pose`, `:into`, `:blend` und `:camera` für `draw-text`.“ `(text "a" :size 1.0 :align :left :at (vec2 -2.0 0.5))`: `1 0 0 0 | 0 0 0 0`.
- **N42 (K1 A)** „`:opacity x` an `text` nimmt die Farbe mal `x`.“ `(text "a" :size 2.0 :opacity 0.5)`: `0 0.5 0.5 0 | 0 0.5 0.5 0`.
- **N43 (P8)** „`(hud b s)` ist das Bild `b`, in das der `String` `s` in Weiß mit `:size` 0.05 gezeichnet ist, linksbündig, 0.05 vom linken und vom oberen Rand der Welt von `b`.“ `(hud b "ab")` auf 1920 × 1080: zwei Quadrate von je 27 Pixeln, 27 Pixel vom linken und vom oberen Rand. In einem `b` von 960 × 540 sind es je 13.5.
- **N44 (P8)** „Hinter dem Text von `hud` liegt ein Feld in Schwarz mit der Deckkraft 0.5, auf jeder Seite 0.02 größer als er.“ Im Beispiel von N43: x von −1.7478 bis −1.6078, y von 0.97 bis 0.88.
- **N45 (P8)** „Hat `s` keinen Wert, ist `(hud b s)` das Bild `b`.“ `(hud bild (at! namen 5))` mit drei Namen: `bild`, ohne Zeile und ohne Feld; die Wand läuft weiter.
- **N46 (W4)** „`Font`, `Layout`, `layout`, `extent`, `draw-text`, `text` und `hud` liegen in `text`.“ `(use text :as t)` und `(t/text "a" :size 2.0)`: dasselbe Bild wie N2.

### Ton links und rechts

- **N47 (K4)** „`(pan x p)` legt ein `Audio` `x` an die Stelle `p`, eine `Float`: −1.0 ist ganz links, 0.0 die Mitte, 1.0 ganz rechts; das Ergebnis ist ein `Audio`.“ `(output boxen (pan (audio tropfen t) 0.5))`: `Ton[tropfen@1.0(0.5)]->boxen`. `(pan 0.5 0.0)` in `main`: `E-TYP-09`.
- **N48 (K4 A)** „Eine Stimme mit einem Kanal spielt `pan` links mal cos((p + 1)·π/4) und rechts mal sin((p + 1)·π/4).“ `p` = 0.5: 0.38268343 und 0.9238795; `p` = 0.0: beide 0.70710677; `p` = −1.0: 1.0 und 0.0.
- **N49 (K4 A)** „Von einer Stimme mit zwei Kanälen bleibt mit `p` unter 0.0 die linke Seite, wo sie ist, und die rechte spielt links mal cos((p + 1)·π/2) und rechts mal sin((p + 1)·π/2); über 0.0 bleibt die rechte, und die linke spielt links mal cos(p·π/2) und rechts mal sin(p·π/2); mit 0.0 bleiben beide.“ Links 0.5, rechts 0.25: bei −1.0 (0.75, 0.0), bei 0.0 (0.5, 0.25), bei 0.5 (0.3536, 0.6036).
- **N50 (K4)** „Diese Faktoren sind das genaue Ergebnis, gerundet zur nächsten `Float`.“ `(pan 0.5 1.0)` im Sample-Takt: links genau 0.0, nicht −0.00000002; wie bei [[CAM-11]].
- **N51 (P10)** „Was `pan` gibt, hat zwei Kanäle.“ `(pan (pan (audio tropfen t) 0.0) 0.0)`: beide 0.7071, wie mit einem `pan`, nicht 0.5.
- **N52 (P10)** „An einer Summe legt `pan` jede ihrer Stimmen an die Stelle.“ `(pan (+ (audio film t) (audio gong t)) -1.0)`: `Ton[film@1.0(-1.0)|gong@1.0(-1.0)]`.
- **N53 (P10)** „Ein `p` unter −1.0 zählt als −1.0, eines über 1.0 als 1.0.“ `(pan x 3.0)` ist `(pan x 1.0)`.
- **N54 (P10)** „An einem `Audio` gehen die Faktoren vom vorigen Tick zu diesem in einer geraden Linie über.“ Ein Ton mit einem Kanal, von `p` = −1.0 zu 1.0 in einem Tick: in seiner Mitte jede Seite mit 0.5.
- **N55 (W2, ersetzt [[FILE-20]])** „Ein Wert vom Typ `Audio` lässt sich mit einer Zahl malnehmen, zu einem anderen addieren und mit `pan` an eine Stelle legen; jede andere Rechnung mit ihm ist `E-TYP-09`.“ `(+ (pan (audio a t) -1.0) (pan (audio b t) 1.0))`: a links, b rechts.
- **N56 (P11)** „`Stereo` ist ein Sample für zwei Lautsprecher, mit den Feldern `left` und `right` vom Typ `Float`.“ `(audio film t).left` im Sample-Takt: die linke Seite; `(audio film t).x`: `E-TYP-11`, wie jedes Feld, das es nicht gibt.
- **N57 (P11)** „`(stereo l r)` ist das `Stereo` mit `left` = `l` und `right` = `r`.“ `(stereo 0.5 0.25).right`: 0.25.
- **N58 (P11)** „Mit `Stereo` rechnen die Operatoren aus [[LIB-33]] und `=` wie mit einem Vektor aus `left` und `right`.“ `(* 0.5 (stereo 0.5 0.25))`: (0.25, 0.125). `(= (stereo 0.5 0.5) (stereo 0.5 0.25))`: falsch.
- **N59 (P11)** „Die Bibliothek hat eine Instanz von `Lerp` für `Stereo`, die je Seite rechnet wie die für `Float`.“ `(mix (stereo 0.0 1.0) (stereo 1.0 0.0) 0.25)`: (0.25, 0.75).
- **N60 (K4)** „In einer Island im Sample-Takt nimmt `pan` ein `Float`, wie eine Stimme mit einem Kanal, oder ein `Stereo`, wie eine mit zweien, und gibt ein `Stereo`.“ `(pan 0.5 1.0)`: (0.0, 0.5). `(pan (stereo 0.5 0.25) -1.0)`: (0.75, 0.0).
- **N61 (W4)** „`Stereo`, `stereo` und `pan` liegen in `media`.“ `(use media :as m)` und `(m/stereo 0.5 0.25)`: dasselbe wie `(stereo 0.5 0.25)`.

### Codes

| Code | wann | Sätze |
| --- | --- | --- |
| `E-SCHRIFT-01` (neu) | ein Keyword an `layout` oder `text`, das es dort nicht gibt | N21 |
| `E-DATEI-01`, `E-DATEI-03` | die Endung einer Schriftdatei; hinter `:font` steht keine Schrift | N7, N6 |
| `E-ZEICHNEN-04`, `E-ZEICHNEN-05` | in einem GPU-Körper; ein Element ohne Text | N39, N40 |
| `E-TYP-09` | ein Argument vom falschen Typ | N8, N47, N55 |
| `W-KOSTEN-03` | ein `layout` in einem `fn` an `draw-text` | N33 |

## Was das aus den Programmen macht

| Programm | was sich unter A ändert |
| --- | --- |
| `16-abend`, `SZ-07` in `korpus/neu/` | `text` läuft; `:size` verdoppelt (K2 A) |
| `36-bedienung` in `korpus/neu/` | `Font`, `layout` und `draw-text` laufen; am Gruß verdoppelt sich `:size` und `:width`, am Titel der Karten nur `:size`, denn seine Breite ist schon die der Karte; `draw-cards`, `inside` und `start-karten` fehlen weiter |
| `10-video`, `12-kunde`, `21-ablauf` | die alten Dateien bleiben, wie sie sind (`korpus/neu/README.md`); ihre neuen Fassungen schreibt, wer sie an den heutigen Regelsatz anpasst, mit doppeltem `:size`, und `:at (vec2 0.5 0.7)` in `12-kunde` wird `(vec2 0.0 -0.4)`, unter dem Logo |
| `i04-uhr` | läuft, wie es dasteht, mit halb so großer Schrift wie gedacht; es hielt nur an der Schrift an |
| `SZ-03`, `SZ-05`, `02-partikel`, `13-geraet`, `23-auswege`, `31-daten` | `hud` läuft |
| `SZ-02`, `SZ-11`, `18-klang` | `Stereo` und `stereo` laufen; Filter und Timeline fehlen weiter |
| „Atem“ | „Geöffnet ab 10 Uhr“ steht an der Wand, und jeder Tropfen klingt, wo sein Ring entsteht |

Was diese Programme sonst noch anhält, etwa `dim`, `blank`, `Timeline` und `Cues`, bleibt.

## Was der Bau an entschiedenen Regeln ändert

- [[FILE-20]]: durch N55 ersetzt; alle Beispiele behalten ihr Ergebnis.
- [[DEVICE-20]], [[DEVICE-76]], [[FILE-19]], [[FILE-21]]: Beispiele, die heute am Kasten `sound-types` anhalten, bekommen ein Ergebnis, soweit sie `Stereo` und nicht `Block` brauchen. Damit ist der Pull Request von der Klasse C, auch ohne neue Entscheidung über sie.
- [[62-effects]]: Ein Beispiel nimmt `Font` als Typ, den das Modell nicht kennt; es bekommt einen anderen Namen.

## Belege

Nachgerechnet am 24.12.2026 mit `probe.py`, das Umbruch, Lage und Deckung mit der Probeschrift aus T1 rechnet und die Lautstärken unter den drei Antworten von K4; es liegt bei den Dateien des Projekts und gehört nicht zum Modell. Was heute geschieht, habe ich mit `python model/spec.py run` auf `main` bei 71cfd35 geprüft: `(AudioOut boxen :channels 4)` ist `E-GERAET-02`, `:width 0.5` an `draw-strokes` ist `E-TYP-09`, `draw-strokes` mit einer eingefangenen Kurve in `generate` ist `E-ZEICHNEN-04` und `E-GPU-03`.

Ein Review mit frischem Kontext hat die erste Fassung dieses Dokuments (b7ee2c3) am 24.12.2026 gegen den entschiedenen Text gehalten und 30 Einwände gefunden; sie sind eingearbeitet. Geändert hat das vor allem: Die Größe der Schrift hat eine Karte bekommen, mehr als zwei Lautsprecher haben ihre verloren und stehen in W6, und in F4 ist die Antwort A neu, die nichts verliert und in der Mitte nichts ändert.

Von außen, gelesen am 24.12.2026:

- Inter: <https://rsms.me/inter/>, „over 2000 glyphs covering 147 languages“, `tnum` für Ziffern gleicher Breite, SIL Open Font License 1.1. Dass man eine solche Schrift mit einem Programm weitergeben und verkaufen darf, sagen die Fragen und Antworten zur Lizenz unter 1.4, <https://ctan.math.washington.edu/tex-archive/fonts/stix2-otf/OFL-FAQ.txt>.
- Ahem, die Probeschrift der Browser: 1000 Einheiten je Schriftgröße, 800 über und 200 unter der Grundlinie, fast jedes Zeichen ein gefülltes Quadrat, <https://www.w3.org/Style/CSS/Test/Fonts/Ahem/README>.
- Web Audio, <https://chromium.googlesource.com/external/w3c/web-platform-tests.git/+/HEAD/webaudio/resources/panner-formulas.js>: ein Kanal mit `cos` und `sin` wie in N48; zwei Kanäle links von der Mitte `outL = srcL + srcR * gainL`, `outR = srcR * gainR`, wie in N49. Ableton Live: in der Mitte 0 dB, ganz außen +3 dB, <https://ableton.com/ja/manual/audio-fact-sheet>.

## Nachtrag 1, 24.12.2026, 17:15 UTC: deine Antworten und der Bau

Du hast am 24.12.2026 auf vier Karten viermal A gewählt: um 15:07:42 UTC „Kurzes Wort und zwei Schritte“, um 15:08:43 UTC „Wie Orte und Striche im Bild“, um 15:11:27 UTC „Fugator bringt eine mit (Inter)“ und um 16:05:01 UTC „Die andere Hälfte rückt mit“. Um 16:26:34 UTC kam auf „Soll ich Text und Stereo jetzt ins Modell von Fuga einbauen?“ dein „Ja, jetzt bauen“. Es gelten also N1 bis N61, wie sie oben stehen. Beim Bau sind drei Sätze dazugekommen; keiner hat eine Karte, dein Merge entscheidet sie:

- **N62 (P10)** „Kommt an einer Stimme ein `pan` dazu oder fällt eines weg, gleiten ihre Faktoren von denen oder zu denen, mit denen sie ohne es klingt: ein Kanal auf beiden Seiten mal 1, zwei Kanäle jeder auf seiner.“ N54 lässt eine Stelle gleiten, sagt aber nicht, wovon, wenn es vorher keine gab. In `(let [x (audio gong t)] (if links (pan x -1.0) x))` ist es dieselbe Stimme, einmal mit und einmal ohne `pan`; ohne den Satz spränge sie. Nach der Hälfte des Ticks spielt die rechte Box noch halb so laut.
- **N63 (P3, P4)** „Jede Lage, Breite und Höhe in einem gesetzten Text ist das genaue Ergebnis aus den Maßen der Schrift, `:size` und `:line`, gerundet zur nächsten `Float`.“ Sonst hinge eine Lage davon ab, in welcher Folge jemand die Breiten der Zeichen addiert, und Modell und Engine ließen sich nicht vergleichen. `(extent (layout "abcdefghij"))` ist genau 1.0 breit; zehnmal 0.1 nacheinander addiert ergibt 1.0000001.
- **N64 (P4)** „Ein `k` unter 0.0 hinter `:line` zählt als 0.0.“ `(layout "a\nb" :size 1.0 :line -2.0)`: beide Zeilen übereinander wie mit 0.0. Sonst stünde die zweite über der ersten, und der Text hätte eine Höhe unter 0.

**Was im Dokument nicht stimmte.**

- N22 und N45 geben ein Ergebnis für einen Aufruf, der scheitert. Was dann geschieht, rechnet das Modell noch nicht; das bringt das Paket „Löcher und Fehler“ (Pull Request 407). Bis dahin hält es an beiden Beispielen am Kasten `failure` an, wie bei [[DRAW-96]].
- P11 sagt, der Kasten `sound-types` behalte nur `Block`. Er behält auch einen Operator mit `audio` oder `silence`, den eine Island im Sample-Takt und eine andere rufen: Er hätte zwei Typen, und der Prüfer liest einen Körper einmal.
- Z1 sagt, `check` melde ein `layout` in einem `fn` an `draw-text` nach [[INCR-31]]. Diese Regel hatte bisher keinen Code; jetzt hat sie welchen, und sie meldet an `draw-text` und `text` alles, was dort nicht klein ist, auch ein `fold` über eine Liste. An `draw` und `draw-strokes` ändert sich nichts.

**Was der Bau festgelegt hat,** wo das Dokument nichts Genaues sagt:

- **Eine Schrift nennen.** Hinter `:font` steht immer der Name einer Deklaration, auch wo ein `let` denselben Namen bindet, wie hinter `audio`. Ein Pfad, ein `if` und jeder andere Ausdruck dort sind `E-DATEI-03`. Bei der Endung zählen Groß und Klein: `.TTF` ist `E-DATEI-01`, wie `.JSON` ([[FILE-50]]).
- **Setzen.** Mit einem `:size`, das nicht größer als 0 ist, hat ein gesetzter Text keine Zeichen und die Ausdehnung (0, 0). `=` an zwei `Layout` kennt nur die Bibliothek, wie an zwei Kurven; dort hält das Modell an `library` an. Das Modell zeigt einen gesetzten Text als `Satz[1.0|a@-1.0/-0.5|b@0.0/-0.5]`: die Größe, dann je Zeichen die linke untere Ecke seines Felds.
- **Von rechts nach links.** Die Tabellen zu N25 kennt das Modell für ASCII, lateinische, hebräische und arabische Buchstaben. Steht ein anderes Zeichen neben Schrift, die von rechts nach links läuft, hält es an (Kasten `unicode`). Die Regeln für Klammern (N0 in UAX 9) gelten. An 180 000 zufälligen Zeilen gab es dieselbe Folge wie die Bibliothek python-bidi 0.6.12.
- **Zeichnen.** Zeichnet `draw-text` ein einzelnes `Layout`, bekommt ein `fn` an `:at` oder `:color` ein Element, dessen Feld `text` es ist. `hud` nimmt nur ein Bild aus `Color`. Hinter einem leeren Text ist das dunkle Feld von `hud` 0.04 breit, denn N44 macht es auf jeder Seite 0.02 größer als den Text.
- **Ein eigener Name.** Ein Feld oder ein Parameter, der `text`, `layout` oder `hud` heißt, zeichnet nichts. Bisher las der Prüfer schon ein Feld, das `draw` heißt, als Aufruf und meldete dort `E-GROESSE-02`; das ist behoben.
- **T4 Ton im Sample-Takt.** Der Ton einer Datei und eines Mikrofons mit zwei Kanälen ist im Modell dort still, `(stereo 0.0 0.0)`, denn es öffnet keine Datei. Jedes Produkt und jede Summe eines Samples wird für sich gerundet. In einer Island mit `:tick (block n :of f)` hält `pan` am Kasten `sound-types` an. `pan` in einem Operator, den keine Island ruft, bekommt keinen Fehler.
- **Rechnen mit `Stereo`.** `hash`, `length` und was sonst einen Vektor nimmt, nehmen kein `Stereo`, und ein Texel ist es nicht.
- **Zwei `pan` hintereinander** stehen hinter der Stimme als `(0.5)(0.0)`, die innere Stelle zuerst.

**Programme.** In `korpus/neu/` ist die Schriftgröße in `16-abend`, `SZ-07` und `36-bedienung` verdoppelt, in `36-bedienung` am Gruß auch `:width`. `text`, `layout`, `Font`, `draw-text` und `hud` halten das Modell in keinem Programm mehr an.

**Wo die Sätze liegen.** Satz Nn ist die Regel `LETTER-n` in [[96-lettering]] für N1 bis N46, N63 und N64 und `STEREO-n` in [[97-stereo]] für N47 bis N62; N55 ist der neue Wortlaut von [[FILE-20]].

## Nachtrag 2, 24.12.2026, 17:50 UTC: nach der Durchsicht des Baus

Ein Agent, der weder das Dokument noch den Code geschrieben hatte, hat den Bau durchgesehen. Ein Satz lautet danach anders, und einiges kommt zu dem, was der Bau festgelegt hat. Keiner dieser Punkte hat eine Karte; dein Merge entscheidet sie.

- **N12 (P3)** lautet jetzt: „Mit `:width b` endet eine Zeile, die sonst breiter als `b` wäre, an der letzten Lücke, bis zu der sie passt; eine Lücke ist zwischen einem Zeichen und dem Leerraum dahinter und hinter einem `-`, vor dem ein Zeichen steht, das kein Leerraum ist.“ Vorher war hinter jedem `-` eine Lücke, und `(layout "Es sind -5" :size 1.0 :width 9.0)` ließ das Minus am Ende der ersten Zeile stehen, die 5 am Anfang der zweiten. Jetzt steht `-5` ganz in der zweiten. An `ab-cd` ändert sich nichts.
- **Zwei `pan` hintereinander (N54, N62).** Es gleiten die Faktoren, mit denen die Stimme am Ende klingt. Welches von beiden dazukommt oder wegfällt, ist gleich.
- **Ton in einem Operator, den noch keine Island ruft (N19, N21 aus [[ADR-0133]], N60).** Ob `audio` und `silence` dort ein `Audio` oder ein `Stereo` sind, steht nicht fest. Der Prüfer meldet deshalb nichts, was an diesem Typ hängt, bis eine Island ihn ruft. Vorher galt dort `Audio`, und `(defop ton [] -> Stereo (audio film))` bekam einen Fehler, sobald man den Aufruf auskommentierte.
- **Was nicht klein ist (Z1).** `layout`, `text` und `hud` laufen über einen Text und `draw-text` über eine Sammlung; nach [[INCR-17]] ist das nicht klein. Darum gibt `check` den Hinweis `W-KOSTEN-02` ([[INCR-28]]) an einem `hud` über einem Bild, das sich in jedem Tick ändert, wie an `draw` mit `:into`. Im Korpus steht er neu an `SZ-03` und `02-partikel`, je an `hud` und an `format` in derselben Zeile.
- **Eine neue Schriftdatei (Z1).** Kommt sie an, geht sie weg oder nennt ein Swap eine andere, wird neu gesetzt; das zeigt jetzt auch der Bericht des Modells ([[INCR-09]]).
- **`W-KOSTEN-03` ([[INCR-31]])** meldet das Modell an `draw-text` hinter `:text`, `:at`, `:color`, `:pose` und `:order` und an `text` hinter `:at`, `:color` und `:pose`. An `draw-strokes` und den anderen Formen, die nativer Code rechnet, meldet es ihn noch nicht, obwohl der Satz ihn auch dort verlangt.
- **Der alte Korpus.** Hinter `hud` und `draw-text` findet der Prüfer jetzt in drei Dateien je einen Fehler: in `02-partikel` ein `(readback n)` ohne Startwert, in `23-auswege` ein `length` an einer Liste, im Gutfall G01 der Probe ein `draw-text` an einer Liste von Texten ohne `:text`. Die alten Dateien bleiben, wie sie sind.

## Nachtrag 3, 25.12.2026, 00:46 UTC: „Löcher und Fehler“ ist da

Auf `main` steht jetzt das Paket „Löcher und Fehler“ (Pull Request 407, [[ADR-0125]]). Damit rechnet das Modell, was mit einem Aufruf geschieht, der scheitert. Keiner dieser Punkte hat eine Karte; dein Merge entscheidet sie.

- **N22 und N45 ergeben jetzt, was oben bei ihnen steht**, und halten nicht mehr am Kasten `failure` an. `(let [art (fn [k] k)] (text "a" :align (art :links)))` hat in diesem Tick kein Bild. `(hud bild (at! namen 5))` mit drei Namen ist `bild`, ohne Zeile und ohne Feld, und an einem Loch, `(hud bild _)`, ebenso. Was Nachtrag 1 dazu sagt, gilt nicht mehr.
- **N65 (P7)** „Scheitert ein Aufruf an `:align`, `:anchor` oder `:digits`, steht im Fehler `"align"`, `"anchor"` oder `"digits"`, bei mehreren falschen Keywords das erste im Text.“ Ein Programm kann einen Fehler fangen und seinen Text anzeigen; [[FAIL-18]] nennt den Text nur für `:blend`. `(match (catch (layout "a" :align (art :links))) ((Ok l) "ok") ((Err f) f.text))` ergibt `"align"`.
- **Der Hinweis `W-HINWEIS-30`** ([[FAIL-37]]) warnt, wo etwas scheitern kann und dann ein Ausgang stehen bleibt. An `(output wand (hud bild (at! namen 5)))` kommt er nicht, denn die Wand bekommt ihr Bild auch dann.
- **Mehrere Fehler in einem Aufruf.** Es gilt der erste im Text ([[FAIL-19]]), auch zwischen dem Text und den Angaben dahinter.
- **Ein Feld, das heißt wie eine Form.** Dass es nichts aufruft, sagt der Prüfer auf `main` inzwischen selbst; was dieses Paket dafür brachte (Nachtrag 1), fällt weg.
- **Hinter `:depth`** steht auch an `draw-text` im Text `true` oder `false`, sonst ist es `E-ZEICHNEN-07`. N30 sagt „mit `:depth` wie `draw`“, und an `draw` verlangt es Satz K1 aus [[ADR-0150]] ([[LAYER-03]]).
- **Drei Beispiele aus dem Bau** rechnen Ton mit 6000 statt 48 000 Samples in der Sekunde ([[STEREO-51]], [[STEREO-60]]). Ihre Werte sind dieselben; mit 48 000 brauchte eines auf einem langsamen Rechner über 30 Sekunden.

## Nachtrag 4, 25.12.2026, 01:03 UTC: der Ton einer Timeline

Kurz vor diesem Paket kommt das Paket mit der Timeline auf `main` (Pull Request 547, [[ADR-0145]]). An einer Stelle treffen sich beide. Sie hat keine Karte; dein Merge entscheidet sie.

- **T4 gilt auch für eine Spur.** `(audio stueck.ton k)` ist in `main` ein `Audio`, das `pan` an eine Stelle legt: `(output boxen (pan (audio stueck.ton (seconds 1.0)) 0.5))` zeigt `Ton[gong@1.0(0.5)]->boxen`. In einer Island im Sample-Takt hat es den Typ, den `audio` dort hat ([[FILE-19]]), also `Stereo`, und ist im Modell still. Bisher hielt [[LINE-18]] dort am Kasten `sound-types` an.
