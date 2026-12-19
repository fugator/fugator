# Quellen und Drehbuch: Fragen zum Entscheiden

Paket Quellen und Drehbuch, [Issue #258](https://github.com/fugator/fugator/issues/258). Stand vor der ersten Karte: 17.12.2026, geprüft an `main` bei c3e60c2, nach einer Durchsicht mit frischem Kontext überarbeitet. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Das Paket bringt, was die Leinwand `world` in SZ-16 von außen liest: die Striche des Stifts `huion`, das `Clear` aus Cue 3 und das Control `brush-color`. Mit dem Paket Bibliothek Teil 1 und dem Typ `Curve` aus dem Paket Zeichnen zusammen erreicht SZ-16 damit die Stufe J1: Aus einem Drehbuch rechnet das Modell die Liste `strokes` in jedem Tick.
2. Vier Karten: **K1** wie ein Programm ein Gerät liest (Ausgänge mit Namen wie bei einer Island, oder anders), **K2** was der Stift liefert (den ganzen Strich beim Abheben, Stücke beim Zeichnen oder Beginn, Fortsetzung und Ende), **K3** was `:slew 0.2` heißt (0,2 s für den ganzen Weg oder 0,2 je Sekunde), **K4** was ein `Trigger` ist (ein Event je Druck oder ein Wert, der einen Tick lang wahr ist). Bei allen vier empfehle ich A.
3. Alles andere entscheidet dein Merge: 6 Wurzeln und Konflikte (davon 4 mit Karte), 8 kleine Fragen, 3 Fragen an die Werkzeuge, 8 Folgerungen, 22 neue Sätze, 3 neue Codes. Die Ordnung im Tick (F3) bekommt keine Karte, weil man sie in SZ-16 nicht sieht; willst du eine, sag es.
4. Ein Messwert vorab: Das Modell braucht heute für 2000 Ticks einer Island mit 120 Hz fast zwei Minuten, und die Zeit wächst schneller als das Quadrat. Das Drehbuch von SZ-16 bis 2:30 hat 18 000 Ticks. Der Bau muss die Zustellung im Modell schneller machen (T3).

## Worum es geht

**Umfang.** Das Paket sagt, was ein Gerät und die Show an einen Port liefern, wo diese Events in der Ordnung des Ticks stehen, was die Deklaration eines Controls mit `:range`, `:slew` und `:owner` liefert, was ein `Trigger` und `fired?` sind und wie ein Beispiel ein Drehbuch schreibt. So steht es im Plan der Durchsicht (`plan-durchsicht-2026-12-15.md` 2.2 Punkt 2): „die Gruppe NG aus kern 10.3 und der Teil von NK, der `Send` in einem Cue betrifft“. Der Zuschnitt ist, was J1 von SZ-16 braucht (`docs/product/SZ-16.md`, Abschnitt „Stufen“). Der Bestand des alten Korpus nennt „Quellen und Controls“ in 48 von 56 Dateien (`korpus-bestand-2026-12-16.md`).

**Grenze zur Bibliothek Teil 1** (abgesprochen mit dem Thread dieses Pakets am 17.12.2026). Die Bibliothek bringt die Module der Bibliothek, `Vec2`, `Color`, `StrokeId`, `ShowTime`, `Option`, `now`, `seconds`, `tick-dt` und den Code von `merge`, `remove-where` und `rgb`. Dieses Paket bringt `PenEvent` mit seinen Fällen und die Records, die der Stift liefert (N4). `Curve` bringt das Paket Zeichnen (Nachricht des Threads der Bibliothek, 17.12.2026, 12:53 UTC: 15-strich-leben schreibt `Curve` ohne Punkttyp, SZ-16 `(Curve PenSample)`, und welche Schreibweise gilt, hängt daran, was das Zeichnen von einer Kurve liest); das Feld `curve` von `PenStroke` hat den Typ, den Zeichnen dafür festlegt. Wo ein Beispiel hier einen Wert der Bibliothek oder eine Kurve schreibt, steht dabei, woher seine Schreibweise kommt. Zeiten schreibt dieses Paket in Ticks, weil die Schreibweise von Zeit eine Karte der Bibliothek wird.

**Stand.** Auf `main` bei c3e60c2 hält das Modell am Kasten `sources` in [[61-ports]] an, wo ein Programm etwas liest, das keine Island des Programms ist: an Geräten, an einem Eingang ohne `:from`, an `(port show c)`, an `(control c)` ohne Deklaration und an einem Control ohne `:default`, solange niemand seinen Fader bewegt hat. Jede Angabe einer Deklaration `Control` außer `:default` hält am Kasten `library` ([[ADR-0056]], F6 Folge 3). Zu SZ-16 sagt `python model/spec.py run` 34 Halte, darunter `sources: dem Eintrag pen der Island world in Zeile 34`, `sources: dem Eintrag cmd der Island world in Zeile 35` und viermal `library: Angaben einer Deklaration Control`.

**So liest du es.** Nach ADR-0079 bekommt eine Karte nur, was man beim Schreiben oder auf der Bühne spürt, an einem Programm eines Szenarios oder des Korpus, oder was du verlangst. K1 spürt man beim Schreiben (der Korpus liest Geräte auf zwei Arten), K2 und K3 auf der Wand von SZ-16, K4 am Testbild von SZ-08. Zu jedem Satz stehen Beispiele mit ihrem Ergebnis; das Modell rechnet die meisten erst nach dem Bau, also habe ich sie von Hand aus den Sätzen gerechnet. „Hält an“ heißt: Das Modell bestimmt nichts.

**Zusagen.** [[ZS-10]] (Noch einmal gleich), [[ZS-19]] (Nie im selben Tick) und [[ZS-25]] (Einmal und nie verloren) gelten für die Nachrichten von Geräten und `show` wie für die von Islands: Ein Gerät liefert im Modell nur, was das Drehbuch schreibt, und das ist bei jeder Wiederholung dasselbe; seine Events werden zugestellt wie Nachrichten (P1). Die fünf Gesetze [[ZS-20]] bis [[ZS-24]] vergleichen Programme ohne Drehbuch und sehen dieses Paket nur dort, wo ein Control einen `:range` bekommt: Ein Wert, den `show` sendet, liegt dann im Bereich.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Art | Karte | warum |
| --- | --- | --- | --- |
| F1 Wie ein Programm ein Gerät liest | Wurzel | **K1** | beim Schreiben: der Korpus liest Geräte mit `:from` und mit `(level mic)`, und dieselbe Art von Gerät hat in zwei Programmen verschiedene Namen (ADR-0079 Satz 1) |
| F2 Was der Stift liefert | Wurzel | **K2** | auf der Wand von SZ-16 erscheint ein Strich erst nach dem Abheben, oder er wächst schon beim Zeichnen |
| F3 Die Ordnung im Tick | Wurzel; Konflikt mit [[ISLAND-25]] nur unter B | keine | in SZ-16 nur in den Daten zu sehen, nicht auf der Wand (Satz 4); eine Karte nur, wenn du sie verlangst (Satz 5) |
| F4 Was `:slew` heißt | Wurzel | **K3** | der Regler 1 in SZ-16 gleitet 0,2 s oder 5 s |
| F5 Das Drehbuch ist im Modell die ganze Außenwelt | Wurzel | keine | sagt, was das Modell rechnet, nicht was eine Show tut |
| F6 Was ein Trigger ist | Wurzel | **K4** | in SZ-08 schaltet jeder Druck das Testbild um, oder jeder zweite geht verloren |
| P1 bis P8 | kleine Fragen | keine | folgen entschiedenem Text oder einem Vorbild; kein Programm eines Szenarios oder des Korpus trennt ihre Antworten |
| T1 bis T3 | Fragen an die Werkzeuge | keine | sagen nichts über Fuga |
| Z1 bis Z8 | Folgerungen | keine | folgen aus entschiedenem Text und den Antworten |

## Was schon gilt

| Was gilt | Quelle | Regeln auf `main` |
| --- | --- | --- |
| Geräte sind Deklarationen; sie „gehören dem Host und sprechen mit Islands über Ports“ | `kern.md` 1.4 | keine |
| Fehlt einer Geräte-Deklaration eine Angabe, „die nur den Host betrifft (Adresse, Port, Pfad), ist das Gerät "nicht eingerichtet"“; „fehlt eine Angabe, die den Typ bestimmt, ist die Deklaration eine Baustelle“ | `kern.md` 1.4, Nachtrag vom 02.12.2026 | keine |
| Zustellung: „erster Tick des Empfängers nach der Sendezeit, der noch nicht gerechnet ist“; das Journal trägt dazu „Werte und Events von Geräten“ | `kern.md` 7 Nr. 6 mit Nachtrag | [[ISLAND-03]] (proposed) |
| Ein Tick liest seine Nachrichten nach der Island des Senders geordnet | ADR-0041 | [[ISLAND-08]] (proposed) |
| „Islands werden nach ihrem Namen geordnet, in der Folge seiner Zeichen.“ | ADR-0056 F4, deine Karte am 11.12. | [[ISLAND-25]] |
| `merge` ordnet Events jeder Herkunft in der Tick-Ordnung | ADR-0052 | [[EACH-33]] |
| Ein Eingang `(n Typ :from q)` liest den Ausgang `n` der Island `q`; ein Ausgang, den es nicht gibt, ist `E-PORT-03` | ADR-0056 | [[PORT-19]], [[PORT-18]] |
| „Ein Eingang braucht kein `:from`; er bekommt dann nur, was Aktionen der Show an ihn senden.“ | ADR-0056 F1 Folge 3 | [[PORT-01]], [[PORT-07]] |
| `E-PORT-02` gilt nicht für Ports von Deklarationen und Geräten; sie sind Quellen und liefern nach NE1 Punkt 2 immer einen Wert | ADR-0056 F5 | [[PORT-08]] |
| Controls rechnet die eingebaute Island `show` mit 120 Hz; lesen ist Port-Lesen; `(control c)` liest wie `(port show c)`; keine Glättung von selbst; `:default` vor der ersten Nachricht; ohne `:default` wie ein Wert-Port | E15, ADR-0056 F6 | [[PORT-24]] bis [[PORT-30]] |
| „Controls morphen nach ihren Regeln (Fade des Auslösers, Fader, Release, `:slew`; B2)“ | W9 Nr. 2 (`korpus/befunde.md`) | keine |
| „Cues tragen Aktionen: `:then [(Send world cmd (Clear))]` im Projekt leert die Leinwand“; „Aktionen werden nur durch ein Bedien-Event scharf“ | B2, Anlass und Regel 4 (`korpus/befunde.md`) | keine |
| „Eine Quelle liefert immer einen Wert, nämlich den letzten, sonst ihren Ersatz …, sonst den neutralen ihres Typs (… keine Events)“ | NE1 Punkt 2 (`ne-abschluss.md`) | [[PORT-08]] zitiert es |
| „NaN und Unendlich gibt es nur innerhalb eines Ticks; eine Quelle liefert sie nicht“ | `kern.md` 10.3, NE Schritt 2, fünfter Teil | Kasten `non-finite` |
| Trockenlauf mit zwei Antrieben; „Nach Drehbuch: Schritte mit Zeit oder Bedingung, die Bedienung und Eingänge liefern (Form an NM und NI).“ | NE 8.2 Punkt 3 (`ne-abschluss.md`, entschieden am 03.12.2026) | keine |
| Events direkt im Körper eines `every-when` zu lesen ist ein Fehler | `kern.md` 7 Nr. 9 | [[EVERY-09]] (`E-TAKT-01`) |
| Ein eigener Record, der wie ein Name der Bibliothek heißt, verdeckt ihn im Modul; zwei Records desselben Namens in zwei Modulen sind zwei Typen | ADR-0073 | [[MOD-30]], [[MOD-04]] |
| Der Auslöser in 21 ist ein `Trigger` | W6, `kern.md` 1.5 | keine |

## Wurzeln und Konflikte

### F1 Wie ein Programm ein Gerät liest (Wurzel, Karte K1)

**Warum es offen ist.** `kern.md` 1.4 sagt, dass Geräte mit Islands „über Ports“ sprechen, und NG fragt, „was eine Deklaration an ihren Ports liefert“. Wie ein Programm den Port eines Geräts nennt, sagt kein Text. Der Korpus liest Geräte auf zwei Arten:

- mit einem Eingang und `:from`: SZ-16 Zeile 34 `(pen (Events PenEvent) :from huion)`, abend-welt Zeile 15, 04-audio Zeile 14 `(mic (Block Float 512) :from line-in)`, SZ-02 Zeile 22, 18-klang Zeile 53, 33-schritte Zeile 14, 36-bedienung Zeile 17 bis 19;
- mit einem Operator der Bibliothek am Gerät: `(level mic)` in SZ-06-live-aendern-modul Zeile 20, SZ-10-konzerttour Zeile 9 und SZ-12-garten Zeile 63, jeweils mit `(AudioIn mic …)`.

Und dieselbe Art von Gerät hat in zwei Programmen verschiedene Namen am Eingang: `MidiIn` liefert in SZ-02 `noten`, in 18-klang `notes`; `Touch` in 33-schritte `touches`, in 36-bedienung `finger` und `unten`.

**Antworten.**

- **A (Empfehlung) Ein Gerät hat Ausgänge mit Namen wie eine Island.** `(n Typ :from g)` liest den Ausgang `n` des Geräts `g`, und `(port g n)` ebenso; [[PORT-18]] und [[PORT-19]] gelten für Geräte wie für Islands. Welche Ausgänge eine Art hat und welchen Typ, sagt die Art, auch mit einer Angabe, die den Typ bestimmt (`kern.md` 1.4). Dieses Paket nennt nur `Pen`: einen Ausgang `pen` vom Typ `(Events PenEvent)`. Die anderen Arten bringt das Paket Geräte.
- **B Den Namen wählt das Programm, der Typ wählt aus.** `(n Typ :from g)` liest, was `g` als `Typ` liefert; `n` ist frei. Welche Typen eine Art liefert, sagt die Art. `(port g n)` gibt es für ein Gerät nicht, weil `n` nichts nennt.
- **C Ein Operator der Bibliothek liest das Gerät,** etwa `(pen-events huion)` oder `(level mic)`. Ein Gerät hat dann für das Programm keine Ports.

**An den Programmen.**

| Programm | A | B | C |
| --- | --- | --- | --- |
| SZ-16 Zeile 34 `(pen (Events PenEvent) :from huion)` | läuft | läuft | wird `(pen-events huion)` |
| SZ-02 `noten`, 18-klang `notes` (beide `MidiIn`) | sobald das Paket Geräte den Ausgang von `MidiIn` benennt, hat eines `E-PORT-03` und bekommt den Namen der Art | beide laufen | beide werden neu geschrieben |
| SZ-06, SZ-10, SZ-12 `(level mic)` | werden neu geschrieben: ein Eingang `:from mic` und `level` auf seinem Wert | ebenso | laufen |
| 16 entschiedene Beispiele mit `(port stift pen)` oder `(port midi noten)` (P7) | lesen, wie sie geschrieben sind, sobald das Programm das Gerät deklariert | `port` an einem Gerät gibt es nicht | ebenso |

Dass `Note` und `NoteEvent` in SZ-02 und 18-klang verschieden heißen, ist unter jeder Antwort eine Frage der Bibliothek. Was jede Antwort an diesen Programmen ändert, bringt das Paket Geräte; dieses Paket legt fest, wie es zu lesen ist.

**Grund für A.** Eine Regel für Islands und Geräte: [[PORT-18]], [[PORT-19]] und die Ordnung von [[ISLAND-08]] gelten ohne Ausnahme, und `(port g n)` liest ein Gerät wie eine Island. So lesen die 16 entschiedenen Beispiele (P7) und der Text von [[PORT-18]] („Er kann ein Gerät oder eine Deklaration nennen“). SZ-16 läuft, wie es dasteht. Der Preis: Die Namen der Ausgänge legt die Art fest, und Programme, die anders benennen, passen den Namen an. B passt zu den meisten Eingängen des Korpus, wie sie geschrieben sind, liest Geräte aber anders als Islands und verliert `(port g n)`. C passt zu den drei Szenarien mit `(level mic)`, aber nicht zu „über Ports“ in `kern.md` 1.4 und nicht zu SZ-16.

**Beispiele unter A** (die Kurve schreibt das Paket Zeichnen; hier `(curve)`, eine leere):

```fuga
(use core input)
(Pen stift)
(defisland welt :tick 120
  :in [(pen (Events PenEvent) :from stift)]
  (let [z (+ (prev z 0) (count pen))] z))
;; @ 2 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve) :width 2.0))
```

`welt` gibt in den Ticks 0 bis 4: 0, 0, 0, 1, 1. Der Strich kommt zur Zeit 2/120 s; der erste Tick danach, der noch nicht gerechnet ist, ist Tick 3 ([[ISLAND-03]], P1). Unter B ebenso; unter C ist Zeile 4 ein Eingang ohne Quelle, und das Programm liest `(pen-events stift)`.

```fuga
(use core input)
(Pen stift)
(defisland welt :tick 120
  :in [(tinte (Events PenEvent) :from stift)]
  1)
```

Unter A `E-PORT-03` in Zeile 4: `stift` hat keinen Ausgang `tinte`. Unter B gültig.

**Folgen.** Die Angaben einer Deklaration `Pen` (`:api`, `:filter`, `:fit` in SZ-16) wertet der Host aus; was der Stift liefert, ist schon gefiltert und angepasst. Für `Pen` bestimmt keine Angabe den Typ (N3); das Modell liest von `(Pen name angaben…)` den Namen und die Art und hält an den Angaben am Kasten `sources` an (P8). Ein Programm, das nur den Ausgang liest, braucht sie nicht (T2).

### F2 Was der Stift liefert (Wurzel, Karte K2)

**Warum es offen ist.** SZ-16 liest `(Committed s)` mit `s.id`, `s.curve` und `s.width`; die Bibliothek hat `PenEvent` noch nicht. Der Blueprint sagt zur Stiftschicht: „Der Device-Actor filtert (`one-euro`) und reduziert mit `fit-curve` (Commit und Tail) zu Kurven, bevor etwas verteilt wird.“ Und: „Die Welt-Island bekommt die committeten Kurven über das Journal und rendert den fertigen Strich auf ihrem Desktop; das Overlay wird dabei abgelöst.“ „Commit und Tail“ und „die committeten Kurven“ lesen sich wie Stücke, die schon beim Zeichnen fest werden, während das Ende noch wackelt; „den fertigen Strich“ und die Seite SZ-16 wie ein ganzer Strich: „jeder abgesetzte Strich wird eine Kurve und kommt auf die Leinwand. Ein Strich wächst nach dem Absetzen in 0,4 Sekunden auf seine volle Länge.“ Und 15-strich-leben, im Korpus in heutigem Fuga, erwartet Beginn, Fortsetzung und Ende eines Strichs (Zeile 19 bis 22 und 63 bis 67).

**Die Typen unter A und B**, im Modul `input` der Bibliothek (wo und wie die Bibliothek sie schreibt, sagt Bibliothek Teil 1; den Typ von `curve` legt das Paket Zeichnen fest, hier steht er, wie SZ-16 ihn schreibt; Satz N4):

```fuga
(defrecord PenSample (pos Vec2) (pressure Float) (tilt Vec2))
(defrecord PenStroke (id StrokeId) (curve (Curve PenSample)) (width Float))
(defenum PenEvent (Committed (stroke PenStroke)))
```

**Antworten.**

- **A (Empfehlung) Der ganze Strich beim Abheben.** Für jeden Strich liefert `Pen` ein Event `(Committed s)`, wenn der Stift sich hebt, und `s` trägt den ganzen Strich als eine Kurve.
- **B Stücke beim Zeichnen.** Während der Stift zeichnet, liefert `Pen` jedes fest gewordene Stück als `(Committed s)`, alle Stücke eines Strichs mit derselben `StrokeId`.
- **C Beginn, Fortsetzung und Ende.** `PenEvent` hat die Fälle von 15-strich-leben, `(Began id width color)`, `(Extended id points)` und `(Ended id)`, und das Programm baut die Kurve selbst.

**Am Programm der Bühne.** In SZ-16 setzt Julia bei 0:10 einen Strich ab; sie zeichnet ihn von 9,5 s bis 10,0 s. Die Wand hat kein Overlay des Stifts (Zeile 64), nur Julias Display (Zeile 65).

| | Drehbuch | `strokes` von `world` | auf der Wand |
| --- | --- | --- | --- |
| A | eine Zeile bei Tick 1200 (10,0 s) | ab Tick 1201 ein Strich | nichts, solange sie zeichnet; dann wächst der Strich in 0,4 s auf volle Länge |
| B | je ein Stück bei Tick 1152, 1164, 1176, 1188 und 1200 | ab Tick 1153 ein Eintrag, am Ende fünf mit derselben `StrokeId` | der Strich folgt dem Stift in fünf Stücken, jedes wächst für sich in 0,4 s |
| C | Beginn bei Tick 1140, Fortsetzungen, Ende bei Tick 1200 | SZ-16 hat `E-MUSTER-02` in Zeile 45: `PenEvent` hat keinen Fall `Committed` ([[MATCH-04]]) | nichts; SZ-16 muss den Strich selbst bauen wie 15-strich-leben |

Von Hand aus Zeile 45 bis 47 von SZ-16: Jedes `(Committed s)` hängt ein `Stroke` mit eigenem `:born now` an. Unter B löscht `(Erase id)` alle Stücke eines Strichs, weil `remove-where` nach `id` sucht; `draw-strokes` lässt jedes Stück von seinem `born` an wachsen.

**Grund für A.** Die Seite SZ-16 beschreibt A („jeder abgesetzte Strich wird eine Kurve“), und der Blueprint lässt die Welt „den fertigen Strich“ rendern; den Strich, der noch entsteht, zeigt das Overlay. Unter B müsste SZ-16 die Stücke eines Strichs selbst zusammenfügen, damit er als einer wächst. Unter C rechnet jedes Programm die Kurve selbst, die der Blueprint im Device-Actor rechnet, „bevor etwas verteilt wird“.

**Folgen unter jeder Antwort.** SZ-16 definiert in Zeile 11 ein eigenes `PenSample`. Nach [[MOD-30]] verdeckt es das der Bibliothek in seinem Modul, und nach [[MOD-04]] sind beide verschiedene Typen: `(Stroke … :curve s.curve …)` in Zeile 46 wird ein Fehler des Typs, weil `s.curve` eine Kurve aus `PenSample` der Bibliothek ist. Der Bau streicht Zeile 11 in der Datei von SZ-16 (Z3). 15-strich-leben hat ein eigenes `PenEvent` und bleibt, wie es ist (Z4).

### F3 Die Ordnung im Tick (Wurzel, keine Karte)

**Warum es offen ist.** [[ISLAND-08]] ordnet die Nachrichten eines Ticks nach der Island des Senders, [[ISLAND-25]] die Islands nach ihrem Namen. `show` ist eine Island ([[PORT-24]]) und steht deshalb schon unter ihrem Namen. Ein Gerät ist keine Island; wo seine Events stehen, sagt kein Text (Plan 3.3: „Wo Events eines Geräts und Aktionen der Show in der Ordnung des Ticks stehen, sagt kein Text“). Der Plan der Durchsicht schlug dazu eine Karte vor, die deine Antwort vom 11.12. wieder öffnet. Nach ADR-0079 bekommt der Punkt keine, weil SZ-16 den Unterschied nicht zeigt (unten); verlangst du sie, kommt sie (Satz 5).

**Antworten.**

- **A (Empfehlung) Der Name, wie entschieden.** [[ISLAND-25]] bleibt. Geräte stehen in derselben Folge wie Islands, nach ihrem Namen: Islands, Geräte und `show` bilden eine Folge. [[MOD-15]] verbietet ein Gerät und eine Island desselben Namens, also ist die Folge eindeutig.
- **B Die Stelle der Definition.** Sender stehen in der Folge, in der das Programm sie definiert; `show` steht vor allen, weil es nirgends definiert ist. Das ersetzt [[ISLAND-25]] und braucht eine Regel für die Folge über Module hinweg. Wer eine Island umbenennt, ändert nichts; wer eine Definition verschiebt, ändert die Folge.
- **C Eine feste Kennung, die einen Swap übersteht** (Antwort 3 der Karte vom 11.12., wie [[NR-16]] sie verlangte). Wer umbenennt oder verschiebt, ändert nichts. ADR-0056 sagt dazu: „Kein Swap ändert die Folge, wie [[ADR-0041]] es verlangt; wer nachrechnet, braucht dafür das Journal.“ Im Modell gäbe es die Kennungen nur, wenn das Drehbuch sie schreibt; jedes Beispiel mit zwei Sendern bräuchte eine Zeile dafür.

**Am Programm der Bühne.** In SZ-16 schickt Cue 3 nach seiner Blende, bei 2:20, `Clear` an `world`. Hebt Julia den Stift genau in diesem Tick (Tick 16800), kommen beide Events in Tick 16801 von `world` an. `world` fügt sie mit `merge` zusammen ([[EACH-33]]), dann geht `fold` der Reihe nach durch.

| | Folge in Tick 16801 | `strokes` danach |
| --- | --- | --- |
| A | `huion` vor `show`: der Strich, dann `Clear` | leer |
| A, das Gerät heißt `tablett` | `show` vor `tablett`: `Clear`, dann der Strich | ein Strich |
| B | `show` zuerst: `Clear`, dann der Strich | ein Strich |
| C | wie die Kennungen im Drehbuch stehen | leer oder ein Strich |

Von Hand aus ISLAND-08, ISLAND-25 und EACH-33. **Zu sehen ist der Unterschied in SZ-16 nicht:** Nach Cue 3 steht `dissolve` auf 1, und jeder Strich ist durchsichtig, bis ein Cue es zurücknimmt; die Cue-Liste hat danach keinen (Seite SZ-16, Zeile 2:30). Er steht nur in der Liste `strokes`.

**Grund für A.** Unter A gilt eine Regel für alle Sender, und deine Antwort vom 11.12. bleibt. Die Kosten kennst du aus [[NR-46]]: Wer umbenennt, ändert die Folge. B tauscht sie gegen andere Kosten (wer verschiebt, ändert sie) und braucht eine neue Entscheidung über [[ISLAND-25]]; C hat keine solchen Kosten, legt aber eine Kennung ins Journal, die kein Programm sieht, und jedes Beispiel müsste sie schreiben.

**Folgen unter A.** Satz N7. Unter B ersetzt die Entscheidung dieses Pakets [[ISLAND-25]], und N7 lautet: „Sender stehen in der Folge ihrer Definition im Programm; `show` steht vor allen.“

### F4 Was `:slew` heißt (Wurzel, Karte K3)

**Warum es offen ist.** W9 Nr. 2 nennt `:slew` unter den Regeln, nach denen Controls morphen, ohne zu sagen, was die Zahl ist. v0.2 sagt nur „`:limit` und `:slew` filtern am Ende, hinter allem“, die Recherche zur Showsteuerung nennt `:slew` „maximale Änderungsrate“ und schreibt `:slew 6dB/s`. SZ-16 schreibt `(Control wobble :default 0.0 :range [0 1] :slew 0.2)`, und die Seite sagt bei 0:30: „MIDI-Regler 1 nach oben | die Striche zittern, gleitend über 0,2 s“.

**Antworten.** Unter beiden rückt der Wert, den `show` sendet, in jedem Tick von `show` um einen Schritt auf den Wert des Faders zu und erreicht ihn genau (N15, N16); sie unterscheiden sich im Schritt (N14). `r` ist der Takt von `show` in Hz, im Modell 120 ([[PORT-27]]).

- **A (Empfehlung) Der ganze Bereich in `t` Sekunden.** Der Schritt ist `(/ (- hi lo) (* t r))` mit den Grenzen `lo` und `hi` des `:range`. Ohne `:range` ist `:slew` ein Fehler (`E-QUELLE-02`).
- **B `t` je Sekunde.** Der Schritt ist `(/ t r)`. `:slew` braucht keinen `:range`.

**Am Programm der Bühne.** Bei 0:30 schiebt der Regler `wobble` von 0 auf 1; `main` lässt die Striche damit zittern (Zeile 59).

| | Schritt je Tick von `show` | `wobble` erreicht 1 |
| --- | --- | --- |
| A | `(/ (- 1.0 0.0) (* 0.2 120.0))` = 0.0416666679084301 | nach 24 Ticks, 0,2 s |
| B | `(/ 0.2 120.0)` = 0.0016666667070239782 | nach 601 Ticks, gut 5 s |

**Beispiel**, mit dem Drehbuch aus T1:

```fuga
(Control wackeln :default 0.0 :range [0 1] :slew 0.2)
(defisland licht :tick 120 (control wackeln))
;; @ 1 wackeln 1.0
```

Unter A gibt `licht` in Tick 0 und 1 den Wert 0.0, in Tick 2 0.0416666679084301, in Tick 3 0.0833333358168602, in Tick 24 0.9583334922790527 und ab Tick 25 1.0. Unter B in Tick 0 und 1 den Wert 0.0, in Tick 2 0.0016666667070239782, in Tick 3 0.0033333334140479565, in Tick 601 0.9999991059303284 und ab Tick 602 1.0. Gerechnet mit `float32` aus numpy, Schritt für Schritt nach N14 bis N16: `show` sendet in ihrem Tick 0 den `:default`, ab Tick 1 rückt sie vor; `licht` liest den Wert eines Ticks `k` von `show` in ihrem Tick `k + 1` ([[ISLAND-03]]).

**Grund für A.** Die Seite SZ-16 sagt 0,2 s, und so liest sich die Zahl neben `:range [0 1]`. W9 Nr. 3 rechnet das Gewicht von `xfade :time t` ebenso: „jedes Gewicht läuft mit 1/t auf 1“. Die Schreibweise `6dB/s` aus der Recherche trägt eine Einheit, die Fuga nicht hat.

**Abhängigkeit.** Ob `0.2` eine Zahl bleibt oder `(seconds 0.2)` heißen muss, entscheidet die Karte der Bibliothek zur Zeit. An der Bedeutung von A oder B ändert das nichts.

**Nicht auf der Karte.** Eine dritte Lesart, „jede Änderung dauert `t` Sekunden, gleich wie groß“, gibt in SZ-16 dasselbe wie A, weil der Regler den ganzen Weg geht; sie trennt sich von A erst bei einem halben Weg. Ich empfehle A; dein Merge entscheidet es. Glätten mit einer Zeitkonstante schließt [[PORT-28]] nicht aus, weil `:slew` geschrieben ist, aber keine Quelle liest `:slew` so.

### F5 Das Drehbuch ist im Modell die ganze Außenwelt (Wurzel)

**Warum es offen ist.** J1 verlangt, dass das Modell `strokes` „aus dem Drehbuch“ rechnet. Was außerhalb der Islands geschieht, kennt das Modell nicht: Geräte, das Pult, Cues, Presets und Bindings. NE 8.2 Punkt 3 hat den Trockenlauf entschieden: „Nach Drehbuch: Schritte mit Zeit oder Bedingung, die Bedienung und Eingänge liefern (Form an NM und NI).“

**Antworten.**

- **A (Empfehlung) Das Drehbuch eines Beispiels ist eine Aufzeichnung von Hand.** Im Modell geschieht außerhalb der Islands nur, was das Drehbuch eines Beispiels schreibt: was ein Gerät liefert, wohin ein Fader geht, was `show` mit `Send` schickt, wann ein Trigger auslöst. Was es nicht schreibt, geschieht nicht. `show` rechnet ihre Controls aus den Fadern des Drehbuchs, ihrem `:default`, `:range` und `:slew`. Cues, Presets und Bindings rechnet das Modell nicht; nach B2 Regel 4 werden ihre Aktionen „nur durch ein Bedien-Event scharf“, und ein `Go` kennt das Modell nicht. Ein solches Drehbuch ist enger als das von NE 8.2: Es hat nur Schritte mit Zeit, keine mit Bedingung, keine Bedienung, und es schreibt selbst, was ein Cue tut, als `Send` und als Fader. Seine Schreibweise ist ein Werkzeug (T1) und sagt nichts über die Form des Drehbuchs in Fuga (NM, NI).
- **B Erst das Drehbuch in Fuga.** J1 wartet, bis NM und NI die Form des Drehbuchs als Fuga entschieden haben.

**Grund für A.** So rechnet ein Replay nach `kern.md` 7 Nr. 6: Das Journal trägt „Werte und Events von Geräten“, und das Programm rechnet daraus. ADR-0053 Satz 5 nennt den „Eingang, der aufgezeichnet wird“. Unter B gibt es J1 erst nach einem Paket, das noch niemand geplant hat.

**Folgen.** Eine Blende über 8 s, wie Cue 2 sie macht, schreibt ein Drehbuch nicht Tick für Tick; das bringt die Show-Engine. Für J1 braucht es sie nicht, weil `world` nur `brush-color` liest, und das bewegt in SZ-16 nichts. Für J2 liest `main` `wobble`, `hue` und `dissolve`; dann braucht es die Show-Engine oder ein Drehbuch mit vielen Zeilen.

### F6 Was ein Trigger ist (Wurzel, Karte K4)

**Warum es offen ist.** `kern.md` 1.5 und 10.1 F6 sagen nur, dass der Auslöser ein `Trigger` ist. Sechs Szenarien lesen einen mit `fired?` (SZ-01, SZ-03, SZ-04, SZ-08, SZ-09, SZ-12). Zwei Lesarten stehen im Korpus: Befund N35.2, „Ausloeser ist kein Control mit Wert, sondern ein Ereignis“ (ein Befund, nicht entschieden), und der Kommentar in SZ-01-cues-und-takt-modul Zeile 12, „Taste am Pult: einen Tick lang wahr“.

**Antworten.**

- **A (Empfehlung) Ein Event je Auslösung.** Ein Trigger ist ein Ausgang von `show` vom Typ `(Events Unit)`, der in jedem Tick von `show` ein Event trägt, so oft er in ihm auslöst. `(fired? t)` ist in einem Tick wahr, wenn ihm mindestens ein Event von `t` zugestellt ist. `fired?` liest Events, also gilt [[EVERY-09]].
- **B Ein Wert, der einen Tick von `show` lang wahr ist.** Ein Trigger ist ein `Bool` aus `show`, wahr im Tick, in dem er auslöst, sonst falsch; `(fired? t)` liest ihn wie ein Control, mit `:latest` ([[PORT-25]]).

**Am Programm der Bühne.** SZ-08 Zeile 40 schaltet das Testbild in `main` um, die im Takt der Anzeige rechnet, 60 Hz: `zeigt (let [z (if (fired? testbild) (not (prev z false)) (prev z false))] z)`. Gekürzt:

```fuga
(Trigger testbild)
(let [z (if (fired? testbild) (not (prev z false)) (prev z false))] z)
;; @ 3 testbild
;; @ 6 testbild
```

| | `main` in den Ticks 0 bis 5 | auf der Wand |
| --- | --- | --- |
| A | false, false, true, true, false, false | der erste Druck zeigt das Testbild, der zweite nimmt es weg |
| B | false, false, true, true, true, true | der zweite Druck geht verloren; das Testbild bleibt |

Von Hand aus [[ISLAND-03]] und [[PORT-04]]: Ein Event aus Tick `k` von `show` kommt in Tick `k / 2 + 1` von `main` an, abgerundet; aus Tick 3 und 6 also in Tick 2 und 4. Unter B liest `main` mit `:latest` in ihrem Tick `m` den Wert aus Tick `2m − 1` von `show`, also nur die ungeraden; der Druck in Tick 6 ist in Tick 7 schon wieder falsch. Eine Island mit 120 Hz sieht unter beiden Antworten jeden Druck.

**Grund für A.** Unter B hängt es am Takt des Lesers, ob ein Druck ankommt; unter A kommt jeder an ([[ZS-25]], Einmal und nie verloren). Befund N35.2 und 35-speichern lesen den Trigger so ([[EFFECT-04]]).

**Folgen unter A.** Sätze N19 bis N21 und P6. Unter B: „Ein Trigger ist ein `Bool` aus `show`, wahr in dem Tick von `show`, in dem er auslöst“; `fired?` liest wie `control`, und [[EVERY-09]] gilt für `fired?` nicht.

**Beispiele unter A.**

```fuga
(Trigger leeren)
(defisland w :tick 120 (if (fired? leeren) 1 0))
;; @ 1 leeren
;; @ 1 leeren
```

`w` gibt in den Ticks 0 bis 3: 0, 0, 1, 0. Gelesen in `main` mit 60 Hz: 0, 1, 0.

```fuga
(Trigger leeren)
(defisland w :tick 120 (count (port show leeren)))
;; @ 1 leeren
;; @ 1 leeren
```

`w` gibt in den Ticks 0 bis 3: 0, 0, 2, 0. Zweimal ausgelöst, zwei Events (N19).

```fuga
(Trigger leeren)
(every-when true (fired? leeren))
```

`E-TAKT-01` in Zeile 2 ([[EVERY-09]]).

```fuga
(Control hell :default 0.5)
(fired? hell)
```

`E-QUELLE-03` in Zeile 2: `hell` ist kein Trigger (N21).

## Kleine Fragen

Keine bekommt eine Karte; jede nennt ihr Vorbild. Kein Programm eines Szenarios oder des Korpus trennt ihre Antworten.

**P1 Wann ein Event eines Geräts ankommt.** Empfehlung: Ein Event oder Wert eines Geräts trägt die Zeit, zu der das Gerät es liefert, und wird zugestellt wie eine Nachricht: an den ersten Tick des Empfängers nach dieser Zeit, der noch nicht gerechnet ist. Vorbild: [[ISLAND-03]] und `kern.md` 7 Nr. 6, dessen Nachtrag „Werte und Events von Geräten“ mit der Zustellung ins Journal schreibt. Satz N6. Beispiel: das erste unter F1.

**P2 Ein Eingang ohne `:from`.** Empfehlung: Er liest, was die Show mit `Send` an ihn schickt, und ihr Sender ist `show`. Vorbild: ADR-0056 F1 Folge 3 („er bekommt dann nur, was Aktionen der Show an ihn senden“, [[PORT-07]]) und B2, „`:then [(Send world cmd (Clear))]` im Projekt leert die Leinwand“; SZ-16 schreibt dazu `(cmd (Events CanvasCmd))` ohne `:from`. Neu ist nur, wo diese Events in der Ordnung stehen: unter `show`. Ein `Send` an einen Eingang mit `:from` prüft das Paket der Show-Engine, das Cues prüft. Satz N8.

```fuga
(defenum Befehl (Leeren))
(defisland welt :tick 120
  :in [(cmd (Events Befehl))]
  (let [z (+ (prev z 0) (count cmd))] z))
;; @ 1 welt cmd (Leeren)
;; @ 1 welt cmd (Leeren)
```

`welt` gibt in den Ticks 0 bis 3: 0, 0, 2, 2. Ohne Drehbuch kommt nichts an, und ein Wert-Eingang liest sein `:init` ([[PORT-06]]).

**P3 Ein Control ohne `:default`.** Empfehlung: `show` sendet für ein solches Control nichts, bis sein Fader einen Wert hat. Vorbild: [[PORT-30]] sagt, was der Leser vor der ersten Nachricht liest, nämlich sein `:init`; F5 A sagt, dass ohne Zeile im Drehbuch nichts geschieht. Dass eine Quelle nach NE1 Punkt 2 „immer einen Wert“ liefert ([[PORT-08]]), sonst „den neutralen ihres Typs“, greift hier nicht: Gelesen wird aus der Island `show` ([[PORT-26]]), nicht aus der Deklaration, und ein Control ohne `:default` hat keinen eigenen Typ, dessen neutralen Wert `show` senden könnte; den Ersatz gibt das `:init` am Leser. Kein Programm eines Szenarios oder des Korpus hat ein Control ohne `:default`. Satz N9.

```fuga
(Control c)
(defisland licht :tick 120 (control c :init 0.25))
;; @ 2 c 0.5
```

`licht` gibt in den Ticks 0 bis 3: 0.25, 0.25, 0.25, 0.5. Ohne `:init` am Leser bleibt es `E-PORT-02` ([[PORT-30]]).

**P4 `:range [lo hi]`.** Empfehlung: Die Grenzen haben den Typ des `:default`; `show` sendet nie einen Wert unter `lo` oder über `hi`, und steht der Fader darunter oder darüber, gilt die Grenze als sein Wert. Liegt `:default` außerhalb oder ist `lo` größer als `hi`, meldet der Prüfer `E-QUELLE-01`. Den `:default` und die Grenzen rechnet der Prüfer dazu, wie das Modell einen `:default` rechnet, der nur rechnet ([[61-ports]]); liest einer, hat er Zustand oder wirkt er, hält das Modell an [[NR-73]] an. Vorbild: `ne-abschluss.md` 6.2, Teil A: „Dagegen stehen: an der Quelle ein gültiger Bereich (an NJ: `:range` gibt es an `Control`)“, und NG: „Eine Quelle liefert einen gültigen Wert … in ihrer deklarierten Größe“. Im Korpus liegt kein `:default` außerhalb seines Bereichs. Sätze N10 bis N13.

Was dieses Paket nicht sagt, hält am Kasten `library` an wie heute: ein `:range` an einem Control ohne `:default`, und ein `:range`, dessen Grenzen keine Zahlen sind; im Korpus sind das nur die Zeitcodes in SZ-11-timeline-mit-spuren Zeile 11, deren Typ die Bibliothek bringt.

```fuga
(Control hell :default 0.5 :range [0 1])
(defisland licht :tick 120 (control hell))
;; @ 1 hell 1.5
```

`licht` gibt in den Ticks 0 bis 3: 0.5, 0.5, 1.0, 1.0. Nach [[NUM-08]] sind `0` und `1` hier `Float`. Mit `;; @ 1 hell -0.5` statt der letzten Zeile: 0.5, 0.5, 0.0, 0.0.

```fuga
(Control hell :default 1.5 :range [0 1])
```

`E-QUELLE-01` in Zeile 1. Ebenso `(Control hell :default 0.5 :range [1 0])` und `(Control hell :default (* 2.0 0.75) :range [0 1])`. `(Control hell :default 0.5 :range ["a" 1])` ist `E-TYP-09`.

**P5 `:owner`.** Empfehlung: `:owner` ändert nichts an dem, was ein Programm rechnet; wer das Control bewegen darf, sagt NK. Hinter `:owner` steht ein Schlüsselwort; eine andere Form, etwa der Name `betreiber` im alten 12-kunde, hält am Kasten `library` an wie heute. Vorbild: [[PORT-24]] (die Show-Engine rechnet Controls; wer sie bedient, gehört ihr). Satz N18.

```fuga
(Control farbe :default 0.5 :owner :painter)
(control farbe)
```

Werte 0.5, 0.5, 0.5, wie ohne `:owner`.

**P6 Ein Eingang mit `:from` an einem Trigger.** Empfehlung: `(n (Events Unit) :from t)` mit einem Trigger `t` liest seine Events, so wie `(t (Events Unit) :from show)` (Z1). Vorbild: [[EFFECT-04]] beschreibt so die Island `archiv` in 35-speichern, die „die Auslösungen des `Trigger` `sichern` als `(Events Unit)`“ liest. Ein Trigger hat genau einen Ausgang; `:from t` sagt, woher. Unter K4 B liest der Eingang ein `Bool`. Satz N22.

```fuga
(Trigger sichern)
(defisland archiv :tick 120
  :in [(jetzt (Events Unit) :from sichern)]
  (count jetzt))
;; @ 1 sichern
```

`archiv` gibt in den Ticks 0 bis 3: 0, 0, 1, 0. Das Beispiel von [[EFFECT-04]] hält weiter am Kasten `library` an (`use`, `WriteFile`).

**P7 Was am Kasten `sources` bleibt.** Empfehlung: Der Kasten bleibt für das Paket Geräte: andere Arten von Geräten als `Pen`, ein Name hinter `:from` oder `port`, den das Programm nicht deklariert, eine Deklaration, die weder Gerät noch Trigger ist, als Quelle, `:to`, `:on` und ein `send` an eine Deklaration. Grund: Ein Fehler für eine Quelle, die es nicht gibt, wie [[PORT-15]] ihn für Ziele hat, läge nahe; aber 16 entschiedene Beispiele lesen mit `(port stift pen)` oder `(port midi noten)` eine Quelle von außen, die sie nicht deklarieren, und hätten dann einen Fehler (unter anderem [[EACH-03]], [[EACH-30]] bis [[EACH-39]], [[COLL-21]], [[PORT-08]], [[PORT-18]], [[PORT-19]]). Das entscheidet besser das Paket Geräte, das ihnen Geräte geben kann. Nimmt PR 245 [[EACH-30]] heraus, sind es 15.

**P8 Die Angaben einer Geräte-Deklaration.** Empfehlung: Das Modell liest von `(Pen name angaben…)` den Namen und die Art; jede Angabe hält am Kasten `sources` an. Vorbild: `kern.md` 1.4, Nachtrag: eine Angabe, „die nur den Host betrifft“; was `:filter` und `:fit` tun, ist geschehen, bevor das Event geliefert wird. Eine Angabe, die den Typ bestimmt, hat `Pen` nicht (N3).

## Fragen an die Werkzeuge

Sie sagen nichts über Fuga; sie legen fest, wie das Modell zeigt, was die Regeln sagen. Sie werden die Entscheidung ADR-0091 (Bereich Werkzeuge). Keine bekommt eine Karte.

**T1 Wie ein Beispiel ein Drehbuch schreibt.** Empfehlung: als Kommentarzeilen im Text des Programms, in einem ` ```fuga `-Block, im Text eines ` ```pycon `-Beispiels und in einer Datei des Korpus. Eine Zeile beginnt mit `;; @ k`; `k` zählt die Ticks von `show`, also Schritte von 1/120 s ab 0 ([[PORT-27]]), und wächst von Zeile zu Zeile oder bleibt gleich. Was danach steht, sagt das erste Wort:

| Zeile | heißt |
| --- | --- |
| `;; @ k g n v` | das Gerät `g` liefert `v` an seinem Ausgang `n` (unter K1 B ohne `n`) |
| `;; @ k i p v` | `show` schickt `v` an den Eingang `p` der Island `i` (ohne `:from`) |
| `;; @ k c v` | der Fader des Controls `c` steht ab Tick `k` auf `v` |
| `;; @ k t` | der Trigger `t` löst in Tick `k` aus |

`v` ist ein Ausdruck in Fuga, umgebungsfrei wie ein `:init` ([[PORT-22]]), mit den Definitionen des Programms. Zeilen mit demselben `k` gelten in der Folge, in der sie stehen. Ein Wort, das kein Gerät, keine Island, kein Control und kein Trigger des Programms ist, ein Wert, der nicht endlich ist, ein `k`, das kleiner ist als das vorige, und eine Zeile in einem Block mit Trennzeilen nach ADR-0076 (PR 211) lehnt das Werkzeug ab; `check` meldet dann `CRASH`. Der Selbsttest baut dazu den Fehler `;; @ 1 nirgends 1.0`. Die Fader-Zeile sagt dasselbe wie `faders=` an `island_values`, das bleibt. Grund: So steht das Drehbuch neben dem Programm, das es treibt; `risk` sieht es, weil es im Text des Programms steht ([[ADR-0033]]); und es geht wie die Trennzeilen von ADR-0076 (PR 211) in einem Kommentar, ohne dass Fuga sich ändert.

**T2 Der Treiber des Korpus urteilt je Island.** Empfehlung: Hat eine Datei des Korpus ein Drehbuch, meldet der Treiber für jede Island, ob sie bestimmt ist. Eine Island ist bestimmt, wenn der Prüfer im Programm keinen Fehler findet und weder ihr Lauf noch der Prüfer an etwas anhält, das sie rechnet oder liest: ihr Körper und Kopf, die Operatoren, die sie aufruft, die Typen darin, der `:default` der Controls, die sie liest, und die Islands, deren Ausgänge sie liest. Nicht zählen die Angaben eines Geräts, die nur den Host betreffen (für `Pen` alle, P8), die Einträge `Output` einer `Venue` und `Presets`, `Cues` und `Bindings` (F5). Eine Angabe der `Venue` selbst zählt für jede Island, die aus `show` liest, weil sie den Takt von `show` setzen könnte („Den Takt als Einstellung kennt das Modell nicht (NK, Venue)“, [[PORT-24]]). Gerechnet werden nur die Islands, die sie liest, bis zu ihrem ersten Tick nach der letzten Zeile des Drehbuchs. Für SZ-16 hieße das: `world` bestimmt (die `Venue Studio` hat nur `Output`), `main` nicht (sie hält an `paper-grain`). Der Selbsttest baut dazu den Fehler, dass der Treiber einen Halt in einem Operator übersieht, den die Island aufruft. Grund: J1 fragt nach `world`, und `main` hält noch lange an der Bibliothek 2 und am Zeichnen.

**T3 Wie lange ein Lauf nach Drehbuch rechnet.** Gemessen am 17.12.2026 auf c3e60c2 mit `island_values` für eine Island mit 120 Hz, die ein Control von vier liest: 500 Ticks 1,9 s, 1000 Ticks 14,7 s, 2000 Ticks 114,8 s. Die Zeit wächst etwa mit der dritten Potenz; `show` legt in jedem Tick für jedes Control eine Nachricht ab, und jeder Tick sucht durch alle. 2:30 von SZ-16 sind 18 000 Ticks. `AGENTS.md` Regel 11 verlangt Code des Modells „naive and slow, saying what must come out, not how“; ein Lauf von Stunden passt aber in keinen `check`. Empfehlung: die kleinste Änderung, mit der SZ-16 bis 2:30 in unter einer Minute rechnet: `show` sendet ein Control nur, wenn sich sein Wert ändert, und jede Island sieht nur die Nachrichten an sie. Das ändert kein Urteil: Ein Leser mit `:latest` liest dasselbe, `:read :all` an einem Control hält an [[NR-75]], und `:interpolated` hält an `library`. Geht das nicht, schreibt die Datei von SZ-16 ihr Drehbuch in derselben Folge mit kürzeren Abständen, und die Seite sagt das. Den Code, den T3 ändert (`run_islands`, `next_instant`, `Islands` in [[61-ports]]), schreibt PR 211 um; der Bau kommt nach ihm.

## Folgerungen zum Bestätigen

- **Z1 Controls und Trigger über `show`.** `(port show c)` und `(c Typ :from show)` lesen das Control `c` wie `(control c)` ([[PORT-24]], [[PORT-26]], [[PORT-19]]); `(port show t)` und `(t (Events Unit) :from show)` lesen die Events des Triggers `t`. `(control x)`, `(port show x)` und `(x Typ :from show)` ohne Control oder Trigger `x` sind `E-PORT-03`, wie [[PORT-18]] es für `port` sagt: `show` ist eine Island und hat keinen Ausgang `x`. Kann ein Modul außerhalb des Programms `x` bringen, hält es am Kasten `library-modules` in [[70-modules]] an, wie ein Ziel in [[61-ports]].
- **Z2 `fired?` im Körper eines `every-when`** ist `E-TAKT-01` nach [[EVERY-09]] (unter K4 A). Im Korpus steht kein `fired?` dort.
- **Z3 SZ-16 verliert Zeile 11.** Unter jeder Antwort zu K2 (F2, Folgen). Die Seite SZ-16 nennt dann vier Änderungen gegenüber 01-julia statt drei.
- **Z4 15-strich-leben bleibt.** Es liest `:from tablet`, das es nicht deklariert; das hält am Kasten `sources` (P7), heute schon früher am Kasten `library-modules`, weil es Module von außerhalb nennt. Deklarierte es `(Pen tablet)`, wäre sein eigenes `PenEvent` ein anderer Typ als der des Ausgangs `pen` ([[MOD-04]], [[PORT-17]]); unter K2 C könnte es seines streichen.
- **Z5 Die Angaben eines Controls.** [[ADR-0056]] F6 Folge 3 („Das Modell liest von einer Deklaration `Control` nur den Namen und `:default`; alles andere hält am Kasten `library`.“) ist dort als „keine Regel der Sprache“ geführt: So liest das Modell. Der Bau ändert also keinen entschiedenen Satz, sondern gibt `:range`, `:slew` und `:owner` Regeln. Jede andere Angabe (`:persist`, `:combine`, `:release`, `:limit`, `:else` und was die Show-Engine bringt) hält weiter am Kasten `library` an, bis ihr Paket sie bringt.
- **Z6 Cues tun im Modell nichts.** Nach F5 und B2 Regel 4 schreibt ein Drehbuch die Aktionen eines Cues selbst. Für SZ-16 heißt das: Die Zeile `;; @ 16800 world cmd (Clear)` steht für Cue 3 nach seiner Blende.
- **Z7 Keine Quelle liefert NaN.** Im Modell trägt das T1: Ein Wert des Drehbuchs, der nicht endlich ist, wird abgelehnt, und `show` sendet nur Werte des Drehbuchs, den `:default` und Schritte dazwischen.
- **Z8 Sechs entschiedene Beispiele bekommen ein Ergebnis,** zwei entworfene ebenso, und ein Beispiel im Text von [[61-ports]] bekommt `E-PORT-03` (Tabelle unter „Was der Bau an entschiedenen Regeln ändert“).

## Neuer Wortlaut

Diese Sätze stehen in keinem entschiedenen Text; sie werden mit deinem Merge entschieden. Die Nummern der Regeln vergibt der Bau im neuen Kapitel 72-sources (Präfix `SRC`). Wo eine Karte eine andere Antwort bekommt, gilt der Satz unter ihr.

- **N1 (F1, K1 A)** „Ein Gerät hat benannte Ausgänge; welche und mit welchem Typ, sagt seine Art, auch mit einer Angabe, die den Typ bestimmt.“ Unter B: „Was ein Gerät liefert und in welchen Typen, sagt seine Art.“
- **N2 (F1, K1 A)** „Ein Eingang `(n Typ :from g)` liest den Ausgang `n` des Geräts `g`, und `(port g n)` liest ihn ebenso; hat `g` keinen, meldet der Prüfer `E-PORT-03`.“ Unter B: „Ein Eingang `(n Typ :from g)` liest, was das Gerät `g` als `Typ` liefert; liefert es keinen solchen Wert, meldet der Prüfer `E-PORT-03`.“
- **N3 (F1)** „Ein Gerät der Art `Pen` hat einen Ausgang `pen` vom Typ `(Events PenEvent)`.“ Unter K1 B: „Ein Gerät der Art `Pen` liefert `(Events PenEvent)`.“
- **N4 (F2)** „Das Modul `input` der Bibliothek hat die Records `PenSample` mit `pos`, `pressure` und `tilt`, `PenStroke` mit `id`, `curve` und `width` und das Enum `PenEvent` mit dem Fall `Committed`, wie F2 sie schreibt.“ Unter K2 C hat `PenEvent` die Fälle `Began`, `Extended` und `Ended`, und `PenStroke` entfällt.
- **N5 (F2, K2 A)** „Für jeden Strich liefert `Pen` ein Event `(Committed s)`, wenn der Stift sich hebt, und `s` trägt den ganzen Strich.“ Unter B: „Während der Stift zeichnet, liefert `Pen` jedes fest gewordene Stück eines Strichs als `(Committed s)`, alle Stücke eines Strichs mit derselben `StrokeId`.“ Unter C: „`Pen` liefert `(Began …)`, wenn der Stift aufsetzt, `(Extended …)` mit den neuen Punkten, während er zeichnet, und `(Ended …)`, wenn er sich hebt.“
- **N6 (P1)** „Ein Event oder Wert eines Geräts trägt die Zeit, zu der das Gerät es liefert, und wird zugestellt wie eine Nachricht.“
- **N7 (F3 A)** „Geräte stehen in der Folge von ISLAND-08 wie Islands, nach ihrem Namen.“
- **N8 (P2)** „Ein Eingang ohne `:from` liest, was die Show mit `Send` an ihn schickt; ihr Sender ist `show`.“
- **N9 (P3)** „Für ein Control ohne `:default` sendet `show` nichts, bis sein Fader einen Wert hat.“
- **N10 (P4)** „Die Grenzen von `:range` haben den Typ des `:default`.“
- **N11 (P4)** „`show` sendet von einem Control mit `:range [lo hi]` keinen Wert unter `lo` oder über `hi`; steht sein Fader darunter oder darüber, gilt die Grenze als Wert des Faders.“
- **N12 (P4)** „Liegt der `:default` eines Controls außerhalb seines `:range`, meldet der Prüfer `E-QUELLE-01`.“
- **N13 (P4)** „Ist bei `:range [lo hi]` `lo` größer als `hi`, meldet der Prüfer `E-QUELLE-01`.“
- **N14 (F4, K3 A)** „Mit `:slew t` ist der Schritt eines Controls `(/ (- hi lo) (* t r))`, mit den Grenzen `lo` und `hi` seines `:range` und dem Takt `r` von `show` in Hz.“ Unter B: „… ist der Schritt `(/ t r)` …“.
- **N15 (F4)** „Mit `:slew` wird der Wert `v`, den `show` von einem Control sendet, in jedem Tick von `show` zu `(if (<= (abs (- f v)) s) f (if (< v f) (+ v s) (- v s)))`, mit dem Wert `f` seines Faders und seinem Schritt `s`.“
- **N16 (F4)** „Bis etwas den Fader eines Controls bewegt, steht er auf dem `:default`, und von diesem Wert geht `show` aus.“
- **N17 (F4)** „Steht `:slew` ohne `:range` oder ist `t` nicht größer als 0, meldet der Prüfer `E-QUELLE-02`.“ Unter K3 B ohne „ohne `:range` oder“.
- **N18 (P5)** „`:owner` ändert nichts an dem, was ein Programm rechnet.“
- **N19 (F6, K4 A)** „Ein Trigger ist ein Ausgang von `show` vom Typ `(Events Unit)`, der in jedem Tick von `show` ein Event trägt, so oft er in ihm auslöst.“
- **N20 (F6, K4 A)** „`(fired? t)` ist in einem Tick wahr, wenn ihm mindestens ein Event des Triggers `t` zugestellt ist, und sonst falsch.“
- **N21 (F6)** „Nennt `fired?` keinen Trigger oder `control` einen Trigger, meldet der Prüfer `E-QUELLE-03`.“
- **N22 (P6)** „Ein Eingang `(n (Events Unit) :from t)` mit einem Trigger `t` liest dessen Events.“

`:slew` an einem Control, dessen `:default` kein `Float` ist, hält am Kasten `library` an; im Korpus steht `:slew` nur in SZ-16, an einem `Float`.

## Beispiele zu den Sätzen

Die Beispiele stehen bei den Punkten oben; hier, welcher Satz welche hat. Alle sind von Hand gerechnet. Nach dem Bau rechnet das Modell sie; die mit `use core input` erst, wenn Bibliothek Teil 1 die Module bringt, und die mit einer Kurve erst, wenn Zeichnen `Curve` bringt.

| Satz | Beispiele | Ergebnis |
| --- | --- | --- |
| N1 bis N3, N6 | F1, erstes Beispiel | 0, 0, 0, 1, 1 |
| N2 | F1, zweites Beispiel | `E-PORT-03` in Zeile 4 |
| N4, N5 | F2, Tabelle | A: ein Strich ab Tick 1201; B: fünf Einträge; C: `E-MUSTER-02` in SZ-16 |
| N7 | F3, Tabelle | A: leer; als `tablett`: ein Strich |
| N8 | P2 | 0, 0, 2, 2 |
| N9 | P3 | 0.25, 0.25, 0.25, 0.5 |
| N10, N12, N13 | P4, zweites Beispiel und die drei danach | `E-QUELLE-01` dreimal, `E-TYP-09` |
| N11 | P4, erstes Beispiel, mit 1.5 und mit -0.5 | 0.5, 0.5, 1.0, 1.0 und 0.5, 0.5, 0.0, 0.0 |
| N14 bis N16 | F4, Beispiel | A: 0.0, 0.0, 0.0416666679084301, 0.0833333358168602, …, ab Tick 25 1.0; B: …, ab Tick 602 1.0 |
| N17 | `(Control w :default 0.0 :slew 0.2)`; `(Control w :default 0.0 :range [0 1] :slew 0)` | `E-QUELLE-02` in Zeile 1, beide (das erste nur unter K3 A) |
| N18 | P5 | 0.5, 0.5, 0.5 |
| N19, N20 | F6, Tabelle und die beiden Beispiele mit `leeren` | A: false, false, true, true, false, false; 0, 0, 1, 0; 0, 0, 2, 0 |
| N20 | F6, Beispiel mit `every-when` | `E-TAKT-01` in Zeile 2 |
| N21 | F6, Beispiel mit `(fired? hell)` | `E-QUELLE-03` in Zeile 2 |
| N22 | P6 | 0, 0, 1, 0 |

**SZ-16 nach Drehbuch (J1).** Das Drehbuch der Seite SZ-16 in Zeilen nach T1 (Zeiten mal 120; die Kurven `k1`, `k2`, `k3` schreibt das Paket Zeichnen):

```fuga
;; @ 1200 huion pen (Committed (PenStroke :id (StrokeId 1) :curve k1 :width 2.0))
;; @ 2400 huion pen (Committed (PenStroke :id (StrokeId 2) :curve k2 :width 2.0))
;; @ 3600 wobble 1.0
;; @ 16800 world cmd (Clear)
;; @ 18000 huion pen (Committed (PenStroke :id (StrokeId 3) :curve k3 :width 2.0))
```

Unter K1 A und K2 A, von Hand aus Zeile 33 bis 51 von SZ-16: `strokes` ist bis Tick 1200 leer, ab Tick 1201 Strich 1, ab Tick 2401 die Striche 1 und 2, ab Tick 16801 leer, ab Tick 18001 Strich 3. Jeder Strich hat die Farbe `(rgb 1 1 1)` (der `:default` von `brush-color`; nichts bewegt es) und `:born` gleich `now` im Tick, in dem er ankommt. Die Zeile für `wobble` ändert an `world` nichts. Cue 1 und Cue 2 schreibt das Drehbuch nicht, weil sie an `world` nichts ändern.

## Was der Bau an entschiedenen Regeln ändert

| Regel | Beispiel | heute | nach dem Bau |
| --- | --- | --- | --- |
| [[PORT-07]] (decided) | `(defisland a :tick 60 :in [(x Int :init 0)] :out [(n Int :init 0)] (send x -> n)) (port a n)` | hält am Kasten `sources` | Werte 0, 0, 0 |
| [[PORT-07]] (decided) | `(defisland a :tick 60 :in [(e (Events Int))] :out [(n Int :init 0)] (send (count e) -> n)) (port a n)` | hält am Kasten `sources` | Werte 0, 0, 0 |
| [[PORT-07]] (decided), ` ```pycon ` | `[q.split(':')[0] for q in gather(read(text)).undetermined]` | `['sources']` | `[]` |
| [[PORT-29]] (decided) | `(Control helligkeit :default 0.8 :range [0 1]) (control helligkeit)` | hält am Kasten `library` | Werte 0.800000011920929, 0.800000011920929, 0.800000011920929 |
| [[PORT-30]] (decided) | `(Control c) (control c :init 0.5)` | hält am Kasten `sources` | Werte 0.5, 0.5, 0.5 |
| [[MOD-27]] (decided) | `(module haupt :private [helligkeit]) (Control helligkeit) 1` | hält am Kasten `sources` | Werte 1, 1, 1 |
| [[TYPE-01]] (decided) | `(Control reso :default 0.3 :range [0 0.95])` | hält am Kasten `library` | bestimmt; `main` ist leer ([[TICK-04]]) |
| [[PURE-49]] (proposed) | `(Control helligkeit :default 0.5 :range [0 1]) (defop hell [] -> Float (* 2.0 (control helligkeit))) (hell)` | hält am Kasten `library` | Werte 1.0, 1.0, 1.0 |
| [[TICK-05]] (proposed), drittes | `(Control helligkeit :default 0.5 :range [0 1])` | hält am Kasten `library` | bestimmt; `main` ist leer |
| Text von [[61-ports]] | `(control c)` | hält am Kasten `sources` | `E-PORT-03` in Zeile 1 (Z1) |

Die anderen 20 entschiedenen Beispiele, die heute mit `open=sources` anhalten, halten dort weiter (P7): die 16, die eine Quelle von außen lesen, und [[PORT-01]] zweimal, [[PORT-10]] zweimal, [[PORT-11]] und [[PORT-33]] mit `:to`, `:on` und `send` an eine Deklaration. Ebenso die beiden in [[PURE-14]] (proposed). Die Beispiele von [[EFFECT-04]] (proposed) ändern sich nicht.

Der Satz keiner entschiedenen Regel ändert sich. Der Bau schreibt aber den Text um, der sagt, wo das Modell anhält: [[PORT-07]] („Was die Show sendet, kennt das Modell nicht“), [[PORT-08]] (Text und `implementation`), [[PORT-18]] (der Satz über den Kasten `sources`), [[PORT-24]] (der Abschnitt „Modell“), [[PORT-26]] („`show` ist keine Island des Programms, und das Modell hält daran am Kasten `sources`“), [[PORT-29]] („alles andere hält am Kasten `library`“, Text und `implementation`), [[PORT-30]] („Was `show` für ein Control ohne `:default` sendet, … kennt das Modell nicht“), [[TICK-05]] und [[PURE-49]].

## Neue Codes

| Code | Art | Satz |
| --- | --- | --- |
| `E-QUELLE-01` | Fehler | N12, N13 (`:range`) |
| `E-QUELLE-02` | Fehler | N17 (`:slew`) |
| `E-QUELLE-03` | Fehler | N21 (`fired?` ohne Trigger, `control` an einem Trigger) |

`W-HINWEIS-15` braucht das Paket nicht. Eine neue Frage (NR-69) auch nicht.

## Nicht in diesem Paket

| Was | wohin | warum |
| --- | --- | --- |
| andere Arten von Geräten und ihre Ausgänge; Angaben von `Pen`, `Venue`, `Output`; `:to`, `:on`; `send` an Geräte; eine Quelle, die das Programm nicht deklariert | Paket Geräte; Kasten `sources` | P7, P8 |
| Cues, Presets, Bindings, Arbitration, `:combine`, `:release`, `:limit`, Gewichte eines Enum-Controls; ob `:default` Pflicht ist | Paket Show-Engine (NK); Kasten `library` | F5, Z5 |
| `:persist` | Speichern und Laden (PR 211); Kasten `library` | Z5 |
| Module der Bibliothek, `Vec2`, `StrokeId`, `now`, Schreibweise der Zeit, `merge`, `remove-where`, `rgb` | Bibliothek Teil 1 | Grenze oben |
| `Curve` und wie man sie schreibt, auch der Typ des Felds `curve` von `PenStroke` | Paket Zeichnen | Grenze oben |
| Status einer Quelle (`ok?`, `ready?`, Alter), `:else` an einer Quelle oder einem Control | NG, Paket Geräte; Kasten `library` | braucht Geräte, die ausfallen |
| Events, während die Sitzung angehalten ist; aufgezeichnete Eingänge; `record` | NG, NE 8.1 und 8.2 | kein Programm der Bühne braucht es für J1 |
| die Form des Drehbuchs in Fuga, sein Verhältnis zu `Test`, Schritte mit Bedingung, Bedienung | NM, NI | F5 |
| Raten beim Senden; ob für einen Port gerechnet wird, den niemand liest; eine Quelle sagt, wann sie neu geliefert hat | NG; das Paket Inkrementelles Rechnen (PR 247) nennt sie ebenso nicht als seine | kein Programm von J1 braucht es |
| die Ports von `system`, `emit`; was `show` als Nachricht annimmt | NG; Kasten `builtin-targets` | nicht für J1 |
| eine Form für das Lesen (K22), Vollständigkeit des Kopfs (K12), K10 | NG | nicht für J1 |
| wer den `:default` auswertet ([[NR-73]]); `:read :all` an einem Control ([[NR-75]]) | offene Fragen | bleiben offen; T3 ändert nichts daran |

## Überschneidungen mit offenen Pull Requests

- **Speichern und Laden (PR 211).** Es ändert [[61-ports]], [[PORT-22]], [[60-islands]] und `90-program`, schreibt `run_islands`, `next_instant` und `Islands` in [[61-ports]] um, die T3 ändert, und bringt die Trennzeilen `;; ===` von ADR-0076 (PR 211). T1 lehnt Drehbuch-Zeilen in einem Block mit Trennzeilen ab, bis ein Beispiel beides braucht. `:persist` an einem Control gehört dorthin. Der Bau dieses Pakets kommt nach PR 211.
- **Reparaturen (PR 245).** Es gibt [[ISLAND-03]], [[PORT-06]], [[PORT-10]] und [[PORT-28]] einen neuen Wortlaut mit derselben Bedeutung, nimmt [[EACH-30]] heraus und gibt [[EACH-32]] und [[EACH-36]] einen neuen Wortlaut; die Zahl unter P7 wird dann 15. Wer als zweiter baut, zitiert den neuen Wortlaut.
- **Inkrementelles Rechnen (PR 247).** Es nennt Raten beim Senden und „eine Quelle sagt, wann sie neu geliefert hat“ als Sache von NG; dieses Paket nimmt sie nicht (oben). Ein Gerät liefert im Modell nur, was das Drehbuch schreibt; was das für „neu geliefert“ heißt, sagt jenes Paket.
- **Kern-Verweise (PR 221).** Keine Berührung mit den Sätzen dieses Pakets.
- **Bibliothek Teil 1 (PR 261).** Ids abgesprochen: dort ADR-0088 und ADR-0089, Kapitel 73-library und 74-time, NR-68, `E-BIB-01`; hier ADR-0090 und ADR-0091, Kapitel 72-sources, `E-QUELLE-01` bis `-03`. `Curve` gibt die Bibliothek an das Paket Zeichnen (ihre Nachricht vom 17.12.2026, 12:53 UTC). J1 braucht beide Pakete gebaut und dazu `Curve` aus Zeichnen, weil `Stroke` in SZ-16 Zeile 12 und 13 ein Feld `(Curve PenSample)` hat; wer als letzter baut, schreibt das Drehbuch in die Datei von SZ-16 und zeigt J1 (T2).

## Belege

- `python model/spec.py run` auf c3e60c2 für `docs/brainstorming/korpus/neu/SZ-16-malen-mit-dem-tablett.fuga`: 34 Halte, darunter die beiden `sources`-Halte an Zeile 34 und 35 und vier an den Angaben der Controls.
- Die Laufzeit in T3: `island_values` mit vier Controls und einer Island mit 120 Hz, 500, 1000 und 2000 Ticks, am 17.12.2026 in diesem Container.
- Die Schritte von `:slew` in F4: mit `numpy.float32` nach N14 bis N16; unter A 24 Schritte von 0.0416666679084301 bis 1.0, unter B 601 Schritte von 0.0016666667070239782.
- Beispiele, die heute mit `open=sources` anhalten: 26 in entschiedenen Regeln von [[48-for-each]], [[64-collections]], [[61-ports]] und [[70-modules]]; davon lesen 16 eine Quelle, die sie nicht deklarieren, 4 bekommen nach dem Bau Werte, 6 halten an `:to`, `:on` oder einem `send` an eine Deklaration. Dazu drei im Text der Kapitel [[20-expressions]] und [[61-ports]] und zwei in [[PURE-14]] (proposed).
- Die Geräte im Korpus: `grep` nach `:from`, `(level` und den Arten der Geräte in `docs/brainstorming/korpus/neu/`; `fired?` in sechs Szenarien; kein Control ohne `:default`; `:slew` nur in SZ-16.
- `kern.md` 1.4, 1.5, 7 Nr. 6 bis 9 und 12, 10.3 (NG, NK, NM, NE); `korpus/befunde.md` B2, W9, N35.2; `ne-abschluss.md` NE1 Punkt 2, 6.2 Teil A, 8.2; `spec-v0.2.md`, Werte im Live-Betrieb; `blueprint-v4.md`, Stiftschicht; `research/research-showcontrol.md` zu `:slew`; `plan-durchsicht-2026-12-15.md` 2.2 und 3.3; Seite SZ-16 und ihre Datei im Korpus; SZ-01-cues-und-takt-modul Zeile 12; SZ-08-projection-mapping Zeile 40; 15-strich-leben; abend-welt.

## Was danach passiert

Sagst du, dass du bereit bist, kommen die vier Karten nacheinander: K1, K2, K3, dann K4. Dann baut der Pull Request: ADR-0090 mit jedem Punkt einzeln, ADR-0091 mit T1 bis T3, das Kapitel 72-sources mit den Sätzen N1 bis N22, die drei Codes, den Code im Modell und einen Review mit frischem Kontext. Gemergt wird nur auf dein „merge PR n“.

## Nachtrag vom 17.12.2026, 13:12 UTC: die vier Karten

Johannes hat am 17.12.2026 um 12:56:32 UTC die Karten freigegeben („können wir jetzt machen“, über den Koordinator). Eine Karte zur Ordnung im Tick (F3) hat er nicht verlangt; F3 bleibt ohne Karte, und sein Merge entscheidet A. Vor der ersten Karte stand `main` bei 9bdc278 (PR 211 gemergt); die Programme der Karten (SZ-16, SZ-02, SZ-06, SZ-08, 18-klang) und die Sätze von [[61-ports]] waren dort unverändert.

| Karte | Frage auf der Karte | Antwort | Zeit (UTC) |
| --- | --- | --- | --- |
| K1 (F1) | Wie soll ein Programm ein Gerät wie den Stift lesen? | „A: Ausgänge mit Namen wie Island“ | 12:59:14 |
| K2 (F2) | Was soll der Stift liefern, wenn Julia einen Strich zeichnet? | „B: Stücke schon beim Zeichnen“ | 13:05:02 |
| K3 (F4) | Was soll :slew 0.2 am Regler wobble in SZ-16 heißen? | „A: Ganzer Bereich in 0,2 s“ | 13:06:05 |
| K4 (F6) | Was soll ein Trigger wie testbild in SZ-08 liefern? | „A: Ein Event je Druck“ | 13:07:21 |

K1, K3 und K4 sind die Empfehlung: N1 bis N3, N14 und N17 und N19 bis N21 gelten in ihrem Wortlaut unter A.

**K2 ist B, nicht die Empfehlung.** Was daraus folgt:

- N5 lautet: „Während der Stift zeichnet, liefert `Pen` jedes fest gewordene Stück eines Strichs als `(Committed s)`, alle Stücke eines Strichs mit derselben `StrokeId`.“ N4 bleibt: `PenEvent` hat den Fall `Committed`, und `PenStroke` trägt ein Stück. Wann ein Stück fest ist, sagt der Host (`fit-curve`, „Commit und Tail“ im Blueprint); im Modell schreibt das Drehbuch die Stücke.
- SZ-16 läuft, wie es geschrieben ist: Zeile 45 bis 47 hängt jedes Stück als eigenen `Stroke` an, mit eigenem `:born`, und `(Erase id)` löscht alle Stücke eines Strichs, weil `remove-where` nach `id` sucht. Auf der Wand folgt der Strich dem Stift, und jedes Stück wächst für sich in 0,4 s.
- Ob `world` die Stücke eines Strichs zu einem zusammenfügt, hängt daran, was `draw-strokes` mit `:grow` tut. Das gehört zum Paket Zeichnen, wie `Curve`; dieses Paket fügt nichts zusammen.
- Das Drehbuch für J1 schreibt jeden Strich in Stücken; wie viele, wählt das Drehbuch. Mit fünf Stücken im Abstand von 12 Ticks bis zum Abheben bei Tick 1200, 2400 und 18000: `strokes` hat ab Tick 1153 einen Eintrag und ab Tick 1201 fünf, ab Tick 2353 sechs und ab Tick 2401 zehn, ab Tick 16801 keinen, ab Tick 17953 einen und ab Tick 18001 fünf. Von Hand aus Zeile 45 bis 47 von SZ-16.
- Die Seite SZ-16 beschreibt A: „jeder abgesetzte Strich wird eine Kurve und kommt auf die Leinwand. Ein Strich wächst nach dem Absetzen in 0,4 Sekunden auf seine volle Länge.“, und die Zeile 0:10: „Der Strich steht auf Wand und Display und wächst in 0,4 s auf volle Länge“. Der Bau gibt diesen Stellen einen Wortlaut für B: Der Strich erscheint in Stücken, während Julia zeichnet, und jedes Stück wächst in 0,4 s. Das ist Text unter `docs/product/` und macht den Pull Request des Baus zur Klasse C; „For Johannes“ nennt es.
- Z3 bleibt: SZ-16 verliert Zeile 11 unter jeder Antwort.
