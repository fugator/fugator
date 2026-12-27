# Rückstand: wenn eine Show nicht mitkommt, und der Takt des Bildschirms

Paket Rückstand, [Issue #984](https://github.com/fugator/fugator/issues/984). Geschrieben am 27.12.2026 auf dem Stand von `main` 4ca4ef5a. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit ([[ADR-0043]] Satz 5). Gebaut wird erst, wenn Johannes es sagt.

## Kurz

1. Heute rechnet die Engine jeden Tick, gleich wie spät er ist. Hängt der Rechner zwei Sekunden, holt sie danach alle versäumten Ticks im Schnelldurchlauf nach. Braucht ein Tick länger, als Zeit ist, holt sie nie auf: Gemessen am 27.12.2026 lag `main` mit 60 ms je Tick nach 40 Sekunden 28 Sekunden zurück, und das Bild zeigt dann, was vor 28 Sekunden war.
2. Entschieden ist seit dem 02.12.2026 das Wichtigste: Aufholen ist begrenzt, darüber fallen Ticks aus, kein Eingang geht verloren, nichts scheitert an der Uhr. Nicht gesagt ist, wie weit eine Island aufholt, welche Ticks ausfallen, was eine Timeline und die Musik danach tun und wie oft `main` mit einem Bildschirm rechnet. Das Modell hält dort an zwei Kästen an, `overrun` und `display-clock`.
3. Drei Punkte bekommen eine Karte:
   - **K1, wie weit die Welt hinterherhinken darf.** Ich empfehle eine Zehntelsekunde.
   - **K2, wo die Show nach einem Hänger weitergeht.** Ich empfehle: dort, wo sie ohne den Hänger wäre, und die Musik spielt durch.
   - **K3, wie oft `main` rechnet, wenn der Bildschirm 144 Bilder zeigt.** Ich empfehle 60-mal, wie überall sonst, solange die `Venue` nichts anderes sagt.
4. Alles andere entscheidet dein Merge des Pull Requests: die Sätze unten, je mit einem Beispiel, und ihre Folgen für entschiedenen Text in einem eigenen Abschnitt.
5. Nicht dabei ist, was der Host tut, wenn ein Tick gar nicht endet oder ein Wert riesig wird (`ne-abschluss.md` 6.6 Punkte 4 bis 9). Das bleibt ein Kasten für ein eigenes Paket.

## Worum es geht

**Anlass.** Der Dauerlauf der Engine vom 27.12.2026 hat zwei Dinge gezeigt: Eine Show, die etwas zu langsam rechnet, hinkt immer weiter hinterher, und nach einer Pause von fünf Sekunden kamen alle versäumten Ticks nacheinander. Die Engine tut, was die Regeln sagen, denn keine Regel lässt sie einen Tick auslassen.

**Der entschiedene Text.**

- E13 (`korpus/befunde.md`, 30.11.2026): „Rückstand: `:exact` rechnet alle Ticks nach (verspätete Ausgabe wird verworfen); sonst `:on-overrun :catch-up` oder `:skip`; Bildtakt braucht nichts. Verpasste Audio-Blöcke werden gezählt.“ Und: „Im Bildtakt ist ein Tick ein gezeigtes Bild, `now` die Show-Zeit, für die es gerechnet wird“; „Bei mehreren Ausgängen mit verschiedenen Bildraten gibt einer den Takt.“
- `ne-abschluss.md` 6.6 Punkt 1 (Johannes am 02.12.2026: „ja“): „Zeit ändert nie, was ein Tick rechnet. Sie entscheidet, welche Ticks laufen (E13), und was der Host darum herum tut. […] Kein Ausdruck scheitert an der Uhr.“
- Punkt 3 dort: „Aufholen ist begrenzt (`:max-catchup`, v0.2). Darüber lässt die Island Ticks aus. Das gilt neu auch für `:exact`: Welche Ticks ausgelassen wurden, steht im Journal, `tick-dt` wächst entsprechend (so ist es in E13 schon bestimmt), und `:max-dt` gilt dann auch dort. Kopien und Replay folgen dem Journal. Kein Eingang geht dabei verloren (Zustellregel aus E13: der erste Tick, der noch nicht gerechnet ist).“
- Punkt 10: „Eine Island hält keine andere auf.“ Punkt 13: „Rückstand in der Bewährungszeit […] nimmt nichts zurück. Er wird mit ‚seit Swap N‘ gemeldet“. Punkt 14: „Klang wartet auf nichts. Ein verpasster Block ist Stille nach 6.3 und wird gezählt (E13).“
- `ne-abschluss.md` 8.2 Punkt 2 (entschieden am 03.12.2026): Das Journal schreibt für eine nicht exakte Island mit, „was eine nicht exakte Island von außerhalb liest“, darunter „die Zeiten ihrer Ticks“ und „die Zustellung von anderen Islands, als Nummer des sendenden Ticks“.
- E19 Regel 5: „Jede geänderte Island wechselt an ihrem ersten Tick ab T“. T ist eine Show-Zeit; ein nachgeholter Tick vor T rechnet also noch die alte Fassung, und fällt der Tick bei T aus, wechselt der nächste.
- [[EFFECT-10]]: „Von einem verspäteten Tick verwirft die Runtime nur Bilder und Klang-Blöcke.“
- [[ISLAND-12]] nennt `:on-overrun` und `:max-catchup`; „was sie bewirken, sagen andere Pakete.“ [[ISLAND-20]]: der Bildtakt ist `:tick :display`, „Standard für `main`; ohne Bildschirm fester Takt 60“. [[ISLAND-27]]: „`tick-dt` ist die Show-Zeit seit dem vorigen ausgeführten Tick der Island.“ [[ISLAND-28]]: „Außerhalb von `:exact` gilt die Obergrenze `:max-dt` (Standard 100 ms).“

**Zwei Fälle, die man auseinanderhalten muss.**

- **Ein Hänger.** Der Rechner steht kurz und ist danach wieder schnell genug: Windows sucht nach Updates, ein Fenster wird gezogen, ein großes Bild wird geladen.
- **Überlast.** Jeder Tick braucht länger, als Zeit ist. Der Rückstand wächst, bis etwas ausfällt.

Ein guter Satz muss beides können: nach einem kleinen Hänger nichts verlieren und bei Überlast in der Gegenwart bleiben.

**Wie gerechnet.** Kein Beispiel unten ist vom Modell gerechnet; es kennt noch keinen Rückstand. Die Zahlen folgen von Hand aus den Sätzen, die längeren mit einem kleinen Skript, das nur die Sätze R1 bis R7 und Z1 kennt. In den Beispielen steht der Rechner nach einer Zeile des Drehbuchs still, `;; @ 2 :stands 2.0`; was sie heißt, sagt D1.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Art | spürbar ([[ADR-0079]] Satz 1)? | Karte |
| --- | --- | --- | --- |
| K1 wie weit eine Island aufholt (R2, R3) | Wurzel; E13 und 6.6 nennen keine Zahl | ja: In SZ-16 erscheint der Strich eine Zehntelsekunde oder eine Sekunde nach dem Stift | ja |
| K2 wo die Show nach einem Hänger weitergeht (Z1 bis Z3) | Konflikt mit [[LINE-21]], [[STATE-20]] und weiteren, die `tick-dt` zählen | ja: In SZ-07 springt die Musik zurück, setzt aus oder läuft durch | ja |
| K3 wie oft `main` mit Bildschirm rechnet (B1, B2) | Konflikt mit E13, kern 7 Nr. 3, [[ISLAND-20]] | ja: In SZ-06 sind die Spuren auf einem Schirm mit 144 Hz weniger als halb so lang | ja |
| R2 welche Ticks ausfallen: die ältesten | Zweifel: 6.6 sagt nur „darüber“ | nein: Beide Lesarten rechnen gleich viele Ticks; siehe Gegenpositionen | nein |
| R7 der Bildtakt holt auch ohne Bildschirm nie auf | Konflikt: [[ISLAND-23]] sagt „mit festem Takt 60 auf dem Raster“, E13 „Bildtakt braucht nichts“ | nein: Gegenüber K1 A geht es um eine Zehntelsekunde im Schnelldurchlauf | nein |
| R8 `:max-dt` auch in `:exact` | Konflikt mit [[ISLAND-28]]; 6.6 Punkt 3 ist später und hat ihn schon gelöst | nein | nein |
| Z4 der Rechner schläft | Zweifel: kein entschiedener Text | nein: Niemand lässt den Rechner in der Show schlafen | nein |
| B3 bis B6, D1 bis D3, M1 bis M3 | Folgen und Werkzeug | nein | nein |

Verlangst du für einen Punkt eine Karte, bekommt er eine ([[ADR-0079]] Satz 5).

## K1 Wie weit darf die Welt hinterherhinken, wenn der Rechner nicht mitkommt?

SZ-16, „Malen mit dem Tablett“: Die Striche entstehen in der Island `world`, 120-mal in der Sekunde.

```
(defisland world :tick 120 :replicate :exact
  :in  [(pen (Events PenEvent) :from huion) …]
  :out [(strokes (List Stroke) :init (list Stroke))]
  …)
```

Nach neunzig Minuten sind es viele Striche, und ein Tick braucht 12 ms statt der 8,3, die er hat. Das ist der Fall, von dem `ne-abschluss.md` 6.6 sagt: „Für Projection Painting ist das der wichtigste Überlastfall“.

| | Überlast, 12 ms je Tick | ein Hänger von 50 ms | ein Hänger von 2 Sekunden |
| --- | --- | --- | --- |
| heute | nach einer Minute zeigt die Wand, was der Stift vor 18 Sekunden tat, nach zwei Minuten vor 37 | nichts fällt aus | 241 Ticks im Schnelldurchlauf |
| **A: eine Zehntelsekunde (Empfehlung)** | der Strich kommt eine Zehntelsekunde nach dem Stift, `world` rechnet 83 statt 120 Ticks in der Sekunde | nichts fällt aus | 228 Ticks fallen aus, 13 werden nachgeholt |
| B: eine Sekunde | der Strich kommt eine Sekunde nach dem Stift, sonst wie A | nichts fällt aus | 120 fallen aus, 121 werden nachgeholt |
| C: gar nicht | der Strich kommt sofort, sonst wie A | 6 Ticks fallen aus | 240 fallen aus, einer wird gerechnet |

Kein Strich geht verloren, unter keiner Antwort: Was der Stift während des Hängers schickt, liest der nächste Tick, der rechnet (R5).

Was an einem ausgefallenen Tick hängt, sieht man dort, wo ein Programm Ticks zählt. In `i06-boden` wächst um jede Person ein Kreis, in jedem Tick um 0.01: `(min 0.5 (+ (prev r 0.0) 0.01))`. Unter C verliert er bei jedem Ruckler ein paar Schritte, unter A erst bei einem Hänger über eine Zehntelsekunde.

**Warum A.** Eine Zehntelsekunde ist kurz genug, dass man beim Malen weiterarbeiten kann, und lang genug für die Ruckler, die ein Rechner im Lauf eines Abends hat. Es ist außerdem die Zahl, die für `:max-dt` schon gilt ([[ISLAND-28]]): Solange nur so viel ausfällt, sieht auch ein Programm, das mit `tick-dt` rechnet, die ganze Zeit. Wer es anders will, schreibt es an den Kopf der Island, `:max-catchup 1.0` oder `:on-overrun :skip`.

## K2 Wo geht die Show nach einem Hänger weiter?

SZ-07, „Ein Abend“, im Finale: `ablauf` rechnet mit 60 Hz und sagt, wie lange der Akt schon läuft; das Bild und die Musik gehen danach.

```
(send (state-time betrieb) -> zeit)                          ; in der Island ablauf
…
(output speakers (if (is akt Finale) (audio musik zeit) (silence)))
```

Nach zehn Sekunden im Finale hängt der Rechner zwei Sekunden.

- **A: Dort, wo sie ohne den Hänger wäre (Empfehlung).** Die Musik spielt durch. Das Bild steht zwei Sekunden und ist dann dort, wo die Musik ist. Jede Blende, jede Marke, jedes `:after` und jedes `wait` kommt zu seiner Zeit, und die Show stimmt danach noch mit der Uhr und mit anderen Rechnern überein.
- **B: Dort, wo sie stand.** Ein Hänger ist wie eine Pause: Fallen Ticks aus, zählt die Lücke nicht, und `tick-dt` ist danach eine Periode. Die Musik setzt nach einer Viertelsekunde aus und geht mit dem Bild dort weiter, wo beides stand. Alles Weitere kommt zwei Sekunden später. Hängt nur eine Island, bleibt sie für den Rest des Abends hinter den anderen.
- **Was der Text von heute ergäbe,** ist keins von beidem: `state-time` zählt `tick-dt`, und das ist nach einer Lücke höchstens 100 ms. Die Musik spielt im Hänger weiter, und danach springt sie um 1,8 Sekunden zurück, damit sie wieder zum Akt passt ([[FILE-09]]). Diese Antwort biete ich nicht an.

| Programm | A | B |
| --- | --- | --- |
| `(let [k (playhead stueck)] (seconds k))` mit `;; @ 2 :stands 2.0`, erster Tick nach dem Hänger | 2.0166667 | 0.016666668 |
| `(passed? stueck.m k)` mit der Marke `m` bei 0:01, die im Hänger lag | wahr in diesem Tick | wahr eine Sekunde nach dem Hänger |
| `(xfade szene :time 2.0 …)`, im Hänger begonnen | fertig | beginnt nach dem Hänger |
| `tick-dt` im ersten Tick danach, wie ein Programm es liest | 0.1 | 0.016666668 |
| `(seconds now)` im ersten Tick danach | 2.0166667 | 2.0166667; `now` und `playhead` laufen auseinander |

Unter A bleibt `:max-dt`, wo es schützt: Eine Feder oder ein Schwarm, die ihr Tempo selbst mit `tick-dt` rechnen, sehen auch nach einem langen Hänger höchstens 100 ms und fliegen nicht auseinander. Nur was die Sprache selbst an Zeit zählt, zählt ganz (Z1).

**Der Preis von A.** Wer sich seine Stelle selbst aus `tick-dt` aufzählt, bleibt zurück. SZ-11 tut das heute mit `position` in drei Islands: `(+ p tick-dt)`. Das Programm ist älter als `playhead` und müsste ihn benutzen. Ich schreibe es im selben Pull Request um.

**Warum A.** Bei einem Konzert, in einem Museum und überall, wo Musik läuft, ist das Bild der Teil, der stolpern darf. Eine Show, die nach jedem Hänger ein Stück später ist, muss am Ende jemand von Hand einholen.

## K3 Wie oft rechnet `main`, wenn der Bildschirm 144 Bilder zeigt?

SZ-06, „Live ändern“: Die Ringe ziehen Spuren. In jedem Tick bleiben 96 von 100 Teilen der alten.

```
spur (+ (* (prev spur (fill (rel 1.0) (rgb 0.0 0.0 0.0))) 0.96)
        (draw-rings ringe :highlight mitte :phase phase))
```

Der Beamer zeigt 60 Bilder in der Sekunde, der Bildschirm am Laptop vielleicht 144.

- **A: 144-mal, wie der Bildschirm.** So steht es in E13. Jede Bewegung ist so weich, wie der Schirm es kann. Auf dem Laptop ist die Spur nach 0,12 Sekunden halb verblasst, auf dem Beamer nach 0,28: Du probst ein anderes Bild, als du zeigst.
- **B: 60-mal, auf jedem Bildschirm (Empfehlung).** Die Spur ist überall gleich lang, auch in `run`, in einer Aufnahme und am Museumsrechner. Wer mehr will, sagt es in der `Venue`: `(Output wand :display 1 :rate 120)`, oder `:rate :display` für den Takt des Schirms.

| Programm | 60 Hz | 144 Hz unter A | 144 Hz unter B |
| --- | --- | --- | --- |
| die Spur in SZ-06 (0.96 je Tick), Rest nach einer Sekunde | 8,6 % | 0,3 % | 8,6 % |
| `pegel` in SZ-10, `(nachleuchten (port mic level) 0.9)`, halb verklungen nach | 0,11 s | 0,05 s | 0,11 s |
| `(let [n (+ (prev n 0) 1)] n)` nach einer Sekunde | 60 | 144 | 60 |
| `(playhead stueck)` nach einer Sekunde | 1 s | 1 s | 1 s |
| eine schnelle Bewegung | weich | weicher | wie bei 60, auf 144 Hz mit einem leichten Zittern, weil 60 nicht in 144 aufgeht |

Im Korpus klingt in neun Programmen etwas mit einer festen Zahl je Tick ab (20a, 20b, 24, 26, 29, 38, 40, SZ-06, SZ-10). Sechs rechnen es mit `tick-dt` um, wie SZ-04 mit `(pow (control nachleuchten) (* 60.0 dt))` (04, `projekt/klang`, SZ-01, SZ-02, SZ-04, SZ-05). SZ-09 und 06 rechnen acht Schritte einer Simulation je Bild: Auf dem Schirm mit 144 Hz wächst ihr Muster 2,4-mal so schnell und kostet die Grafikkarte 2,4-mal so viel.

**Warum B, gegen E13.** E13 stammt vom 30.11., vor den Szenarien. In mehr als der Hälfte der Programme, die etwas nachklingen lassen, steht „bleibt zu 96 %“, gemeint an einem Schirm mit 60 Bildern. p5.js hält es ebenso: Es zeichnet auch auf schnelleren Schirmen 60-mal, solange man nichts anderes sagt; bei Processing sind 60 der Standard, und in TouchDesigner ist die Bildrate eine Zahl des Projekts, die man selbst auf die des Schirms stellt. Beim Malen mit dem Stift zählt jede Millisekunde; dafür ist `:rate`.

## Die Sätze

### Welche Ticks eine Island rechnet

**R1.** Ein Tick auf dem Raster ist fällig, sobald die Show-Zeit seine Zeit erreicht, und eine Island rechnet ihre fälligen Ticks der Reihe nach.

**R2 (K1).** Bevor eine Island auf dem Raster einen Tick beginnt, lässt sie jeden fälligen Tick aus, dessen Zeit mehr als `:max-catchup` zurückliegt, nur den letzten fälligen nicht.

**R3 (K1).** Ohne Angabe ist `:max-catchup` 0.1.

Eine Island mit 120 Hz steht ab ihrem Tick 12 für 0,2 Sekunden. Danach sind die Ticks 12 bis 36 fällig; 12 bis 23 liegen mehr als 0,1 Sekunden zurück und fallen aus, 24 bis 36 rechnet sie nach. Ein Zähler steht danach auf 25 statt auf 37:

```
(defisland welt :tick 120 :out [(n Int :init 0)]
  (let [n (+ (prev n 0) 1)] (send n -> n)))
;; @ 12 :stands 0.2
```

| Kopf der Island | gerechnete Ticks nach dem Hänger | `n` in Tick 36 |
| --- | --- | --- |
| ohne Angabe | 24 bis 36 | 25 |
| `:max-catchup 1.0` | 12 bis 36 | 37 |
| `:max-catchup 0.0` oder `:on-overrun :skip` | 36 | 13 |

Eine Island mit 10 Hz hat alle 0,1 Sekunden einen Tick. Steht sie von 0,25 bis 0,6 Sekunden, sind die Ticks 3 bis 6 fällig (0,3 bis 0,6); 3 und 4 fallen aus. Der letzte fällige fällt nie aus, sonst käme eine langsame Island bei jeder kleinen Verspätung um ihren Tick: Eine mit 5 Hz, die 0,15 Sekunden zu spät dran ist, rechnet ihn.

**R4.** Hinter `:max-catchup` steht eine Zahl von Sekunden im Text, mindestens 0; hinter `:on-overrun` steht `:catch-up`, das auch ohne Angabe gilt, oder `:skip`, das jeden fälligen Tick außer dem letzten auslässt. Etwas anderes ist `E-FORM-03`, ebenso `:max-catchup` neben `:skip` und beide Wörter an einer Island mit `:tick :display`.

| Kopf | Befund |
| --- | --- |
| `(defisland a :tick 120 :max-catchup 0.5 …)` | keiner |
| `(defisland a :tick 120 :on-overrun :skip …)` | keiner |
| `(defisland a :tick 120 :max-catchup -1.0 …)` | `E-FORM-03` |
| `(defisland a :tick 120 :on-overrun :later …)` | `E-FORM-03` |
| `(defisland a :tick 120 :on-overrun :skip :max-catchup 0.5 …)` | `E-FORM-03` |
| `(defisland a :tick :display :on-overrun :catch-up …)` | `E-FORM-03` |

**R5.** Ein ausgefallener Tick rechnet nichts, ändert keine Zelle und sendet nichts; was ihm zugestellt wäre, liest der nächste Tick, den die Island rechnet.

Der zweite Halbsatz folgt aus [[ISLAND-03]] („der erste Tick des Empfängers nach ihrer Sendezeit, der noch nicht gerechnet ist“) und aus 6.6 Punkt 3. Drückt jemand während des Hängers dreimal eine Taste, liest der nächste Tick drei Events, in ihrer Reihenfolge; ein Wert-Port mit `:latest` liest den neuesten Wert, einer mit `:all` alle.

```
(use core input)
(Gpio knopf :pin 17)
(let [n (+ (prev n 0) (count (port knopf pressed)))] n)
;; @ 2 :stands 0.1
;; @ 4 knopf pressed
;; @ 6 knopf pressed
;; @ 8 knopf pressed
```

`main` rechnet Tick 0 (Wert 0) und nach dem Hänger Tick 7 (Wert 3).

**R6.** Ein nachgeholter Tick liest, rechnet und sendet wie jeder andere; nur sein Bild und sein Klang-Block fallen weg.

Er liest, was ihm bis zu seinem Beginn zugestellt ist ([[ISLAND-05]]) und eine Sendezeit vor seiner Zeit hat ([[ISLAND-03]]). Seine Nachrichten tragen die Zeit seines Ticks ([[ISLAND-02]]), und seine Wirkungen geschehen ([[EFFECT-10]]). Ein DMX-Wert oder eine MIDI-Note aus einem nachgeholten Tick geht also hinaus, höchstens eine Zehntelsekunde zu spät; eine aus einem ausgefallenen nicht.

**R7.** Eine Island im Bildtakt holt nie auf, mit und ohne Bildschirm: Von ihren fälligen Ticks rechnet sie nur den letzten.

„Bildtakt braucht nichts“ (E13). Mit `;; @ 2 :stands 0.1` steht `main` ab ihrem Tick 1; danach sind 1 bis 7 fällig, und sie rechnet 7. `[(round-int (* 60.0 (seconds now))) n]` mit `n` als Zähler gibt `[0 1], [7 2], [8 3]`. In `main` aus der Messung vom 27.12. mit 60 ms je Tick liegt nach 40 Sekunden nichts zurück: Sie rechnet rund 17 Bilder in der Sekunde statt 60. Die Sendezeit eines solchen Ticks bleibt der Beginn seines Rechnens ([[ISLAND-24]]).

**R8.** Auch eine `:exact`-Island lässt Ticks aus, und nach einem ausgefallenen gilt `:max-dt` auch in ihr.

So 6.6 Punkt 3. Solange nichts ausfällt, bleibt es bei [[ISLAND-28]].

**R9.** In einer Island im Sample-Takt fällt ein Block ganz aus oder gar nicht; als Zeit des Blocks zählt die seines ersten Samples.

Die Ticks eines Blocks beginnen zusammen ([[ISLAND-22]]). Bei `:tick 48000 :block 256` holt sie so höchstens 19 Blöcke nach. Zu hören ist davon keiner (R6); der Oszillator steht danach nur wieder an der richtigen Stelle.

**R10.** Rückstand hat jede Island für sich.

6.6 Punkt 10: „Eine Island hält keine andere auf.“ Braucht `main` 60 ms für ein Bild, sendet `welt` mit 120 Hz weiter pünktlich, und die Lampen laufen glatt. Hängt `welt`, rechnet `main` weiter mit dem, was da ist, und liest die Nachrichten der nachgeholten Ticks in seinem nächsten Tick ([[ISLAND-03]]). Im Modell zeigt es die Zeile `;; @ 12 welt :stands 0.2` (D1): Nur `welt` lässt Ticks aus. Für die Engine heißt das, dass Islands nebeneinander rechnen müssen; heute rechnet sie alle nacheinander. Das wird ein eigener Auftrag.

**R11.** `show` rechnet wie jede Island auf dem Raster, und `level` kommt zu jedem Tick, den sie rechnet, über die Samples seit dem vorigen.

Das ergänzt [[DEVICE-19]] („`level` kommt zu jedem Tick von `show`“) und nimmt den Rest aus dem Kasten `overrun`, der dort fragt, was ein `AudioIn` nach Sekunden Rückstand liefert. [[DEVICE-18]] sagt es schon: „der Samples seit dem vorigen Wert“.

### Die Zeit nach einer Lücke

**Z1 (K2 A).** Zeit, die die Sprache selbst zählt, zählt ganz: `playhead`, `time-true`, `since-enter`, `state-time`, `:after`, `wait`, `:time` an einem `xfade`, `retain`, `smooth`, `debounce`, `pulse-rate`, das Alter in `delay`, die Zeit hinter `:on` an `texture` und `audio` und die Summe im Körper eines `every-when`, aus der diese dort zählen, rechnen mit der Zeit seit dem vorigen gerechneten Tick, auch wo sie über `:max-dt` liegt. `:max-dt` begrenzt, was `tick-dt` und `tick-rate` im Programm sagen.

| Programm, 60 Hz, `;; @ 2 :stands 2.0` | Wert in Tick 0 | im ersten Tick danach (121) |
| --- | --- | --- |
| `(seconds tick-dt)` | 0.016666668 | 0.1 |
| `(seconds (time-true true))` | 0.0 | 2.0166667 |
| `(let [t (+ (prev t 0.0) (seconds tick-dt))] t)` | 0.016666668 | 0.11666667 |
| `(seconds now)` | 0.0 | 2.0166667 |

Laufen in einer Lücke mehrere Zeiten eines `states` ab, geschehen seine Wechsel in aufeinander folgenden Ticks, denn in einem Tick wechselt er höchstens einmal ([[STATES-11]]); die Zeit des neuen Zustands beginnt jeweils, wo die alte ablief ([[STATES-15]]). Nach einem Hänger von zwei Sekunden in einem Ablauf aus Zuständen zu je 0,5 Sekunden ist er im ersten Tick danach im zweiten Zustand, im nächsten im dritten.

Das gilt auch ohne Rückstand, wo eine Periode länger ist als `:max-dt`: In einer Island mit 5 Hz geht `time-true` heute nur halb so schnell wie die Uhr, weil ihr `tick-dt` in jedem Tick auf 100 ms gekürzt ist ([[ISLAND-31]]). Danach geht es richtig.

**Z2 (K2 A).** Über eine Marke in der Lücke ist der Kopf gegangen und nicht gesprungen.

[[LINE-27]] unterscheidet beides an vier `tick-dt`; gemeint ist dort dann die ganze Zeit seit dem vorigen gerechneten Tick. Liegt im Hänger die Marke „Licht an“, geht das Licht danach an. Mehrere Marken in einer Lücke sind im selben Tick wahr. Eine Grenze bleibt: Springt jemand genau im ersten Tick nach einer Lücke von zwei Sekunden um weniger als acht, zählt auch das als gegangen.

**Z3 (K2 A).** Kommt kein Tick, spielt der Host den Ton weiter.

[[FILE-08]] vergleicht in jedem Tick. Dazwischen gibt es nichts zu vergleichen, und so gibt es im Hänger keine Lücke. Unter B stünde hier: Kommt eine Viertelsekunde lang kein Tick, blendet der Host den Ton aus.

**Z4.** Schläft der Rechner, steht die Show-Zeit.

Wer den Laptop in der Probe zuklappt und nach dem Essen wieder öffnet, findet die Show dort, wo sie war, wie nach einem Neustart mit `:resume` (E6: „Die Show-Zeit läuft weiter, wo sie stand.“). Ohne den Satz täte es jedes Betriebssystem anders. Das Modell zeigt es nicht; der Satz gilt dem Host.

### Der Takt des Bildschirms

**B1 (K3 B).** Der Bildtakt von `main` ist 60 in der Sekunde, mit und ohne Bildschirm: Tick k liegt bei ⌊k·254.016.000.000/60⌋, soweit B3 nichts anderes sagt.

**B2 (K3 B).** Der erste `Output`, an den `main` schreibt, ändert ihn mit `:rate`: einer positiven Zahl von Bildern in der Sekunde oder `:display` für die Bildrate seines Bildschirms.

Der erste `Output` gibt auch die Bezugsgröße ([[RASTER-15]]). So ist bei mehreren mit verschiedenen Bildraten gesagt, welcher den Takt gibt (E13: „gibt einer den Takt“). Jeder andere Bildschirm zeigt das neueste fertige Bild.

| Venue | Bildschirm | `main` rechnet |
| --- | --- | --- |
| `(Output wand :display 1)` | 144 Hz | 60-mal |
| `(Output wand :display 1 :rate 120)` | 144 Hz | 120-mal |
| `(Output wand :display 1 :rate :display)` | 144 Hz | 144-mal |
| `(Output wand :display 1 :rate :display)` | keiner, `run` | 60-mal |
| `(Output wand :display 1 :rate 0)` | | `E-FORM-03` |

Unter A stünde stattdessen: Mit Bildschirm rechnet `main` einen Tick für jedes Bild, das der Bildschirm des ersten `Output` zeigt.

**B3.** Liegt die Bildrate des Bildschirms auf ein Hundertstel genau bei einem ganzen Vielfachen des Bildtakts, gehört jeder Tick von `main` zu einem seiner Bilder, und der Bildtakt ist die Bildrate geteilt durch das Vielfache.

Kaum ein Schirm zeigt genau 60 Bilder; üblich sind 59,94. Ohne den Satz fiele alle siebzehn Sekunden ein Bild weg, sichtbar als kleiner Ruck.

| Bildschirm | `main` rechnet ohne `:rate` |
| --- | --- |
| 59,94 Hz | für jedes Bild, 59,94-mal |
| 119,88 Hz | für jedes zweite, 59,94-mal |
| 240 Hz | für jedes vierte, 60-mal |
| 144 Hz | 60-mal auf dem Raster; jedes Bild steht zwei oder drei Bilder des Schirms lang |
| 50 Hz | 60-mal auf dem Raster; jedes sechste Bild sieht niemand |

**B4.** Eine Island mit `:tick :display` rechnet im selben Takt wie `main`.

So gibt es in einem Programm nur einen Bildtakt.

**B5.** Zeigt gerade kein Bildschirm ein Bild, rechnet eine Island im Bildtakt weiter, ohne die Bildrate eines Schirms mit 60.

Ist der Beamer aus oder das Fenster klein gemacht, laufen Licht, Musik und Ablauf weiter.

**B6.** Ändert sich der Bildtakt im Lauf, liegt der nächste Tick eine Periode des neuen Takts nach dem vorigen.

Wer ein Fenster mit `:rate :display` von einem Schirm auf den anderen zieht, verliert keinen Tick. `tick-dt` ist auch hier die Zeit seit dem vorigen Tick ([[ISLAND-27]]).

### Drehbuch und Aufnahme

**D1.** Im Drehbuch heißt `;; @ k :stands s`: Ab dem Tick k von `show` rechnet s Sekunden lang nichts; `;; @ k i :stands s` heißt dasselbe nur für die Island i.

Ticks zu genau dieser Zeit sind schon betroffen. Außerhalb davon rechnet im Modell weiter jeder Tick ohne Dauer. `s` ist eine Zahl über 0; ein Name, der keine Island ist, macht die Zeile falsch, wie bei den anderen Zeilen.

**D2.** Eine Aufnahme hält je Island fest, welche Ticks sie gerechnet hat und bis zu welchem Tick jeder anderen Island sie dabei gelesen hat; wer sie nachspielt, rechnet dieselben Ticks mit denselben Eingängen.

Beides ist entschieden: 6.6 Punkt 3 sagt es von den ausgelassenen Ticks, 8.2 Punkt 2 von der Zustellung. Die Zustellung gehört dazu, weil schon ein Rückstand, der keinen Tick kostet, sie ändert: Hängt `welt` 50 ms und `main` nicht, liest `main` ihre Nachrichten drei Bilder später. Rückstand ist damit ein Eingang wie eine Taste oder ein Bild, das zu spät kam ([[MEDIA-05]]), und [[ZS-10]] bleibt wahr. Wie die Aufnahme es schreibt, bleibt im Kasten `journal`; im Drehbuch schreibt man D1.

**D3.** `run` und das Nachspielen einer Aufnahme haben keinen Rückstand von sich aus; sie rechnen jeden Tick, den das Drehbuch nicht ausfallen lässt.

Wer einen Film rechnen lässt, bekommt jedes Bild, gleich wie lange es dauert.

### Was man davon sieht

**M1.** Lässt eine Island Ticks aus, meldet `play` es: welche Island, wie viele von wie vielen Ticks, wie lange einer braucht und wie viel Zeit er hat, und nach einem Swap, seit welchem.

```
main kommt nicht mit: 26 von 60 Bildern in der Sekunde, eines braucht 38 ms statt 16,7, seit Swap 4
main kommt wieder mit
```

**M2.** Die Meldung kommt, wenn in einer Sekunde Ticks ausfallen, dann höchstens einmal in der Minute, solange es anhält, und einmal, wenn eine Minute lang keiner mehr ausfiel.

Ein einzelner Hänger gibt so eine Meldung und eine Minute später keine zweite, sondern „kommt wieder mit“.

**M3.** Rückstand ist kein Fehler: Kein Ausdruck scheitert daran, und kein Swap geht deshalb zurück.

6.6 Punkte 1 und 13. `check` sagt zum Rückstand nichts, denn wie schnell ein Rechner ist, steht nicht im Text.

## Wurzeln und Konflikte ohne Karte

- **R2, welche Ticks ausfallen.** 6.6 sagt: „Aufholen ist begrenzt. […] Darüber lässt die Island Ticks aus.“ Ob sie dann bis in die Gegenwart springt oder nur die ältesten auslässt, sagt es nicht. Empfehlung: die ältesten. Der Satz sagt dann für jeden Tick allein, ob er läuft, und unter Überlast fällt jeder dritte aus statt zwölf am Stück; siehe Gegenpositionen.
- **R7 gegen [[ISLAND-23]].** Ohne Bildschirm liegt `main` auf einem festen Takt, und eine Island auf dem Raster holt auf. E13 sagt aber „Bildtakt braucht nichts“, und `main` hat keinen Kopf, an dem man es ändern könnte. Empfehlung: Bildtakt ist Bildtakt. [[ISLAND-23]] bleibt wahr: Es sagt, wo die Ticks liegen, nicht, dass jeder rechnet.
- **R8 gegen [[ISLAND-28]].** 6.6 ist jünger als E13 und sagt ausdrücklich, dass es E13 ändert. Der Satz bekommt den Zusatz „und nach einem ausgefallenen Tick auch darin“.
- **Z1 gegen den Wortlaut von** [[LINE-21]], [[STATE-20]], [[STATE-22]], [[STATE-24]], [[STATE-28]], [[STATE-34]], [[FADE-32]], [[FADE-43]], [[FADE-44]], [[STEP-09]], [[STEP-10]], [[STATES-15]], [[NATIVE-07]], [[FILE-17]], [[EVERY-07]] und [[LINE-27]] (K2). Alle nennen `tick-dt`. Ihr Text bleibt, wie er ist, und Z1 sagt, was `tick-dt` in ihnen heißt; wo ein Beispiel sich ändert, nennt es der Pull Request. Eine Ausnahme schlägt Z1 vor: das „halbe `tick-dt`“ in [[STEP-09]], um das ein `wait` zu früh enden darf, bleibt das gekürzte, sonst endete ein `wait` nach einem Hänger von zwei Sekunden bis zu einer Sekunde zu früh.
- **B1 gegen E13, kern 7 Nr. 3 und [[ISLAND-20]]** (K3).

## Folgen für entschiedenen Text und für Zusagen

- [[ZS-10]] (noch einmal gleich) hält: Ein Tick rechnet mit denselben Eingängen dasselbe, und die Aufnahme hält fest, welche es waren (D2).
- [[ZS-19]] (nie im selben Tick) hält: Auch ein nachgeholter Tick liest nur, was eine Sendezeit vor seiner Zeit hat (R6).
- [[ZS-25]] (keine Nachricht geht verloren) hält: Sie spricht über Ticks, die beginnen, und R5 sagt, welcher liest.
- [[ISLAND-37]] (Hinweis zu Zustand aus Nachrichten im Bildtakt) behält seinen Grund: „in einer Island im Bildtakt wird sie unter Last langsamer“.
- [[ISLAND-31]] (Hinweis, wenn eine Periode länger ist als `:max-dt`) bleibt; der Hinweis gilt nach Z1 nur noch für ein Programm, das `tick-dt` selbst liest. Ob er dann schweigen soll, wo es niemand liest, wäre eine kleine Änderung für später.
- Die Kästen `overrun` und `display-clock` in [[60-islands]] gehen weg. An ihre Stelle tritt ein Kasten `hang`: ein Tick, der nicht endet, die harte Grenze (`:max-tick`), gestrichene Ticks, gesperrte Ausdrücke, die Größengrenze (`:max-size`) und der Speicher (6.6 Punkte 4 bis 9).
- Die Aufnahme bekommt eine Zeile mehr; ältere Aufnahmen spielen wie bisher.

## Gegenpositionen

- **In die Gegenwart springen statt die ältesten auslassen.** Dann wäre der Rückstand unter Überlast im Mittel halb so groß. Aber jedes Mal fielen zwölf Ticks am Stück aus, dreimal in der Sekunde sichtbar als Ruck. Mit R2 fällt jeder dritte aus, gleichmäßig.
- **Zählen, wie viele Ticks nachgeholt werden, statt wie viel Zeit.** Zehn Ticks sind in einer Island mit 1000 Hz ein Hundertstel, in einer mit 10 Hz eine Sekunde. Was man merkt, ist Zeit.
- **Alles nachholen, aber im Hintergrund.** Eine Kopie rechnet die Lücke und wird eingewechselt, wenn sie fertig ist. Das wäre genau und ohne Rückstand, braucht aber doppelt so viel Rechner in dem Moment, in dem einer zu wenig ist.
- **Zu K2: auch `tick-dt` ganz lassen.** Dann stimmte auch SZ-11, wie es dasteht, und Z1 bräuchte keine Liste. Aber eine Feder mit `(* kraft dt)` und `dt` von zwei Sekunden fliegt aus dem Bild und kommt nicht zurück. Dafür gibt es `:max-dt`.
- **Zu K3: A mit einem Hinweis.** `check` könnte warnen, wo ein Bild oder ein Wert je Tick mit einer festen Zahl schwächer wird. Das träfe fast jedes `prev` mit einem Faktor, auch wo es gewollt ist, und der Hinweis stünde in jedem zweiten Programm.
- **Zu K3: der Schirm mit 50 Hz.** In Europa gibt es Beamer, die nur 50 zeigen. Mit 60 Ticks fällt dort jedes sechste Bild weg, und eine Schwenkfahrt ruckelt leicht. `:rate :display` behebt es, und das steht in der `Venue`, wo man den Beamer ohnehin nennt.

## Was offen bleibt

- Der Kasten `hang` (oben).
- `Budget` und Qualität in Stufen (6.6 Punkt 11), Vorrang auf der GPU, Kopien auf mehreren Rechnern (`cluster`).
- Welche Uhr der Meister der Show-Zeit ist, wenn das Audiogerät etwas anders geht als der Rechner (NL). Bis dahin ist es die des Rechners.
- Der Kasten `offline`: `:exact` im Bildtakt.
