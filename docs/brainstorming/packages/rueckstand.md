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
- Punkt 10: „Eine Island hält keine andere auf.“ Punkt 13: „Rückstand in der Bewährungszeit […] nimmt nichts zurück. Er wird mit ‚seit Swap N‘ gemeldet“, mit einer Ausnahme für `:installation` mit einem `Budget`. Punkt 14: „Klang wartet auf nichts. Ein verpasster Block ist Stille nach 6.3 und wird gezählt (E13).“
- `ne-abschluss.md` 8.2 Punkt 2 (entschieden am 03.12.2026): Das Journal schreibt für eine nicht exakte Island mit, „was eine nicht exakte Island von außerhalb liest“, darunter „die Zeiten ihrer Ticks“ und „die Zustellung von anderen Islands, als Nummer des sendenden Ticks“.
- E19 Regel 5: „Jede geänderte Island wechselt an ihrem ersten Tick ab T“. T ist eine Show-Zeit; ein nachgeholter Tick vor T rechnet also noch die alte Fassung, und fällt der Tick bei T aus, wechselt der nächste.
- [[EFFECT-10]]: „Von einem verspäteten Tick verwirft die Runtime nur Bilder und Klang-Blöcke.“
- [[ISLAND-12]] nennt `:on-overrun` und `:max-catchup`; „was sie bewirken, sagen andere Pakete.“ [[ISLAND-20]]: der Bildtakt ist `:tick :display`, „Standard für `main`; ohne Bildschirm fester Takt 60“. [[ISLAND-27]]: „`tick-dt` ist die Show-Zeit seit dem vorigen ausgeführten Tick der Island.“ [[ISLAND-28]]: „Außerhalb von `:exact` gilt die Obergrenze `:max-dt` (Standard 100 ms).“

**Zwei Fälle, die man auseinanderhalten muss.**

- **Ein Hänger.** Der Rechner steht kurz und ist danach wieder schnell genug: Windows sucht nach Updates, ein Fenster wird gezogen, ein großes Bild wird geladen.
- **Überlast.** Jeder Tick braucht länger, als Zeit ist. Der Rückstand wächst, bis etwas ausfällt.

Ein guter Satz muss beides können: nach einem kleinen Hänger nichts verlieren und bei Überlast in der Gegenwart bleiben.

**Wie gerechnet.** Kein Beispiel unten ist vom Modell gerechnet; es kennt noch keinen Rückstand. Die Zahlen folgen von Hand aus den Sätzen, die längeren mit einem kleinen Skript, das nur die Sätze R1 bis R8 und Z1 kennt. In den Beispielen steht der Rechner nach einer Zeile des Drehbuchs still, `;; @ 2 :stands 2.0`; was sie heißt, sagt D1.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Art | spürbar ([[ADR-0079]] Satz 1)? | Karte |
| --- | --- | --- | --- |
| K1 wie weit eine Island aufholt (R2, R3) | Wurzel; E13 und 6.6 nennen keine Zahl | ja: In SZ-16 erscheint der Strich eine Zehntelsekunde oder eine Sekunde nach dem Stift | ja |
| K2 wo die Show nach einem Hänger weitergeht (Z1 bis Z6) | Konflikt mit [[LINE-21]], [[STATE-20]] und weiteren, die `tick-dt` zählen | ja: In SZ-07 springt die Musik zurück, setzt aus oder läuft durch | ja |
| K3 wie oft `main` mit Bildschirm rechnet (B1, B2) | Konflikt mit E13, kern 7 Nr. 3, [[ISLAND-20]] | ja: In SZ-06 sind die Spuren auf einem Schirm mit 144 Hz weniger als halb so lang | ja |
| R2 welche Ticks ausfallen: die ältesten | Zweifel: 6.6 sagt nur „darüber“ | nein: Beide Lesarten rechnen gleich viele Ticks; siehe Gegenpositionen | nein |
| R7 was verspätet heißt | Zweifel: [[EFFECT-10]] sagt es nicht | nein: Die andere Lesart ließe unter Überlast das Bild einfrieren, und das schließt 6.6 aus | nein |
| R8 Bildtakt und Sample-Takt holen nie auf | Konflikt: [[ISLAND-23]] sagt „mit festem Takt 60 auf dem Raster“, E13 „Bildtakt braucht nichts“; für den Sample-Takt sagt E13 nur, dass verpasste Blöcke gezählt werden | nein: Holte eine Klang-Island auf, schwiege sie unter Überlast; das will niemand | nein |
| R9 `:max-dt` auch in `:exact` | Konflikt mit [[ISLAND-28]]; 6.6 Punkt 3 ist später und hat ihn schon gelöst | nein | nein |
| R11 die Reihenfolge nach einem Hänger | Zweifel: kein entschiedener Text | nein: ohne den Satz ein Fehlton in SZ-07, den niemand will | nein |
| Z7 der Rechner schläft | Zweifel: kein entschiedener Text | nein: Niemand lässt den Rechner in der Show schlafen | nein |
| M2 ein einzelner Ruckler meldet nichts | 6.6 Punkt 2: „nichts; gezählt“ | nein | nein |
| B3 bis B6, D1 bis D3, M1, M3 | Folgen und Werkzeug | nein | nein |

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

**Warum A.** Eine Zehntelsekunde ist lang genug für die Ruckler, die ein Rechner im Lauf eines Abends hat. Unter Überlast bleibt sie stehen, solange die Last bleibt: Der Strich folgt dem Stift dann mit spürbarem Abstand, aber man kann weitermalen. Eine kleinere Zahl wie 0.05 halbierte den Abstand, und schon ein Ruckler von 60 ms kostete Ticks. Es ist außerdem die Zahl, die für `:max-dt` schon gilt ([[ISLAND-28]]). Wer es anders will, schreibt es an den Kopf der Island, `:max-catchup 1.0` oder `:on-overrun :skip`. Für Bild und Ton gilt die Zahl nicht: `main` und Islands, die Ton Sample für Sample rechnen, holen nie auf (R8).

## K2 Wo geht die Show nach einem Hänger weiter?

SZ-07, „Ein Abend“, im Finale: `ablauf` rechnet mit 60 Hz und sagt, wie lange der Akt schon läuft. Das Intro endet nach 20 Sekunden von selbst (`:after 20.0`), und im Finale geht die Musik nach dieser Zeit.

```
(send (state-time betrieb) -> zeit)                          ; in der Island ablauf
…
(output speakers (if (is akt Finale) (audio musik zeit) (silence)))
```

Nach zehn Sekunden im Finale hängt der Rechner zwei Sekunden.

- **A: Dort, wo sie ohne den Hänger wäre (Empfehlung).** Die Musik spielt durch. Das Bild steht zwei Sekunden und ist dann dort, wo die Musik ist. Ein Intro, das im Hänger zu Ende ginge, ist danach zu Ende. Läuft in der Lücke mehreres nacheinander ab, holt die Show es in den nächsten Bildern nach, Schritt für Schritt, und stimmt danach wieder mit der Uhr und mit anderen Rechnern überein. Eine Blende, die jemand im Hänger auslöst, beginnt danach und dauert so lange wie immer.
- **B: Dort, wo sie stand.** Ein Hänger ist wie eine Pause: Fallen Ticks aus, zählt die Lücke nicht, und `tick-dt` ist danach eine Periode. Die Musik setzt nach einer Viertelsekunde aus und geht danach dort weiter, wo sie stand; das änderte [[FILE-11]] („Kommt ein Tick zu spät, spielt der Ton weiter“). Das Intro endet zwei Sekunden später, ebenso alles Weitere. Was mit `now` rechnet, wie die Ringe in SZ-06, springt trotzdem um zwei Sekunden vor. Hängt nur eine Island, bleibt sie für den Rest des Abends hinter den anderen.
- **Was der Text von heute ergäbe,** ist keins von beidem: `state-time` zählt `tick-dt`, und das ist nach einer Lücke höchstens 100 ms. Die Musik spielt im Hänger weiter, und danach springt sie um 1,8 Sekunden zurück, damit sie wieder zum Akt passt ([[FILE-09]]). Diese Antwort biete ich nicht an.

| Programm | A | B |
| --- | --- | --- |
| `(let [k (playhead stueck)] (seconds k))` mit `;; @ 2 :stands 2.0`, erster Tick nach dem Hänger | 2.0166667 | 0.016666668 |
| `(passed? stueck.m k)` mit der Marke `m` bei 0:01, die im Hänger lag | wahr in diesem Tick | wahr eine Sekunde nach dem Hänger |
| `(xfade szene :time 2.0 …)`, kurz vor dem Hänger ausgelöst | fertig | geht weiter |
| dieselbe, im Hänger ausgelöst | beginnt danach, zwei Sekunden lang | ebenso |
| vier Schritte zu 0,5 Sekunden, `(wait 0.5)` | alle vier in den vier Bildern nach dem Hänger, dann wieder im Takt | jeder zwei Sekunden später |
| `tick-dt` im ersten Tick danach, wie ein Programm es liest | 0.1 | 0.016666668 |
| `(seconds now)` im ersten Tick danach | 2.0166667 | 2.0166667; `now` und `playhead` laufen auseinander |

**Eine Ausnahme unter beiden Antworten:** Hängt nur `ablauf` und `main` nicht, liest `main` zwei Sekunden lang dieselbe Zeit. Dann wartet der Ton still an dieser Stelle ([[FILE-10]]) und setzt danach unter A dort ein, wo er ohne den Hänger wäre.

Unter A bleibt `:max-dt`, wo es schützt: Eine Feder oder ein Schwarm, die ihr Tempo selbst mit `tick-dt` rechnen, sehen auch nach einem langen Hänger höchstens 100 ms und fliegen nicht auseinander. Nur was die Sprache selbst an Zeit zählt, zählt ganz (Z1).

**Der Preis von A.** Wer sich seine Stelle selbst aus `tick-dt` aufzählt, bleibt zurück. SZ-11 tut das heute mit `position` in drei Islands: `(+ p tick-dt)`. Das Programm ist älter als `playhead` und müsste ihn benutzen. Ich schreibe es im selben Pull Request um. Und wer im Hänger des Intros GO drückt, um das Bild vor sich zu beenden, bekommt danach einen Wechsel und nicht zwei: Der erste Tick nimmt das GO, und die abgelaufene Zeit des Intros zählt dann nicht mehr ([[STATES-12]]).

**Warum A.** Bei einem Konzert, in einem Museum und überall, wo Musik läuft, ist das Bild der Teil, der stolpern darf. Eine Show, die nach jedem Hänger ein Stück später ist, muss am Ende jemand von Hand einholen.

## K3 Wie oft rechnet `main`, wenn der Bildschirm 144 Bilder zeigt?

SZ-06, „Live ändern“: Die Ringe ziehen Spuren. In jedem Tick bleiben 96 von 100 Teilen der alten.

```
spur (+ (* (prev spur (fill (rel 1.0) (rgb 0.0 0.0 0.0))) 0.96)
        (draw-rings ringe :highlight mitte :phase phase))
```

Der Beamer zeigt 60 Bilder in der Sekunde, der Bildschirm am Laptop vielleicht 144.

- **A: 144-mal, wie der Bildschirm.** So steht es in E13. Jede Bewegung ist so weich, wie der Schirm es kann. Auf dem Laptop ist die Spur nach 0,12 Sekunden halb verblasst, auf dem Beamer nach 0,28: Du probst ein anderes Bild, als du zeigst.
- **B: 60-mal, auf jedem Bildschirm (Empfehlung).** Die Spur ist überall gleich lang, auch in `run`, in einer Aufnahme und am Museumsrechner. Nur wenn der Rechner nicht mitkommt, wird sie länger. Wer mehr will, sagt es in der `Venue`: `(Output wand :display 1 :rate 120)`, oder `:rate :display` für den Takt des Schirms.

| Programm | 60 Hz | 144 Hz unter A | 144 Hz unter B |
| --- | --- | --- | --- |
| die Spur in SZ-06 (0.96 je Tick), Rest nach einer Sekunde | 8,6 % | 0,3 % | 8,6 % |
| `pegel` in SZ-10, `(nachleuchten (port mic level) 0.9)`, halb verklungen nach | 0,11 s | 0,05 s | 0,11 s |
| Ticks in einer Sekunde, also was ein Zähler dazuzählt | 60 | 144 | 60 |
| `(playhead stueck)` nach einer Sekunde | 1 s | 1 s | 1 s |
| eine schnelle Bewegung | weich | weicher | wie bei 60, auf 144 Hz mit einem leichten Zittern, weil 60 nicht in 144 aufgeht |

Im Korpus klingt in elf Programmen etwas mit einer festen Zahl je Tick ab (20a, 20b, 24, 26, 29, 38, 40, `projekt/szenen/finale`, `projekt/szenen/sturm`, SZ-06, SZ-10). Sechs rechnen es mit `tick-dt` um, wie SZ-04 mit `(pow (control nachleuchten) (* 60.0 dt))` (04, `projekt/klang`, SZ-01, SZ-02, SZ-04, SZ-05). SZ-09 und 06 rechnen acht Schritte einer Simulation je Bild: Auf dem Schirm mit 144 Hz wächst ihr Muster 2,4-mal so schnell und kostet die Grafikkarte 2,4-mal so viel.

**Warum B, gegen E13.** E13 stammt vom 30.11., vor den Szenarien. In mehr als der Hälfte der Programme, die etwas nachklingen lassen, steht „bleibt zu 96 %“, gemeint an einem Schirm mit 60 Bildern. p5.js hält es ebenso: Es zeichnet auch auf schnelleren Schirmen 60-mal, solange man nichts anderes sagt ([`_targetFrameRate`](https://github.com/processing/p5.js/blob/main/src/core/main.js)); bei Processing [sind 60 der Standard](https://processing.org/reference/frameRate_.html), und in TouchDesigner ist die Bildrate eine Zahl des Projekts, die man selbst [auf die des Schirms stellt](https://docs.derivative.ca/Perfect_Playback). Wer malt, will jedes Bild, das der Schirm zeigen kann; dafür ist `:rate`.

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
| `(defisland a :tick 120 :max-catchup 4 …)` | keiner, vier Sekunden |
| `(defisland a :tick 120 :on-overrun :skip …)` | keiner |
| `(defisland a :tick 120 :replicate :exact :on-overrun :skip …)` | keiner |
| `(defisland a :tick 120 :max-catchup -1.0 …)` | `E-FORM-03` |
| `(defisland a :tick 120 :on-overrun :later …)` | `E-FORM-03` |
| `(defisland a :tick 120 :on-overrun :skip :max-catchup 0.5 …)` | `E-FORM-03` |
| `(defisland a :tick :display :on-overrun :catch-up …)` | `E-FORM-03` |

E13 nennt `:on-overrun` nur für Islands ohne `:exact`. Seit 6.6 Punkt 3 lässt auch eine exakte Ticks aus, und damit gilt das Wort auch dort.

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

`main` rechnet Tick 0 (Wert 0) und nach dem Hänger Tick 7 (Wert 3). `check` gibt dazu wie heute den Hinweis `W-HINWEIS-20` ([[ISLAND-37]]).

**R6.** Ein nachgeholter Tick liest, rechnet und sendet wie jeder andere.

Er liest, was ihm bis zu seinem Beginn zugestellt ist ([[ISLAND-05]]) und eine Sendezeit vor seiner Zeit hat ([[ISLAND-03]]). Seine Nachrichten tragen die Zeit seines Ticks ([[ISLAND-02]]), und seine Wirkungen geschehen ([[EFFECT-10]]). Ein DMX-Wert oder eine MIDI-Note aus einem nachgeholten Tick geht also hinaus, höchstens eine Zehntelsekunde zu spät; eine aus einem ausgefallenen nicht.

**R7.** Verspätet ist ein Bild, wenn bis zum nächsten Bild des Schirms schon ein neueres fertig ist, und ein Klang-Block, wenn er fertig wird, nachdem er zu hören gewesen wäre.

[[EFFECT-10]] sagt, dass die Runtime von einem verspäteten Tick nur Bilder und Klang-Blöcke verwirft, und nicht, was verspätet heißt. Hieße es „später als seine Zeit“, zeigte eine Island unter Überlast gar kein Bild mehr, denn sie ist dann immer spät. So bleibt das Bild und wird nur langsamer, wie 6.6 es an seinem Beispiel sagt („Das Bild wird langsamer, bleibt aber“), und nach einem Hänger blitzen die nachgeholten Bilder nicht auf.

**R8.** Von mehreren fälligen Ticks rechnet eine Island im Bildtakt nur den letzten, und eine Island im Sample-Takt von mehreren fälligen Blöcken nur den letzten, wenn sie kein `:max-catchup` hat.

Bildtakt: „Bildtakt braucht nichts“ (E13), mit und ohne Bildschirm. Mit `;; @ 2 :stands 0.1` steht `main` ab ihrem Tick 1; danach sind 1 bis 7 fällig, und sie rechnet 7. `[(round-int (* 60.0 (seconds now))) n]` mit `n` als Zähler gibt `[0 1], [7 2], [8 3]`. In der Messung vom 27.12. mit 60 ms je Tick läge `main` nach 40 Sekunden nicht zurück; sie rechnete rund 17 Bilder in der Sekunde statt 60. Die Sendezeit eines solchen Ticks bleibt der Beginn seines Rechnens ([[ISLAND-24]]).

Sample-Takt: Die Ticks eines Blocks beginnen zusammen ([[ISLAND-22]]), also fällt ein Block ganz aus oder gar nicht, und als seine Zeit zählt die seines ersten Samples. Braucht eine Island mit `:tick 48000 :block 256` 6 ms für einen Block von 5,3 ms, fällt so jeder neunte aus, und man hört ein Knacken. Mit einer Zehntelsekunde Aufholen käme jeder Block eine Zehntelsekunde zu spät und fiele nach R7 weg: Die Island rechnete mit voller Last und schwiege. Verpasste Blöcke werden gezählt (E13).

**R9.** Auch eine `:exact`-Island lässt Ticks aus, und in dem Tick danach ist `tick-dt` auch in ihr höchstens `:max-dt`, aber mindestens eine Periode.

So 6.6 Punkt 3. Solange nichts ausfällt, bleibt es bei [[ISLAND-28]]. Der Zusatz trifft langsame Islands: In einer mit 5 Hz ist `tick-dt` 0.2 Sekunden und bliebe es auch nach einer Lücke.

**R10.** Rückstand hat jede Island für sich.

6.6 Punkt 10: „Eine Island hält keine andere auf.“ Braucht `main` 60 ms für ein Bild, sendet `welt` mit 120 Hz weiter pünktlich, und die Lampen laufen glatt. Hängt `welt`, rechnet `main` weiter mit dem, was da ist, und liest die Nachrichten der nachgeholten Ticks in seinem nächsten Tick ([[ISLAND-03]]). Im Modell zeigt es die Zeile `;; @ 12 welt :stands 0.2` (D1): Nur `welt` lässt Ticks aus. Für die Engine heißt das, dass Islands nebeneinander rechnen müssen; heute rechnet sie alle nacheinander. Das wird ein eigener Auftrag.

**R11.** Hingen mehrere Islands zugleich, beginnen ihre fälligen Ticks danach in der Folge ihrer Zeiten; eine Island im Bildtakt wartet darauf höchstens eine Periode.

Ohne den Satz begänne `main` in SZ-07 seinen einen Tick vielleicht, bevor `ablauf` nachgeholt hat. Es läse die Zeit von vor dem Hänger, und die Musik spränge für ein Bild zwei Sekunden zurück. Mit ihm liest `main` in Tick 121 die Zeit aus Tick 120 von `ablauf`. Das Warten ist auf ein Bild begrenzt; danach gilt R10.

**R12.** Ein Swap zur Show-Zeit T gilt in jeder Island ab dem ersten gerechneten Tick, dessen Zeit nicht vor T liegt.

E19 Regel 5: „Jede geänderte Island wechselt an ihrem ersten Tick ab T“. Ein nachgeholter Tick vor T rechnet noch die alte Fassung. Fällt der Tick bei T aus, wechselt der nächste:

```
(let [n (+ (prev n 0) 1)] n)
;; @ 2 :stands 0.1
;; === swap 3
(let [n (+ (prev n 0) 10)] n)
```

`main` rechnet Tick 0 (Wert 1) und nach dem Hänger Tick 7 mit der neuen Fassung (Wert 11).

**R13.** `show` rechnet wie jede Island auf dem Raster, und `level` kommt zu jedem Tick, den sie rechnet, über die Samples seit dem vorigen.

[[DEVICE-19]] sagt „zu jedem Tick von `show`, also 120-mal je Sekunde“; nach einem Hänger sind es weniger. [[DEVICE-18]] sagt schon „der Samples seit dem vorigen Wert“. Eine Zeile des Drehbuchs, deren Tick ausfällt, gilt im nächsten gerechneten.

### Die Zeit nach einer Lücke

Eine Lücke ist, was zwischen zwei gerechneten Ticks einer Island mehr als eine Periode ist.

**Z1 (K2 A).** Wo die Sprache selbst Zeit zählt, zählt sie die ganze Zeit seit dem vorigen gerechneten Tick, auch über `:max-dt` hinaus.

Das sind:

- `playhead` ([[LINE-21]])
- `time-true`, `since-enter` und `state-time` ([[STATE-20]], [[STATE-22]], [[STATES-15]])
- `:after` in einem `states`, `wait`, `:timeout` und `stay … :for` ([[STATES-10]], [[STEP-09]], [[STEP-13]], [[STEP-15]])
- `:time` an einem `xfade` und `retain` ([[FADE-32]], [[FADE-43]], [[FADE-44]])
- `debounce` und `pulse-rate` ([[STATE-28]], [[STATE-34]])
- das Alter in `delay` ([[NATIVE-07]])
- die Zeit hinter `:on` an `texture` und `audio` ([[FILE-17]])

Blenden von Cues zählen schon heute die Show-Zeit ([[CUE-24]]). Nicht dabei ist `smooth`: Er ist keine Uhr, er gleitet, und nach einer Lücke soll er weitergleiten und nicht springen. Auch `tick-dt` und `tick-rate` im Programm bleiben begrenzt ([[ISLAND-28]]).

| Programm, 60 Hz, `;; @ 2 :stands 2.0` | Wert in Tick 0 | im ersten Tick danach (121) |
| --- | --- | --- |
| `(seconds tick-dt)` | 0.016666668 | 0.1 |
| `(seconds (time-true true))` | 0.0 | 2.0166667 |
| `(let [t (+ (prev t 0.0) (seconds tick-dt))] t)` | 0.016666668 | 0.11666667 |
| `(seconds now)` | 0.0 | 2.0166667 |

Das gilt auch ohne Rückstand, wo eine Periode länger ist als `:max-dt`: In einer Island mit 5 Hz geht `time-true` heute nur halb so schnell wie die Uhr, weil ihr `tick-dt` in jedem Tick auf 100 ms gekürzt ist ([[ISLAND-31]]). Danach geht es richtig.

**Z2 (K2 A).** Was in dem Tick nach einer Lücke erst beginnt, zählt in ihm höchstens eine Periode.

Drückt jemand GO, während der Rechner hängt, liest es der erste Tick danach, und die Blende von zwei Sekunden dauert zwei Sekunden: In Tick 121 hat der neue Fall das Gewicht 0.0083333 (ein Sechzigstel von zwei Sekunden) und nicht 1. Ebenso beginnt ein `retain` für ein Element, das erst in diesem Tick fehlt, und ein `wait`, der in ihm anfängt.

**Z3 (K2 A).** Was nach einem Wechsel oder einem Schritt von einer Lücke übrig ist, zählt in den nächsten Ticks weiter, bis es verbraucht ist.

In einem Tick wechselt ein `states` höchstens einmal ([[STATES-11]]). Ein Ablauf aus Zuständen zu je 0,5 Sekunden ist nach dem Hänger von zwei Sekunden in Tick 121 im zweiten, in 122 im dritten, in 123 im vierten und in 124 im fünften; dort ist er eine Fünfzehntelsekunde alt, und der sechste kommt in Tick 150, pünktlich bei 2,5 Sekunden. `(sequence (repeat (send 1 -> p) (wait 0.5)))` sendet in denselben Ticks: 0, 121, 122, 123, 124, 150. So geht jeder Befehl der versäumten Schritte hinaus, in seiner Reihenfolge.

[[STATES-15]] und [[STEP-10]] begrenzen das Nachholen auf „höchstens ein `tick-dt` vor dem Tick“. Das bleibt ohne Lücke so, auch in ihren Beispielen.

**Z4 (K2 A).** Ein `wait` endet in dem ersten Tick, dem bis zu seinem Ende höchstens eine halbe Periode der Island fehlt.

[[STEP-09]] sagt „höchstens ein halbes `tick-dt`“. Mit der ganzen Lücke endete ein `wait` bis zu einer Sekunde zu früh. Ohne Lücke ist beides dasselbe, solange die Periode nicht über `:max-dt` liegt. `:after`, `:timeout` und `stay … :for` folgen ihm ([[STATES-10]], [[STEP-13]], [[STEP-15]]).

**Z5 (K2 A).** Über eine Lücke läuft ein Kopf in einem `Loop` so oft um, wie die Zeit reicht.

Der Kreis geht von 1,0 bis 1,5 Sekunden, der Kopf steht vor dem Hänger bei 1,2. Danach steht er bei 1,2166667 und nicht bei 3,2 hinter dem Kreis. [[LINE-23]] rechnet nur einen Umlauf und lässt den Kopf aus einem Kreis, der kürzer ist als ein Tick; das bleibt für einen Kreis, der kürzer ist als eine Periode.

**Z6 (K2 A).** Über eine Marke in der Lücke ist der Kopf gegangen und nicht gesprungen; steht er danach näher am Anfang als zuvor, zählt es als Sprung.

[[LINE-27]] unterscheidet beides an vier `tick-dt`. Nach vorn ist damit die ganze Zeit seit dem vorigen gerechneten Tick gemeint, zurück eine Periode. Liegt im Hänger die Marke „Licht an“, geht das Licht danach an; mehrere Marken sind im selben Tick wahr. In einem Kreis, der im Hänger umlief, kommen die übrigen Marken in der nächsten Runde. Eine Grenze bleibt: Springt jemand genau im ersten Tick nach einer Lücke von zwei Sekunden um weniger als acht nach vorn, zählt auch das als gegangen.

**Z7.** Schläft der Rechner, steht die Show-Zeit.

Wer den Laptop in der Probe zuklappt und nach dem Essen wieder öffnet, findet die Show dort, wo sie war, wie nach einem Neustart mit `:resume` (E6: „Die Show-Zeit läuft weiter, wo sie stand.“). Anders als bei einem Hänger läuft dabei auch keine Musik weiter, und niemand erwartet, dass die Show ohne den Rechner weitergegangen ist. Ohne den Satz täte es jedes Betriebssystem anders. Das Modell zeigt es nicht; der Satz gilt dem Host.

**Der Ton braucht keinen eigenen Satz.** „Kommt ein Tick zu spät, spielt der Ton weiter“ ([[FILE-11]]). Heute springt er danach um knapp 0,2 Sekunden zurück, wenn ein Tick 300 ms dauert, weil die Zeit des Programms nur um 100 ms vorrückt; mit Z1 rückt sie um 300 vor, und nichts ist zu hören.

### Der Takt des Bildschirms

**B1 (K3 B).** Der Bildtakt von `main` ist 60 in der Sekunde, mit und ohne Bildschirm: Tick k liegt bei ⌊k·254.016.000.000/60⌋, soweit B3 nichts anderes sagt.

**B2 (K3 B).** Der im Text erste `Output`, an den `main` schreibt, ändert ihn mit `:rate`: einer positiven Zahl von Bildern in der Sekunde oder `:display` für die Bildrate seines Bildschirms.

Der erste `Output` gibt auch die Bezugsgröße ([[RASTER-16]]). So ist bei mehreren mit verschiedenen Bildraten gesagt, welcher den Takt gibt (E13: „gibt einer den Takt“). Jeder andere Bildschirm zeigt das neueste fertige Bild.

| Venue | Bildschirm | `main` rechnet |
| --- | --- | --- |
| `(Output wand :display 1)` | 144 Hz | 60-mal |
| `(Output wand :display 1 :rate 120)` | 144 Hz | 120-mal |
| `(Output wand :display 1 :rate :display)` | 144 Hz | 144-mal |
| `(Output wand :display 1 :rate :display)` | keiner, `run` | 60-mal |
| `(Output wand :display 1 :rate 0)` | | `E-GERAET-02`, wie jeder falsche Wert an einem Ausgang ([[DEVICE-22]]) |
| `:rate` an einem anderen als dem ersten | | `E-GERAET-02` |
| keine `Venue` | 144 Hz | 60-mal |

In SZ-16 steht `:rate 120` also an `wall`, dem ersten; der Takt gilt für `main` und damit auch für das Bild auf dem Stiftdisplay.

Unter A stünde stattdessen: Mit Bildschirm rechnet `main` einen Tick für jedes Bild, das der Bildschirm des ersten `Output` zeigt.

**B3.** Weicht die Bildrate des Bildschirms um höchstens ein Hundertstel ihrer selbst von einem ganzen Vielfachen des Bildtakts ab, gehört jeder Tick von `main` zu einem seiner Bilder, und der Bildtakt ist die Bildrate geteilt durch das Vielfache.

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

Wer ein Fenster mit `:rate :display` von einem Schirm auf den anderen zieht, verliert keinen Tick; gezählt wird von dort an weiter. `tick-dt` ist auch hier die Zeit seit dem vorigen Tick ([[ISLAND-27]]).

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
  am längsten braucht raymarch in Zeile 31: 29 ms
klang: 12 von 188 Blöcken in der Sekunde verpasst
main kommt wieder mit
```

6.6 Punkt 3 will die Zeiten „je Island, Ausdruck und Pass“; die Meldung nennt den teuersten Ausdruck oder Pass.

**M2.** Die Meldung kommt, wenn in drei Sekunden nacheinander Ticks ausfallen, dann höchstens einmal in der Minute, solange es anhält, und einmal, wenn eine Minute lang keiner mehr ausfiel.

Ein einzelner Ruckler oder Hänger gibt keine Meldung, er wird gezählt: „einzelne Ticks oder Bilder kommen nicht rechtzeitig | nichts; gezählt“ (6.6 Punkt 2).

**M3.** Rückstand ist kein Fehler: Kein Ausdruck scheitert daran, und kein Swap geht deshalb zurück.

6.6 Punkte 1 und 13. Die Ausnahme dort, `:installation` mit einem `Budget`, kommt mit dem `Budget`; bis dahin gibt es sie nicht. `check` sagt zum Rückstand nichts, denn wie schnell ein Rechner ist, steht nicht im Text.

## Wurzeln und Konflikte ohne Karte

- **R2, welche Ticks ausfallen.** 6.6 sagt: „Aufholen ist begrenzt. […] Darüber lässt die Island Ticks aus.“ Ob sie dann bis in die Gegenwart springt oder nur die ältesten auslässt, sagt es nicht. Empfehlung: die ältesten. Der Satz sagt dann für jeden Tick allein, ob er läuft, und unter Überlast fällt etwa jeder dritte aus statt zwölf am Stück; siehe Gegenpositionen.
- **R7, was verspätet heißt.** Nach dem Wortlaut könnte es jeder Tick sein, der nach seiner Zeit beginnt. Empfehlung: nur, was niemand mehr sieht oder hört. Unter anhaltender Überlast beginnt jeder Tick zu spät, und Bild und Ton wären sonst ganz weg.
- **R8 gegen [[ISLAND-23]].** Ohne Bildschirm liegt `main` auf einem festen Takt, und eine Island auf dem Raster holt auf. E13 sagt aber „Bildtakt braucht nichts“, und `main` hat keinen Kopf, an dem man es ändern könnte. Empfehlung: Bildtakt ist Bildtakt. [[ISLAND-23]] bleibt wahr: Es sagt, wo die Ticks liegen, nicht, dass jeder rechnet.
- **R9 gegen [[ISLAND-28]].** 6.6 ist jünger als E13 und sagt ausdrücklich, dass es E13 ändert.
- **Z1 gegen den Wortlaut von** [[LINE-21]], [[STATE-20]], [[STATE-22]], [[STATE-28]], [[STATE-34]], [[FADE-32]], [[FADE-43]], [[FADE-44]], [[NATIVE-07]] und [[FILE-17]] (K2). Alle nennen `tick-dt`. Ihr Text bleibt, wie er ist, und Z1 sagt, was `tick-dt` in ihnen heißt; wo ein Beispiel sich ändert, nennt es der Pull Request.
- **Z3 gegen [[STATES-15]] und [[STEP-10]]** („höchstens ein `tick-dt` vor dem Tick“), **Z4 gegen [[STEP-09]]** („höchstens ein halbes `tick-dt`“), **Z5 gegen [[LINE-23]]** (nur ein Umlauf), **Z6 gegen [[LINE-27]]** (vier `tick-dt`). Alle vier Sätze gelten ohne Lücke weiter, und mit ihnen ihre Beispiele.
- **B1 gegen E13, kern 7 Nr. 3 und [[ISLAND-20]]** (K3), dazu [[ISLAND-29]] („im Bildtakt die Periode der Anzeige“): gemeint ist die des Bildtakts. Mit `:rate :display` und unter B3 liegen Ticks von `main` nicht auf dem Raster; [[TIME-03]] („auf dem Raster seiner Island“) meint dann die Zeit des Bildes.
- **R13 gegen [[DEVICE-19]]** („also 120-mal je Sekunde“): gilt, solange kein Tick von `show` ausfällt.

## Folgen für entschiedenen Text und für Zusagen

- [[ZS-10]] (noch einmal gleich) hält: Ein Tick rechnet mit denselben Eingängen dasselbe, und die Aufnahme hält fest, welche es waren (D2).
- [[ZS-19]] (nie im selben Tick) hält: Auch ein nachgeholter Tick liest nur, was eine Sendezeit vor seiner Zeit hat (R6).
- [[ZS-25]] (keine Nachricht geht verloren) hält: Sie spricht über Ticks, die beginnen, und R5 sagt, welcher liest.
- [[ISLAND-37]] (Hinweis zu Zustand aus Nachrichten im Bildtakt) behält seinen Grund: „in einer Island im Bildtakt wird sie unter Last langsamer“.
- [[ISLAND-31]] (Hinweis, wenn eine Periode länger ist als `:max-dt`) bleibt; der Hinweis gilt nach Z1 nur noch für ein Programm, das `tick-dt` selbst liest. Ob er dann schweigen soll, wo es niemand liest, wäre eine kleine Änderung für später.
- Beispiele, die heute am Kasten `overrun` halten, werden bestimmt: die beiden in [[ISLAND-12]]. Die Erläuterungen in [[EFFECT-10]], [[ISLAND-23]] und [[FILE-11]] ändern sich, und `docs/conventions.md` nennt die neue Zeile des Drehbuchs.
- [[FALLBACK-13]] (alle Noten aus) hält: Rechnet eine Island eine Sekunde lang nicht, enden ihre Noten, auch bei einem Hänger. [[GPU-57]] hält: Welcher Wert eines `readback` angekommen ist, ist ein Eingang des Ticks.
- [[SRC-15]] (`:slew`) rückt je Tick von `show` um einen Schritt; nach einem Hänger geht der Fader so von dort weiter, wo er war, und springt nicht.
- Die Kästen `overrun` und `display-clock` in [[60-islands]] gehen weg. An ihre Stelle tritt ein Kasten `hang`: ein Tick, der nicht endet, die harte Grenze (`:max-tick`), gestrichene Ticks, gesperrte Ausdrücke, die Größengrenze (`:max-size`) und der Speicher (6.6 Punkte 4 bis 9).
- Die Aufnahme bekommt eine Zeile mehr; ältere Aufnahmen spielen wie bisher.

## Gegenpositionen

- **Zu R2: in die Gegenwart springen statt die ältesten auslassen.** Dann wäre der Rückstand unter Überlast im Mittel halb so groß. Aber jedes Mal fielen zwölf Ticks am Stück aus, dreimal in der Sekunde sichtbar als Ruck. Mit R2 fällt etwa jeder dritte aus, gleichmäßig.
- **Zählen, wie viele Ticks nachgeholt werden, statt wie viel Zeit.** Zehn Ticks sind in einer Island mit 1000 Hz ein Hundertstel, in einer mit 10 Hz eine Sekunde. Was man merkt, ist Zeit.
- **Alles nachholen, aber im Hintergrund.** Eine Kopie rechnet die Lücke und wird eingewechselt, wenn sie fertig ist. Das wäre genau und ohne Rückstand, braucht aber doppelt so viel Rechner in dem Moment, in dem einer zu wenig ist.
- **Zu K2: auch `tick-dt` ganz lassen.** Dann stimmte auch SZ-11, wie es dasteht, und Z1 bräuchte keine Liste. Aber eine Feder mit `(* kraft dt)` und `dt` von zwei Sekunden fliegt aus dem Bild und kommt nicht zurück. Dafür gibt es `:max-dt`.
- **Zu K3: A mit einem Hinweis.** `check` könnte warnen, wo ein Bild oder ein Wert je Tick mit einer festen Zahl schwächer wird. Das träfe fast jedes `prev` mit einem Faktor, auch wo es gewollt ist, und der Hinweis stünde in jedem zweiten Programm. `nf-abschluss.md` hat einen solchen Hinweis vorgemerkt (Y36: „wo ein Raster mit Zustand je Tick zählt“); entschieden ist er nicht.
- **Zu K3: der Schirm mit 50 Hz.** In Europa gibt es Beamer, die nur 50 zeigen. Mit 60 Ticks fällt dort jedes sechste Bild weg, und eine Schwenkfahrt ruckelt leicht. `:rate :display` behebt es, und das steht in der `Venue`, wo man den Beamer ohnehin nennt.

## Was offen bleibt

- Der Kasten `hang` (oben).
- `Budget` und Qualität in Stufen (6.6 Punkt 11), Vorrang auf der GPU, Kopien auf mehreren Rechnern (`cluster`).
- Welche Uhr der Meister der Show-Zeit ist, wenn das Audiogerät etwas anders geht als der Rechner (NL). Bis dahin ist es die des Rechners.
- Der Kasten `offline`: `:exact` im Bildtakt.

## Nachtrag 1, 28.12.2026, 09:45 Uhr UTC: die Antworten, und was K3 mit A ändert

Johannes hat die drei Karten beantwortet. Kein Nachtrag stand im Dokument, als er wählte.

| Karte | seine Antwort | Uhrzeit (UTC) |
| --- | --- | --- |
| K1 Wie weit darf die Welt hinterherhinken, wenn der Rechner nicht mitkommt? | „A: Eine Zehntelsekunde“ | 27.12., 18:14:15 |
| K2 Wo geht die Show weiter, wenn der Rechner zwei Sekunden hing? | „A: Wo sie ohne den Hänger wäre“ | 28.12., 08:47:48 |
| K3 Wie oft rechnet `main`, wenn der Bildschirm 144 Bilder in der Sekunde zeigt? | „A: 144-mal, wie der Bildschirm“ | 28.12., 09:36:31 |

Bei K1 und K2 ändert sich am Dokument nichts. Bei K3 hat er sich gegen die Empfehlung entschieden. Es bleibt also bei E13: „Im Bildtakt ist ein Tick ein gezeigtes Bild“. Der Konflikt zwischen B1 und E13, kern 7 Nr. 3 und [[ISLAND-20]] fällt damit weg.

### Der Takt des Bildschirms, neu

Diese Sätze ersetzen B1, B2 und B5. B4 und B6 bleiben, wie sie sind.

**B1 (K3 A).** Mit Bildschirm rechnet `main` einen Tick für jedes Bild, das der Bildschirm des im Text ersten `Output` zeigt, an den `main` schreibt.

**B2.** Eine positive Zahl hinter `:rate` an diesem `Output` legt den Bildtakt fest: so viele Bilder in der Sekunde, auf jedem Bildschirm und auch ohne einen.

**B5.** Zeigt gerade kein Bildschirm ein Bild, rechnet eine Island im Bildtakt weiter, ohne `:rate` mit 60 Ticks in der Sekunde.

| Venue | Bildschirm | `main` rechnet |
| --- | --- | --- |
| `(Output wand :display 1)` | 144 Hz | 144-mal |
| `(Output wand :display 1)` | 59,94 Hz | 59,94-mal |
| `(Output wand :display 1)` | keiner, `run` | 60-mal ([[ISLAND-23]]) |
| `(Output wand :display 1 :rate 60)` | 144 Hz | 60-mal |
| `(Output wand :display 1 :rate 30)` | keiner, `run` | 30-mal |
| `(Output wand :display 1 :rate 0)` | | `E-GERAET-02` |
| `:rate` an einem anderen als dem ersten | | `E-GERAET-02` |
| keine `Venue` | 144 Hz | 144-mal |

- `:rate :display` gibt es nicht mehr; es wäre jetzt der Normalfall.
- **B3** gilt nur noch neben `:rate`: `:rate 60` auf einem Schirm mit 59,94 Hz heißt 59,94, auf einem mit 119,88 Hz jedes zweite Bild.
- B2 geht weiter als [[ISLAND-23]] („ohne Bildschirm mit festem Takt 60“). Ohne das rechnete `run` eine Show mit `:rate 30` anders als die Wand. Ein Punkt ohne Karte: Kein Programm eines Szenarios nennt `:rate` an einem `Output`.
- Die Ticks von `main` liegen mit Bildschirm nicht auf dem Raster, sondern bei der Zeit ihres Bildes; [[TIME-03]] meint dort diese Zeit. Bei 144 Hz liegt Tick k bei ⌊k·254.016.000.000/144⌋.

**D4.** Im Drehbuch heißt `;; @ k g :shows r`: Ab dem Tick k von `show` zeigt der Bildschirm des `Output` g r Bilder in der Sekunde; bei 0 zeigt er keines.

Ohne eine solche Zeile hat das Beispiel keinen Bildschirm, wie heute. Eine Aufnahme schreibt sie mit, sonst spielte sie einen Abend mit 144 Bildern nicht nach (D2). Mit `;; @ 0 wand :shows 144`:

| Programm | die ersten drei Ticks |
| --- | --- |
| `(seconds now)` | 0, 1/144, 2/144 |
| `(seconds tick-dt)` | 1/144, 1/144, 1/144 |
| `(let [n (+ (prev n 0) 1)] n)` | 1, 2, 3; nach einer Sekunde 144 |

### Was K3 mit A von den Programmen verlangt

Was mit einer festen Zahl je Tick verklingt, verklingt auf dem Laptop schneller als auf dem Beamer. Mit der Zeit gerechnet ist es überall gleich lang, und bei 60 Bildern kommt auf das Bit dasselbe heraus wie heute (nachgerechnet für 0.96, 0.9, 0.97 und 0.5):

```
spur (+ (* (prev spur (fill (rel 1.0) (rgb 0.0 0.0 0.0))) (pow 0.96 (* 60.0 (seconds tick-dt))))
        (draw-rings ringe :highlight mitte :phase phase))
```

Im selben Pull Request schreibe ich so um: SZ-06, `nachleuchten` in SZ-10 und die Rückkopplung in 29. SZ-09 rechnet acht Schritte einer Simulation je Bild; ihre `Venue` bekommt `:rate 60`, denn acht Schritte lassen sich nicht auf 2,4-mal so viele Bilder verteilen. Ein Punkt ohne Karte.

### K4 Soll `check` warnen, wenn etwas je Bild statt je Zeit verklingt?

Diese Karte kommt dazu, weil K3 mit A beantwortet ist. Unter B war der Hinweis überflüssig, darum steht er oben bei den Gegenpositionen. Unter A sagt sonst niemand etwas, wenn du am Laptop ein anderes Bild probst, als du zeigst. `nf-abschluss.md` rechnet schon damit: „Nachleuchten, Feedback und Schritte je Tick laufen bei geteilter Rate langsamer (`06`). […] `check` weist auf das andere hin.“ Und über Hinweise dieser Art hat Johannes bisher auf Karten entschieden ([[ADR-0171]], ADR-0180).

SZ-06, die Zeile mit der Spur, wie sie heute dasteht:

- **A: Ja (Empfehlung).** `check` gibt dort `W-HINWEIS-39` und nennt die Schreibweise mit der Zeit: `(pow 0.96 (* 60.0 (seconds tick-dt)))`.
- **B: Nein.** `check` sagt nichts. Den Unterschied siehst du erst, wenn das Bild auf einem anderen Schirm läuft.

**H1 (K4 A).** Geht in einer Island im Bildtakt ein `prev` in ein `*` neben einer Zahl des Textes über 0 und unter 1, und geht das Ergebnis in die Bindung ein, die dieses `prev` liest, gibt `check` dort den Hinweis `W-HINWEIS-39`, außer der Bildtakt steht mit `:rate` fest.

| Programm in `main` | unter A | unter B |
| --- | --- | --- |
| `(let [x (max a (* 0.9 (prev x 0.0)))] x)` | `W-HINWEIS-39` | nichts |
| `(let [x (max a (* (pow 0.9 (* 60.0 (seconds tick-dt))) (prev x 0.0)))] x)` | nichts | nichts |
| `(nachleuchten a 0.9)`, das `k` mit `(prev y 0.0)` malnimmt | `W-HINWEIS-39` am Aufruf | nichts |
| `(+ x (* 0.5 (prev x 0.0)))` außerhalb von `x`, ein Echo | nichts | nichts |
| das erste in einer Island mit `:tick 60` | nichts | nichts |
| das erste mit `(Output wand :display 1 :rate 60)` | nichts | nichts |

**Warum doch, gegen die Gegenposition oben.** Dort steht, der Hinweis träfe „fast jedes `prev` mit einem Faktor, auch wo es gewollt ist“. H1 ist enger: Es verlangt, dass der Wert in sich selbst zurückgeht und dabei kleiner wird, und genau das sieht auf jedem Schirm anders aus. Er träfe heute SZ-06, SZ-10 und 29, die ich ohnehin umschreibe, und ältere Programme des Korpus wie `projekt/szenen/sturm`.

**Der Preis.** Wer nur auf einem Schirm spielt, liest einen Hinweis, der ihm nichts nützt. Mit `:rate 60` in der `Venue` ist er weg.

**Berichtigung, 28.12.2026, 09:41 Uhr UTC.** Nachtrag 1 stand schon um 09:38 Uhr UTC im Dokument, nicht erst um 09:45; Karte K4 ging danach hinaus.
