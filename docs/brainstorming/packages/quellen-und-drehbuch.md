# Quellen und Drehbuch: Fragen zum Entscheiden

Paket Quellen und Drehbuch, [Issue #258](https://github.com/fugator/fugator/issues/258). Stand vor der ersten Karte: 17.12.2026, geprüft an `main` bei c3e60c2. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Das Paket bringt, was die Leinwand `world` in SZ-16 von außen liest: die Striche des Stifts `huion`, das `Clear` aus Cue 3 und das Control `brush-color`. Mit dem Paket Bibliothek Teil 1 zusammen erreicht SZ-16 damit die Stufe J1: Aus einem Drehbuch rechnet das Modell die Liste `strokes` in jedem Tick.
2. Drei Karten: **K1** was der Stift liefert (den ganzen Strich beim Abheben oder Stücke beim Zeichnen), **K2** ob die Ordnung im Tick beim Namen bleibt (du hast sie mit deinem Punkt 3 vom 15.12. verlangt), **K3** was `:slew 0.2` heißt (0,2 s für den ganzen Weg oder 0,2 je Sekunde). Bei allen dreien empfehle ich A.
3. Alles andere entscheidet dein Merge: 5 Wurzeln und Konflikte, 8 kleine Fragen, 3 Fragen an die Werkzeuge, 8 Folgerungen, 18 neue Sätze, 3 neue Codes.
4. Ein Messwert vorab: Das Modell braucht heute für 2000 Ticks einer Island mit 120 Hz fast zwei Minuten, und die Zeit wächst schneller als das Quadrat. Das Drehbuch von SZ-16 bis 2:30 hat 18 000 Ticks. Der Bau muss die Zustellung im Modell schneller machen (T3).

## Worum es geht

**Umfang.** Das Paket sagt, was ein Gerät und die Show an einen Port liefern, wo diese Events in der Ordnung des Ticks stehen, was die Deklaration eines Controls mit `:range`, `:slew` und `:owner` liefert, was ein `Trigger` und `fired?` sind und wie ein Beispiel ein Drehbuch schreibt. So steht es im Plan der Durchsicht (`plan-durchsicht-2026-12-15.md` 2.2 Punkt 2): „die Gruppe NG aus kern 10.3 und der Teil von NK, der `Send` in einem Cue betrifft“. Der Zuschnitt ist, was J1 von SZ-16 braucht (`docs/product/SZ-16.md`, Abschnitt „Stufen“). Der Bestand des alten Korpus nennt „Quellen und Controls“ in 48 von 56 Dateien (`korpus-bestand-2026-12-16.md`).

**Grenze zur Bibliothek Teil 1** (abgesprochen mit dem Thread dieses Pakets am 17.12.2026). Die Bibliothek bringt die Module der Bibliothek, `Vec2`, `Color`, `StrokeId`, `ShowTime`, `(Curve T)`, `Option`, `now`, `seconds`, `tick-dt` und den Code von `merge`, `remove-where` und `rgb`. Dieses Paket bringt `PenEvent` mit seinen Fällen und den Records, die der Stift liefert. Wo ein Beispiel hier einen Wert der Bibliothek schreibt, etwa eine Kurve, steht dabei, dass seine Schreibweise von dort kommt. Zeiten schreibt dieses Paket in Ticks, weil die Schreibweise von Zeit eine Karte der Bibliothek wird.

**Stand.** Auf `main` bei c3e60c2 hält das Modell am Kasten `sources` in [[61-ports]] an, wo ein Programm etwas liest, das keine Island des Programms ist: an Geräten, an einem Eingang ohne `:from`, an `(port show c)`, an `(control c)` ohne Deklaration und an einem Control ohne `:default`, solange niemand seinen Fader bewegt hat. Jede Angabe einer Deklaration `Control` außer `:default` hält am Kasten `library` ([[ADR-0056]], F6 Folge 3). Zu SZ-16 sagt `python model/spec.py run` 34 Halte, darunter `sources: dem Eintrag pen der Island world in Zeile 34`, `sources: dem Eintrag cmd der Island world in Zeile 35` und viermal `library: Angaben einer Deklaration Control`.

**So liest du es.** Nach ADR-0079 bekommt eine Karte nur, was man beim Schreiben oder auf der Bühne spürt, oder was du verlangst. K1 und K3 spürt man auf der Bühne von SZ-16. K2 spürt man in SZ-16 nicht (F3 sagt warum); sie kommt, weil du sie mit Punkt 3 deiner Durchsicht verlangt hast. Willst du K2 nicht mehr, entscheidet dein Merge den Punkt mit A. Zu jedem Satz stehen Beispiele mit ihrem Ergebnis; das Modell rechnet die meisten erst nach dem Bau, also habe ich sie von Hand aus den Sätzen gerechnet. „Hält an“ heißt: Das Modell bestimmt nichts.

**Zusagen.** [[ZS-10]] (Noch einmal gleich), [[ZS-19]] (Nie im selben Tick) und [[ZS-25]] (Einmal und nie verloren) gelten für die Nachrichten von Geräten und `show` wie für die von Islands: Ein Gerät liefert im Modell nur, was das Drehbuch schreibt, und das ist bei jeder Wiederholung dasselbe; seine Events werden zugestellt wie Nachrichten (P1). Die fünf Gesetze [[ZS-20]] bis [[ZS-24]] vergleichen Programme ohne Drehbuch und sehen dieses Paket nur dort, wo ein Control einen `:range` bekommt: Ein Wert, den `show` sendet, liegt dann im Bereich.

## Einteilung: welche Punkte eine Karte bekommen

| Punkt | Art | Karte | warum |
| --- | --- | --- | --- |
| F1 Geräte als Quellen | Wurzel | keine | trägt die Sätze N1 bis N3; SZ-16 läuft unter jeder Antwort gleich |
| F2 Was der Stift liefert | Wurzel | **K1** | auf der Wand von SZ-16 erscheint ein Strich erst nach dem Abheben, oder er wächst schon beim Zeichnen (ADR-0079 Satz 1) |
| F3 Die Ordnung im Tick | Konflikt mit [[ISLAND-25]] nur unter B | **K2**, auf dein Verlangen (Satz 5) | in SZ-16 nur in den Daten zu sehen; du hast die Karte mit Punkt 3 der Durchsicht verlangt (Plan 3.3, gemergt mit PR 226) |
| F4 Was `:slew` heißt | Wurzel | **K3** | der Regler 1 in SZ-16 gleitet 0,2 s oder 5 s |
| F5 Das Drehbuch ist im Modell die ganze Außenwelt | Wurzel | keine | sagt, was das Modell rechnet, nicht was eine Show tut |
| P1 bis P8 | kleine Fragen | keine | folgen entschiedenem Text oder ändern kein Programm der Bühne |
| T1 bis T3 | Fragen an die Werkzeuge | keine | sagen nichts über Fuga |
| Z1 bis Z8 | Folgerungen | keine | folgen aus entschiedenem Text und den Antworten |

## Was schon gilt

| Was gilt | Quelle | Regeln auf `main` |
| --- | --- | --- |
| Geräte sind Deklarationen; sie „gehören dem Host und sprechen mit Islands über Ports“ | `kern.md` 1.4 | keine |
| Fehlt einer Geräte-Deklaration eine Angabe, „die nur den Host betrifft (Adresse, Port, Pfad), ist das Gerät "nicht eingerichtet"“ | `kern.md` 1.4, Nachtrag vom 02.12.2026 | keine |
| Zustellung: „erster Tick des Empfängers nach der Sendezeit, der noch nicht gerechnet ist“; das Journal trägt dazu „Werte und Events von Geräten“ | `kern.md` 7 Nr. 6 mit Nachtrag | [[ISLAND-03]] (proposed) |
| Ein Tick liest seine Nachrichten nach der Island des Senders geordnet | ADR-0041 | [[ISLAND-08]] (proposed) |
| „Islands werden nach ihrem Namen geordnet, in der Folge seiner Zeichen.“ | ADR-0056 F4, deine Karte am 11.12. | [[ISLAND-25]] |
| `merge` ordnet Events jeder Herkunft in der Tick-Ordnung | ADR-0052 | [[EACH-33]] |
| Ein Eingang `(n Typ :from q)` liest den Ausgang `n` der Island `q` | ADR-0056 | [[PORT-19]], [[PORT-18]] |
| `E-PORT-02` gilt nicht für Ports von Deklarationen und Geräten | ADR-0056 F5 | [[PORT-08]] |
| Controls rechnet die eingebaute Island `show` mit 120 Hz; lesen ist Port-Lesen; `(control c)` liest wie `(port show c)`; keine Glättung von selbst; `:default` vor der ersten Nachricht; ohne `:default` wie ein Wert-Port | E15, ADR-0056 F6 | [[PORT-24]] bis [[PORT-30]] |
| „Controls morphen nach ihren Regeln (Fade des Auslösers, Fader, Release, `:slew`; B2)“ | W9 Nr. 2 (`korpus/befunde.md`) | keine |
| „Cues tragen Aktionen: `:then [(Send world cmd (Clear))]` im Projekt leert die Leinwand“; „Aktionen werden nur durch ein Bedien-Event scharf“ | B2, Anlass und Regel 4 (`korpus/befunde.md`) | keine |
| „Eine Quelle liefert immer einen Wert, nämlich den letzten, sonst ihren Ersatz …, sonst den neutralen ihres Typs (… keine Events)“ | NE1 Punkt 2 (`ne-abschluss.md`) | keine |
| „NaN und Unendlich gibt es nur innerhalb eines Ticks; eine Quelle liefert sie nicht“ | `kern.md` 10.3, NE Schritt 2, fünfter Teil | Kasten `non-finite` |
| Trockenlauf „getrieben von einem Drehbuch oder einer Aufzeichnung“; die Form des Drehbuchs an NM und NI | NE 8.2 (`ne-abschluss.md`, entschieden am 03.12.2026) | keine |
| Events direkt im Körper eines `every-when` zu lesen ist ein Fehler | `kern.md` 7 Nr. 9 | [[EVERY-09]] (`E-TAKT-01`) |
| Ein eigener Record, der wie ein Name der Bibliothek heißt, verdeckt ihn im Modul; zwei Records desselben Namens in zwei Modulen sind zwei Typen | ADR-0073 | [[MOD-30]], [[MOD-04]] |
| Der Auslöser in 21 ist ein `Trigger` | W6, `kern.md` 1.5 | keine |

## Wurzeln und Konflikte

### F1 Geräte als Quellen (Wurzel)

**Warum es offen ist.** `kern.md` 1.4 sagt, dass Geräte mit Islands „über Ports“ sprechen, und NG fragt, „was eine Deklaration an ihren Ports liefert“. Wie ein Programm den Port eines Geräts nennt, sagt kein Text. SZ-16 schreibt `(pen (Events PenEvent) :from huion)`, wie [[PORT-19]] es für eine Island sagt.

**Antworten.**

- **A (Empfehlung) Ein Gerät hat Ausgänge wie eine Island.** `(n Typ :from g)` liest den Ausgang `n` des Geräts `g`, und `(port g n)` ebenso. Welche Ausgänge eine Art von Gerät hat und welchen Typ, sagt die Art. Dieses Paket nennt nur `Pen`: einen Ausgang `pen` vom Typ `(Events PenEvent)`. Die anderen Arten bringt das Paket Geräte.
- **B Ein Gerät liefert über einen Operator der Bibliothek,** etwa `(pen-events huion)`, nicht über Ports. Dagegen spricht `kern.md` 1.4 („über Ports“), und jedes Programm des Korpus, das ein Gerät liest, müsste neu geschrieben werden.
- **C Die Deklaration nennt ihre Ausgänge selbst,** etwa `(Pen huion :out [(pen (Events PenEvent))])`. Dagegen spricht, dass kein Programm des Korpus so schreibt und dass der Typ von der Art des Geräts kommt, nicht vom Programm.

**Grund für A.** So schreibt der ganze Korpus (SZ-16 Zeile 34, abend-welt Zeile 15, SZ-02 und 36-bedienung mit `:from tasten`, 04-audio mit `:from line-in`), und [[PORT-18]] und [[PORT-19]] gelten dann für Geräte wie für Islands, mit demselben Code `E-PORT-03`, wenn es den Ausgang nicht gibt.

**Beispiele unter A** (die Kurve schreibt die Bibliothek; hier `(curve)`, eine leere):

```fuga
(use core input)
(Pen stift)
(defisland welt :tick 120
  :in [(pen (Events PenEvent) :from stift)]
  (let [z (+ (prev z 0) (count pen))] z))
;; @ 2 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve) :width 2.0))
```

`welt` gibt in den Ticks 0 bis 4: 0, 0, 0, 1, 1. Der Strich kommt zur Zeit 2/120 s; der erste Tick danach, der noch nicht gerechnet ist, ist Tick 3 ([[ISLAND-03]], P1).

```fuga
(use core input)
(Pen stift)
(defisland welt :tick 120
  :in [(tinte (Events PenEvent) :from stift)]
  1)
```

`E-PORT-03` in Zeile 4: `stift` hat keinen Ausgang `tinte`.

**Folgen.** Die Angaben einer Deklaration `Pen` (`:api`, `:filter`, `:fit` in SZ-16) wertet der Host aus; was der Stift liefert, ist schon gefiltert und angepasst. Das Modell liest von `(Pen name angaben…)` den Namen und die Art und hält an den Angaben am Kasten `sources` an (P8). Ein Programm, das nur den Ausgang liest, braucht sie nicht (T2).

### F2 Was der Stift liefert (Wurzel, Karte K1)

**Warum es offen ist.** SZ-16 liest `(Committed s)` mit `s.id`, `s.curve` und `s.width`; die Bibliothek hat `PenEvent` noch nicht. Der Blueprint sagt zur Stiftschicht: „Der Device-Actor filtert (`one-euro`) und reduziert mit `fit-curve` (Commit und Tail) zu Kurven“, und: „Die Welt-Island bekommt die committeten Kurven über das Journal und rendert den fertigen Strich auf ihrem Desktop; das Overlay wird dabei abgelöst.“ Ob „committet“ der ganze Strich ist oder jedes fertige Stück, während der Stift noch zeichnet, sagt er nicht. Die Seite SZ-16 sagt: „jeder abgesetzte Strich wird eine Kurve und kommt auf die Leinwand. Ein Strich wächst nach dem Absetzen in 0,4 Sekunden auf seine volle Länge.“

**Die Typen unter beiden Antworten**, im Modul `input` der Bibliothek (wo und wie die Bibliothek sie schreibt, sagt Bibliothek Teil 1):

```fuga
(defrecord PenSample (pos Vec2) (pressure Float) (tilt Vec2))
(defrecord PenStroke (id StrokeId) (curve (Curve PenSample)) (width Float))
(defenum PenEvent (Committed (stroke PenStroke)))
```

**Antworten.**

- **A (Empfehlung) Der ganze Strich beim Abheben.** Für jeden Strich liefert `Pen` ein Event `(Committed s)`, wenn der Stift sich hebt, und `s` trägt den ganzen Strich als eine Kurve.
- **B Stücke beim Zeichnen.** Während der Stift zeichnet, liefert `Pen` jedes fertig angepasste Stück als `(Committed s)`, alle Stücke eines Strichs mit derselben `StrokeId`.

**Am Programm der Bühne.** In SZ-16 setzt Julia bei 0:10 einen Strich ab; sie zeichnet ihn von 10,0 s bis 10,5 s. Die Wand hat kein Overlay des Stifts (Zeile 64), nur Julias Display (Zeile 65).

| | Drehbuch | `strokes` von `world` | auf der Wand |
| --- | --- | --- | --- |
| A | eine Zeile bei Tick 1260 (10,5 s) | ab Tick 1261 ein Strich | nichts, solange sie zeichnet; dann wächst der Strich in 0,4 s auf volle Länge |
| B | je ein Stück bei Tick 1212, 1224, 1236, 1248 und 1260 | ab Tick 1213 ein Eintrag, am Ende fünf mit derselben `StrokeId` | der Strich folgt dem Stift in fünf Stücken, jedes wächst für sich in 0,4 s |

Von Hand aus Zeile 45 bis 47 von SZ-16: Jedes `(Committed s)` hängt ein `Stroke` mit eigenem `:born now` an. Unter B löscht `(Erase id)` alle Stücke eines Strichs, weil `remove-where` nach `id` sucht; `draw-strokes` lässt jedes Stück von seinem `born` an wachsen.

**Grund für A.** Die Seite SZ-16 beschreibt A, und der Blueprint sagt „rendert den fertigen Strich“. Unter B müsste SZ-16 die Stücke eines Strichs selbst zusammenfügen, damit er als einer wächst.

**Folgen unter jeder Antwort.** SZ-16 definiert in Zeile 11 ein eigenes `PenSample`. Nach [[MOD-30]] verdeckt es das der Bibliothek in seinem Modul, und nach [[MOD-04]] sind beide verschiedene Typen: `(Stroke … :curve s.curve …)` in Zeile 46 wird ein Fehler des Typs, weil `s.curve` eine Kurve aus `PenSample` der Bibliothek ist. Der Bau streicht Zeile 11 in der Datei von SZ-16 (Z3). 15-strich-leben hat ein eigenes `PenEvent` mit `Began`, `Extended` und `Ended` und liest `:from tablet`, das es nicht deklariert; es bleibt, wie es ist (Z4).

### F3 Die Ordnung im Tick (Konflikt nur unter B, Karte K2)

**Warum es offen ist.** [[ISLAND-08]] ordnet die Nachrichten eines Ticks nach der Island des Senders, [[ISLAND-25]] die Islands nach ihrem Namen. `show` ist eine Island ([[PORT-24]]) und steht deshalb schon unter ihrem Namen. Ein Gerät ist keine Island; wo seine Events stehen, sagt kein Text (Plan 3.3: „Wo Events eines Geräts und Aktionen der Show in der Ordnung des Ticks stehen, sagt kein Text“). Der Plan sah dazu eine Karte vor, die deine Antwort vom 11.12. wieder öffnet; du hast sie mit Punkt 3 der Durchsicht verlangt. Aus demselben Punkt kam die Karte zu P1 der Typen, und ADR-0079 nennt sie unter „Beispiele“ als ausdrücklich verlangt.

**Antworten.**

- **A (Empfehlung) Der Name, wie entschieden.** [[ISLAND-25]] bleibt. Geräte stehen in derselben Folge wie Islands, nach ihrem Namen: Islands, Geräte und `show` bilden eine Folge.
- **B Die Stelle der Definition.** Absender stehen in der Folge, in der das Programm sie definiert; `show` steht vor allen, weil es nirgends definiert ist. Das ersetzt [[ISLAND-25]] und braucht eine Regel für die Folge über Module hinweg. Wer eine Island umbenennt, ändert nichts; wer eine Definition verschiebt, ändert die Folge.

Antwort 3 der Karte vom 11.12. („ein Handle der Runtime“) biete ich nicht an: Das Modell könnte die Folge dann nicht rechnen, und [[ZS-10]] verlangt, dass jede Wiederholung dasselbe gibt.

**Am Programm der Bühne.** In SZ-16 schickt Cue 3 nach seiner Blende, bei 2:20, `Clear` an `world`. Hebt Julia den Stift genau in diesem Tick (Tick 16800), kommen beide Events in Tick 16801 von `world` an. `world` fügt sie mit `merge` zusammen ([[EACH-33]]), dann geht `fold` der Reihe nach durch.

| | Folge in Tick 16801 | `strokes` danach |
| --- | --- | --- |
| A | `huion` vor `show`: der Strich, dann `Clear` | leer |
| A, das Gerät heißt `tablett` | `show` vor `tablett`: `Clear`, dann der Strich | ein Strich |
| B | `show` zuerst: `Clear`, dann der Strich | ein Strich |

Von Hand aus ISLAND-08, ISLAND-25 und EACH-33. **Zu sehen ist der Unterschied in SZ-16 nicht:** Nach Cue 3 steht `dissolve` auf 1, und jeder Strich ist durchsichtig, bis ein Cue es zurücknimmt; die Cue-Liste hat danach keinen (Seite SZ-16, Zeile 2:30). Er steht nur in der Liste `strokes`.

**Grund für A.** Unter A gilt eine Regel für alle Absender, und deine Antwort vom 11.12. bleibt. Die Kosten kennst du aus [[NR-46]]: Wer umbenennt, ändert die Folge. B tauscht sie gegen andere Kosten (wer verschiebt, ändert sie) und braucht eine neue Entscheidung über [[ISLAND-25]].

**Folgen unter A.** Satz N6. Unter B ersetzt die Entscheidung dieses Pakets [[ISLAND-25]], und N6 lautet: „Absender stehen in der Folge ihrer Definition im Programm; `show` steht vor allen.“

### F4 Was `:slew` heißt (Wurzel, Karte K3)

**Warum es offen ist.** W9 Nr. 2 nennt `:slew` unter den Regeln, nach denen Controls morphen, ohne zu sagen, was die Zahl ist. v0.2 sagt nur „`:limit` und `:slew` filtern am Ende, hinter allem“, die Recherche zur Showsteuerung nennt `:slew` „maximale Änderungsrate“ und schreibt `:slew 6dB/s`. SZ-16 schreibt `(Control wobble :default 0.0 :range [0 1] :slew 0.2)`, und die Seite sagt bei 0:30: „MIDI-Regler 1 nach oben | die Striche zittern, gleitend über 0,2 s“.

**Antworten.**

- **A (Empfehlung) Der ganze Bereich in `t` Sekunden.** Mit `:slew t` ändert sich der Wert, den `show` sendet, je Sekunde um höchstens die Breite von `:range` geteilt durch `t`. Ohne `:range` ist `:slew` ein Fehler (`E-QUELLE-02`).
- **B `t` je Sekunde.** Der Wert ändert sich je Sekunde um höchstens `t`. `:slew` braucht keinen `:range`.

Unter beiden Antworten rückt der Wert in jedem Tick von `show` auf den Wert des Faders zu, begrenzt auf den `:range`, und erreicht ihn genau, wenn der Rest höchstens ein Schritt ist; gerechnet wird in `Float` wie in Fuga ([[NUM-11]]).

**Am Programm der Bühne.** Bei 0:30 schiebt der Regler `wobble` von 0 auf 1; `main` lässt die Striche damit zittern (Zeile 59).

| | Schritt je Tick von `show` | `wobble` erreicht 1 |
| --- | --- | --- |
| A | 1/(0,2 · 120) = 0.0416666679084301 | nach 24 Ticks, 0,2 s |
| B | 0,2/120 = 0.0016666667070239782 | nach rund 600 Ticks, 5 s |

**Beispiel unter A**, mit dem Drehbuch aus T1:

```fuga
(Control wackeln :default 0.0 :range [0 1] :slew 0.2)
(defisland licht :tick 120 (control wackeln))
;; @ 1 wackeln 1.0
```

`licht` gibt in Tick 0 und 1 den Wert 0.0, in Tick 2 0.0416666679084301, in Tick 3 0.0833333358168602 und ab Tick 25 1.0. Gerechnet mit `float32` aus numpy, Schritt für Schritt wie oben.

**Grund für A.** Die Seite SZ-16 sagt 0,2 s, und so liest sich die Zahl neben `:range [0 1]`. W9 Nr. 3 rechnet das Gewicht von `xfade :time t` ebenso: „jedes Gewicht läuft mit 1/t auf 1“. Die Schreibweise `6dB/s` aus der Recherche trägt eine Einheit, die Fuga nicht hat.

**Abhängigkeit.** Ob `0.2` eine Zahl bleibt oder `(seconds 0.2)` heißen muss, entscheidet die Karte der Bibliothek zur Zeit. An der Bedeutung von A oder B ändert das nichts.

**Nicht auf der Karte.** Eine dritte Lesart, „jede Änderung dauert `t` Sekunden, gleich wie groß“, gibt in SZ-16 dasselbe wie A, weil der Regler den ganzen Weg geht; sie trennt sich von A erst bei einem halben Weg. Ich empfehle A; dein Merge entscheidet es. Glätten mit einer Zeitkonstante schließt [[PORT-28]] nicht aus, weil `:slew` geschrieben ist, aber keine Quelle liest `:slew` so.

### F5 Das Drehbuch ist im Modell die ganze Außenwelt (Wurzel)

**Warum es offen ist.** J1 verlangt, dass das Modell `strokes` „aus dem Drehbuch“ rechnet. Was außerhalb der Islands geschieht, kennt das Modell nicht: Geräte, das Pult, Cues, Presets und Bindings. NE 8.2 hat den Trockenlauf „nach Drehbuch“ entschieden und die Form eines Drehbuchs an NM und NI gegeben.

**Antworten.**

- **A (Empfehlung) Das Drehbuch ist eine Aufzeichnung von Hand.** Im Modell geschieht außerhalb der Islands nur, was das Drehbuch eines Beispiels schreibt: was ein Gerät liefert, wohin ein Fader geht, was `show` mit `Send` schickt, wann ein Trigger auslöst. Was es nicht schreibt, geschieht nicht. `show` rechnet ihre Controls aus den Fadern des Drehbuchs, ihrem `:default`, `:range` und `:slew`. Cues, Presets und Bindings rechnet das Modell nicht; nach B2 Regel 4 werden ihre Aktionen „nur durch ein Bedien-Event scharf“, und ein `Go` kennt das Modell nicht. Ein Drehbuch schreibt deshalb, was ein Cue tut, als `Send` und als Fader. Die Schreibweise ist ein Werkzeug (T1) und sagt nichts über die Form des Drehbuchs in Fuga (NM, NI).
- **B Erst das Drehbuch in Fuga.** J1 wartet, bis NM und NI die Form des Drehbuchs als Fuga entschieden haben.

**Grund für A.** So rechnet ein Replay nach `kern.md` 7 Nr. 6: Das Journal trägt „Werte und Events von Geräten“, und das Programm rechnet daraus. ADR-0053 Satz 5 nennt den „Eingang, der aufgezeichnet wird“. Unter B gibt es J1 erst nach einem Paket, das noch niemand geplant hat.

**Folgen.** Eine Blende über 8 s, wie Cue 2 sie macht, schreibt ein Drehbuch nicht Tick für Tick; das bringt die Show-Engine. Für J1 braucht es sie nicht, weil `world` nur `brush-color` liest, und das bewegt in SZ-16 nichts. Für J2 liest `main` `wobble`, `hue` und `dissolve`; dann braucht es die Show-Engine oder ein Drehbuch mit vielen Zeilen.

## Kleine Fragen

Keine bekommt eine Karte; jede nennt ihr Vorbild.

**P1 Wann ein Event eines Geräts ankommt.** Empfehlung: Ein Event oder Wert eines Geräts trägt die Zeit, zu der das Gerät es liefert, und wird zugestellt wie eine Nachricht: an den ersten Tick des Empfängers nach dieser Zeit, der noch nicht gerechnet ist. Vorbild: [[ISLAND-03]] und `kern.md` 7 Nr. 6, dessen Nachtrag „Werte und Events von Geräten“ mit der Zustellung ins Journal schreibt. Satz N5. Beispiel: das erste unter F1.

**P2 Ein Eingang ohne `:from`.** Empfehlung: Er liest, was die Show mit `Send` an ihn schickt, und ihr Absender ist `show`. Ein `Send` an einen Eingang mit `:from` prüft das Paket der Show-Engine, das Cues prüft. Vorbild: B2, „`:then [(Send world cmd (Clear))]` im Projekt leert die Leinwand“; SZ-16 schreibt dazu `(cmd (Events CanvasCmd))` ohne `:from`. Satz N7.

```fuga
(defenum Befehl (Leeren))
(defisland welt :tick 120
  :in [(cmd (Events Befehl))]
  (let [z (+ (prev z 0) (count cmd))] z))
;; @ 1 welt cmd (Leeren)
;; @ 1 welt cmd (Leeren)
```

`welt` gibt in den Ticks 0 bis 3: 0, 0, 2, 2. Ohne Drehbuch kommt nichts an, und ein Wert-Eingang liest sein `:init` ([[PORT-06]]).

**P3 Ein Control ohne `:default`.** Empfehlung: `show` sendet für ein solches Control nichts, bis sein Fader einen Wert hat. Vorbild: [[PORT-30]] sagt, was vor der ersten Nachricht gilt, und F5 A sagt, dass ohne Zeile im Drehbuch nichts geschieht. Satz N8.

```fuga
(Control c)
(defisland licht :tick 120 (control c :init 0.25))
;; @ 2 c 0.5
```

`licht` gibt in den Ticks 0 bis 3: 0.25, 0.25, 0.25, 0.5. Ohne `:init` am Leser bleibt es `E-PORT-02` ([[PORT-30]]).

**P4 `:range [lo hi]`.** Empfehlung: Die Grenzen haben den Typ des `:default`; `show` sendet nie einen Wert unter `lo` oder über `hi` und setzt einen Wert des Faders, der darunter oder darüber liegt, auf die Grenze. Liegt `:default` außerhalb oder ist `lo` größer als `hi`, meldet der Prüfer `E-QUELLE-01`. Vorbild: `ne-abschluss.md` 6.2, Teil A: „Dagegen stehen: an der Quelle ein gültiger Bereich (an NJ: `:range` gibt es an `Control`)“, und NG: „Eine Quelle liefert einen gültigen Wert … in ihrer deklarierten Größe“. Im Korpus liegt kein `:default` außerhalb seines Bereichs. Sätze N9 bis N12.

```fuga
(Control hell :default 0.5 :range [0 1])
(defisland licht :tick 120 (control hell))
;; @ 1 hell 1.5
```

`licht` gibt in den Ticks 0 bis 3: 0.5, 0.5, 1.0, 1.0. Nach [[NUM-08]] sind `0` und `1` hier `Float`.

```fuga
(Control hell :default 1.5 :range [0 1])
```

`E-QUELLE-01` in Zeile 1. Ebenso `(Control hell :default 0.5 :range [1 0])`. `(Control hell :default 0.5 :range ["a" 1])` ist `E-TYP-09`.

**P5 `:owner`.** Empfehlung: `:owner` ändert nichts an dem, was ein Programm rechnet; wer das Control bewegen darf, sagt NK. Hinter `:owner` steht ein Schlüsselwort; eine andere Form, etwa der Name `betreiber` im alten 12-kunde, hält am Kasten `show-engine` an ([[63-transitions]]). Vorbild: [[PORT-24]] (die Show-Engine rechnet Controls; wer sie bedient, gehört ihr). Satz N16.

```fuga
(Control farbe :default 0.5 :owner :painter)
(control farbe)
```

Werte 0.5, 0.5, 0.5, wie ohne `:owner`.

**P6 Trigger und `fired?`.** Empfehlung: Ein Trigger ist ein Ausgang von `show` vom Typ `(Events Unit)`, der in jedem Tick von `show`, in dem er auslöst, ein Event trägt, bei zweimal zwei. `(fired? t)` ist in einem Tick wahr, wenn ihm mindestens ein Event von `t` zugestellt ist. `fired?` liest Events, also gilt [[EVERY-09]]. Nennt `fired?` keinen Trigger oder `control` kein Control, meldet der Prüfer `E-QUELLE-03`. Vorbild: N35.2 im Korpus („Ausloeser ist kein Control mit Wert, sondern ein Ereignis“), `kern.md` 1.5 (der Auslöser ist ein `Trigger`) und der Kommentar in SZ-01 Zeile 12: „Taste am Pult: einen Tick lang wahr“. Sätze N17 bis N19.

```fuga
(Trigger leeren)
(defisland w :tick 120 (if (fired? leeren) 1 0))
;; @ 1 leeren
;; @ 1 leeren
```

`w` gibt in den Ticks 0 bis 3: 0, 0, 1, 0. Gelesen in `main` mit 60 Hz: 0, 1, 0.

```fuga
(Trigger leeren)
(every-when true (fired? leeren))
```

`E-TAKT-01` in Zeile 2.

```fuga
(Control hell :default 0.5)
(fired? hell)
```

`E-QUELLE-03` in Zeile 2.

**P7 Was am Kasten `sources` bleibt.** Empfehlung: Der Kasten bleibt für das Paket Geräte: andere Arten von Geräten als `Pen`, ein Name hinter `:from` oder `port`, den das Programm nicht deklariert, eine Deklaration, die kein Gerät ist, als Quelle (`:from sichern` mit einem Trigger, [[EFFECT-04]]), `:to`, `:on` und ein `send` an eine Deklaration. Grund: Ein Fehler für eine Quelle, die es nicht gibt, wie [[PORT-15]] ihn für Ziele hat, läge nahe; aber 16 entschiedene Beispiele lesen mit `(port stift pen)` oder `(port midi noten)` eine Quelle von außen, die sie nicht deklarieren, und hätten dann einen Fehler (unter anderem [[EACH-03]], [[EACH-30]] bis [[EACH-39]], [[COLL-21]], [[PORT-18]], [[PORT-19]]). Das entscheidet besser das Paket Geräte, das ihnen Geräte geben kann.

**P8 Die Angaben einer Geräte-Deklaration.** Empfehlung: Das Modell liest von `(Pen name angaben…)` den Namen und die Art; jede Angabe hält am Kasten `sources` an. Vorbild: `kern.md` 1.4, Nachtrag: Angaben, „die nur den Host betreffen“; was `:filter` und `:fit` tun, ist geschehen, bevor das Event geliefert wird.

## Fragen an die Werkzeuge

Sie sagen nichts über Fuga; sie legen fest, wie das Modell zeigt, was die Regeln sagen. Sie werden die Entscheidung ADR-0091 (Bereich Werkzeuge). Keine bekommt eine Karte.

**T1 Wie ein Beispiel ein Drehbuch schreibt.** Empfehlung: als Kommentarzeilen im Text des Programms, in einem ` ```fuga `-Block, im Text eines ` ```pycon `-Beispiels und in einer Datei des Korpus. Eine Zeile beginnt mit `;; @ k`; `k` zählt die Ticks von `show`, also Schritte von 1/120 s ab 0 ([[PORT-27]]), und wächst von Zeile zu Zeile oder bleibt gleich. Was danach steht, sagt das erste Wort:

| Zeile | heißt |
| --- | --- |
| `;; @ k g n v` | das Gerät `g` liefert `v` an seinem Ausgang `n` |
| `;; @ k i p v` | `show` schickt `v` an den Eingang `p` der Island `i` (ohne `:from`) |
| `;; @ k c v` | der Fader des Controls `c` steht ab Tick `k` auf `v` |
| `;; @ k t` | der Trigger `t` löst in Tick `k` aus |

`v` ist ein Ausdruck in Fuga, umgebungsfrei wie ein `:init` ([[PORT-22]]), mit den Definitionen des Programms. Zeilen mit demselben `k` gelten in der Folge, in der sie stehen. Ein Wort, das kein Gerät, keine Island, kein Control und kein Trigger des Programms ist, ein Wert, der nicht endlich ist, ein `k`, das kleiner ist als das vorige, und eine Zeile in einem Block mit Trennzeilen nach ADR-0076 (PR 211) lehnt das Werkzeug ab; `check` meldet dann `CRASH`. Der Selbsttest baut dazu den Fehler `;; @ 1 nirgends 1.0`. Die Fader-Zeile sagt dasselbe wie `faders=` an `island_values`, das bleibt. Grund: So steht das Drehbuch neben dem Programm, das es treibt; `risk` sieht es, weil es im Text des Programms steht ([[ADR-0033]]); und es geht wie die Trennzeilen von ADR-0076 (PR 211) in einem Kommentar, ohne dass Fuga sich ändert.

**T2 Der Treiber des Korpus urteilt je Island.** Empfehlung: Hat eine Datei des Korpus ein Drehbuch, meldet der Treiber für jede Island, ob sie bestimmt ist. Eine Island ist bestimmt, wenn der Prüfer im Programm keinen Fehler findet und weder ihr Lauf noch der Prüfer an etwas anhält, das sie rechnet oder liest: ihr Körper und Kopf, die Operatoren, die sie aufruft, die Typen darin, der `:default` der Controls, die sie liest, und die Islands, deren Ausgänge sie liest. Die Angaben eines Geräts (P8), `Venue`, `Output`, `Presets`, `Cues` und `Bindings` zählen nicht (F5). Gerechnet werden nur die Islands, die sie liest, bis zu ihrem ersten Tick nach der letzten Zeile des Drehbuchs. Für SZ-16 hieße das: `world` bestimmt, `main` nicht (sie hält an `paper-grain`). Der Selbsttest baut dazu den Fehler, dass der Treiber einen Halt in einem Operator übersieht, den die Island aufruft. Grund: J1 fragt nach `world`, und `main` hält noch lange an der Bibliothek 2 und am Zeichnen.

**T3 Wie lange ein Lauf nach Drehbuch rechnet.** Gemessen am 17.12.2026 auf c3e60c2 mit `island_values` für eine Island mit 120 Hz, die ein Control von vier liest: 500 Ticks 1,9 s, 1000 Ticks 14,7 s, 2000 Ticks 114,8 s. Die Zeit wächst etwa mit der dritten Potenz; `show` legt in jedem Tick für jedes Control eine Nachricht ab, und jeder Tick sucht durch alle. 2:30 von SZ-16 sind 18 000 Ticks. Empfehlung: Der Bau macht die Zustellung im Modell proportional zu den Nachrichten, etwa indem `show` ein Control nur dann sendet, wenn sich sein Wert ändert, und jede Island nur die Nachrichten an sie sieht. Das ändert kein Urteil: Ein Leser mit `:latest` liest dasselbe, `:read :all` an einem Control hält an [[NR-75]], und `:interpolated` hält an `library`. Ziel: SZ-16 bis 2:30 in unter einer Minute. Geht das nicht, schreibt die Datei von SZ-16 ihr Drehbuch in derselben Folge mit kürzeren Abständen, und die Seite sagt das.

## Folgerungen zum Bestätigen

- **Z1 Controls und Trigger über `show`.** `(port show c)` und `(c Typ :from show)` lesen das Control `c` wie `(control c)` ([[PORT-24]], [[PORT-26]]); `(port show t)` liest die Events des Triggers `t`. Ein `(control c)` ohne Deklaration ist `E-QUELLE-03` (N19), außer ein Modul außerhalb des Programms kann `c` bringen; dann hält es am Kasten `library-modules` in [[70-modules]] an, wie ein Ziel in [[61-ports]].
- **Z2 `fired?` im Körper eines `every-when`** ist `E-TAKT-01` nach [[EVERY-09]]. Im Korpus steht kein `fired?` dort.
- **Z3 SZ-16 verliert Zeile 11.** Unter jeder Antwort zu K1 (F2, Folgen). Die Seite SZ-16 nennt dann vier Änderungen gegenüber 01-julia statt drei.
- **Z4 15-strich-leben bleibt.** Es liest `:from tablet`, das es nicht deklariert, und hält am Kasten `library-modules` an, weil es Module von außerhalb nennt. Deklarierte es `(Pen tablet)`, wäre sein eigenes `PenEvent` ein anderer Typ als der des Ausgangs `pen` ([[MOD-04]], [[PORT-17]]).
- **Z5 Die Angaben eines Controls.** [[ADR-0056]] F6 Folge 3 („alles andere hält am Kasten `library`“) gilt nicht mehr für `:range`, `:slew` und `:owner`. Jede andere Angabe (`:persist`, `:combine`, `:release`, `:limit` und was die Show-Engine bringt) hält am Kasten `show-engine` an. `:persist` gehört dem Paket Speichern und Laden.
- **Z6 Cues tun im Modell nichts.** Nach F5 und B2 Regel 4 schreibt ein Drehbuch die Aktionen eines Cues selbst. Für SZ-16 heißt das: Die Zeile `;; @ 16800 world cmd (Clear)` steht für Cue 3 nach seiner Blende.
- **Z7 Keine Quelle liefert NaN.** Im Modell trägt das T1: Ein Wert des Drehbuchs, der nicht endlich ist, wird abgelehnt, und `show` sendet nur Werte des Drehbuchs und `:default`.
- **Z8 Fünf entschiedene Beispiele bekommen ein Ergebnis**, ein entworfenes einen Fehler (Tabelle unter „Was der Bau an entschiedenen Regeln ändert“).

## Neuer Wortlaut

Diese Sätze stehen in keinem entschiedenen Text; sie werden mit deinem Merge entschieden. Die Nummern der Regeln vergibt der Bau im neuen Kapitel 72-sources (Präfix `SRC`).

- **N1 (F1)** „Ein Gerät hat benannte Ausgänge; welche und mit welchem Typ, sagt seine Art.“
- **N2 (F1)** „Ein Eingang `(n Typ :from g)` liest den Ausgang `n` des Geräts `g`, und `(port g n)` liest ihn ebenso; hat `g` keinen, meldet der Prüfer `E-PORT-03`.“
- **N3 (F1)** „Ein Gerät der Art `Pen` hat einen Ausgang `pen` vom Typ `(Events PenEvent)`.“
- **N4 (F2, K1 A)** „Für jeden Strich liefert `Pen` ein Event `(Committed s)`, wenn der Stift sich hebt, und `s` trägt den ganzen Strich.“ Unter B: „Während der Stift zeichnet, liefert `Pen` jedes fertige Stück eines Strichs als `(Committed s)`, alle Stücke eines Strichs mit derselben `StrokeId`.“
- **N5 (P1)** „Ein Event oder Wert eines Geräts trägt die Zeit, zu der das Gerät es liefert, und wird zugestellt wie eine Nachricht.“
- **N6 (F3, K2 A)** „Geräte stehen in der Folge von ISLAND-08 wie Islands, nach ihrem Namen.“ Unter B siehe F3.
- **N7 (P2)** „Ein Eingang ohne `:from` liest, was die Show mit `Send` an ihn schickt; ihr Absender ist `show`.“
- **N8 (P3)** „Für ein Control ohne `:default` sendet `show` nichts, bis sein Fader einen Wert hat.“
- **N9 (P4)** „Die Grenzen von `:range` haben den Typ des `:default`.“
- **N10 (P4)** „`show` sendet von einem Control mit `:range [lo hi]` keinen Wert unter `lo` oder über `hi`; einen Wert des Faders darunter oder darüber setzt es auf die Grenze.“
- **N11 (P4)** „Liegt der `:default` eines Controls außerhalb seines `:range`, meldet der Prüfer `E-QUELLE-01`.“
- **N12 (P4)** „Ist bei `:range [lo hi]` `lo` größer als `hi`, meldet der Prüfer `E-QUELLE-01`.“
- **N13 (F4, K3 A)** „Mit `:slew t` ändert sich der Wert, den `show` von einem Control sendet, je Sekunde um höchstens die Breite seines `:range` geteilt durch `t`.“ Unter B: „… je Sekunde um höchstens `t`.“
- **N14 (F4)** „Steht `:slew` ohne `:range` oder ist `t` nicht größer als 0, meldet der Prüfer `E-QUELLE-02`.“ Unter B ohne „ohne `:range` oder“.
- **N16 (P5)** „`:owner` ändert nichts an dem, was ein Programm rechnet.“
- **N17 (P6)** „Ein Trigger ist ein Ausgang von `show` vom Typ `(Events Unit)`, der in jedem Tick von `show` ein Event trägt, so oft er in ihm auslöst.“
- **N18 (P6)** „`(fired? t)` ist in einem Tick wahr, wenn ihm mindestens ein Event des Triggers `t` zugestellt ist, und sonst falsch.“
- **N19 (P6)** „Nennt `fired?` keinen Trigger oder `control` kein Control, meldet der Prüfer `E-QUELLE-03`.“

N15 gibt es nicht: Ein Satz, dass `:slew` nach `:range` wirkt, ist überflüssig, weil beide Folgen dasselbe ergeben, solange der `:default` im Bereich liegt (N11).

## Beispiele zu den Sätzen

Die Beispiele stehen bei den Punkten oben; hier, welcher Satz welche hat. Alle sind von Hand gerechnet. Nach dem Bau rechnet das Modell sie; die mit `use core input` erst, wenn Bibliothek Teil 1 die Module bringt.

| Satz | Beispiele | Ergebnis |
| --- | --- | --- |
| N1 bis N3, N5 | F1, erstes Beispiel | 0, 0, 0, 1, 1 |
| N2 | F1, zweites Beispiel | `E-PORT-03` in Zeile 4 |
| N4 | F2, Tabelle | A: ein Strich ab Tick 1261; B: fünf Einträge |
| N6 | F3, Tabelle | A: leer; als `tablett`: ein Strich |
| N7 | P2 | 0, 0, 2, 2 |
| N8 | P3 | 0.25, 0.25, 0.25, 0.5 |
| N9, N11, N12 | P4, zweites Beispiel und die beiden danach | `E-QUELLE-01`, `E-QUELLE-01`, `E-TYP-09` |
| N10 | P4, erstes Beispiel | 0.5, 0.5, 1.0, 1.0 |
| N13 | F4, Beispiel | 0.0, 0.0, 0.0416666679084301, 0.0833333358168602, …, ab Tick 25 1.0 |
| N14 | `(Control w :default 0.0 :slew 0.2)` | `E-QUELLE-02` in Zeile 1 (unter A); `(Control w :default 0.0 :range [0 1] :slew 0)`: `E-QUELLE-02` |
| N16 | P5 | 0.5, 0.5, 0.5 |
| N17, N18 | P6, erstes Beispiel | 0, 0, 1, 0 |
| N19 | P6, drittes Beispiel | `E-QUELLE-03` in Zeile 2 |

**SZ-16 nach Drehbuch (J1).** Das Drehbuch der Seite SZ-16 in Zeilen nach T1 (Zeiten mal 120; die Kurven `k1`, `k2`, `k3` schreibt die Bibliothek):

```fuga
;; @ 1200 huion pen (Committed (PenStroke :id (StrokeId 1) :curve k1 :width 2.0))
;; @ 2400 huion pen (Committed (PenStroke :id (StrokeId 2) :curve k2 :width 2.0))
;; @ 3600 wobble 1.0
;; @ 16800 world cmd (Clear)
;; @ 18000 huion pen (Committed (PenStroke :id (StrokeId 3) :curve k3 :width 2.0))
```

Unter K1 A, von Hand aus Zeile 33 bis 51 von SZ-16: `strokes` ist bis Tick 1200 leer, ab Tick 1201 Strich 1, ab Tick 2401 die Striche 1 und 2, ab Tick 16801 leer, ab Tick 18001 Strich 3. Jeder Strich hat die Farbe `(rgb 1 1 1)` (der `:default` von `brush-color`; nichts bewegt es) und `:born` gleich `now` im Tick, in dem er ankommt. Die Zeile für `wobble` ändert an `world` nichts. Cue 1 und Cue 2 schreibt das Drehbuch nicht, weil sie an `world` nichts ändern.

## Was der Bau an entschiedenen Regeln ändert

| Regel | Beispiel | heute | nach dem Bau |
| --- | --- | --- | --- |
| [[PORT-07]] (decided) | `(defisland a :tick 60 :in [(x Int :init 0)] :out [(n Int :init 0)] (send x -> n)) (port a n)` | hält am Kasten `sources` | Werte 0, 0, 0 |
| [[PORT-07]] (decided) | `(defisland a :tick 60 :in [(e (Events Int))] :out [(n Int :init 0)] (send (count e) -> n)) (port a n)` | hält am Kasten `sources` | Werte 0, 0, 0 |
| [[PORT-29]] (decided) | `(Control helligkeit :default 0.8 :range [0 1]) (control helligkeit)` | hält am Kasten `library` | Werte 0.800000011920929, 0.800000011920929, 0.800000011920929 |
| [[PORT-30]] (decided) | `(Control c) (control c :init 0.5)` | hält am Kasten `sources` | Werte 0.5, 0.5, 0.5 |
| [[MOD-27]] (decided) | `(module haupt :private [helligkeit]) (Control helligkeit) 1` | hält am Kasten `sources` | Werte 1, 1, 1 |

Dazu, ohne entschiedene Regel: In [[61-ports]] wird `(control c)` ohne Deklaration `E-QUELLE-03` in Zeile 1, und der Text des Kastens `sources` wird schmaler (P7). Der Text unter „Modell“ in [[PORT-24]] („`show` sendet in jedem ihrer Ticks jedes Control“) ändert sich mit T3 und P3. Alle Beispiele, die heute mit `open=sources` an einer Quelle von außen halten, halten dort weiter (P7). Die Beispiele von [[EFFECT-04]] (proposed) ändern sich nicht.

## Neue Codes

| Code | Art | Satz |
| --- | --- | --- |
| `E-QUELLE-01` | Fehler | N11, N12 (`:range`) |
| `E-QUELLE-02` | Fehler | N14 (`:slew`) |
| `E-QUELLE-03` | Fehler | N19 (`fired?` und `control`) |

`W-HINWEIS-15` braucht das Paket nicht. Eine neue Frage (NR-69) auch nicht.

## Nicht in diesem Paket

| Was | wohin | warum |
| --- | --- | --- |
| andere Arten von Geräten und ihre Ausgänge; Angaben von `Pen`, `Venue`, `Output`; `:to`, `:on`; `send` an Geräte; eine Quelle, die das Programm nicht deklariert | Paket Geräte; Kasten `sources` | P7, P8 |
| Cues, Presets, Bindings, Arbitration, `:combine`, `:release`, `:limit`, Gewichte eines Enum-Controls; ob `:default` Pflicht ist | Paket Show-Engine (NK); Kasten `show-engine` | F5, Z5 |
| `:persist` | Speichern und Laden (PR 211) | Z5 |
| Module der Bibliothek, `Vec2`, `StrokeId`, `(Curve T)`, `now`, Schreibweise der Zeit, `merge`, `remove-where`, `rgb` | Bibliothek Teil 1 | Grenze oben |
| Status einer Quelle (`ok?`, `ready?`, Alter), `:else` an einer Quelle | NG, Paket Geräte | braucht Geräte, die ausfallen |
| Events, während die Sitzung angehalten ist; aufgezeichnete Eingänge; `record` | NG, NE 8.1 und 8.2 | kein Programm der Bühne braucht es für J1 |
| die Form des Drehbuchs in Fuga, sein Verhältnis zu `Test`, Schritte mit Bedingung | NM, NI | F5 |
| Raten beim Senden; ob für einen Port gerechnet wird, den niemand liest; eine Quelle sagt, wann sie neu geliefert hat | NG; das Paket Inkrementelles Rechnen (PR 247) nennt sie ebenso nicht als seine | kein Programm von J1 braucht es |
| die Ports von `system`, `emit`; was `show` als Nachricht annimmt | NG; Kasten `builtin-targets` | nicht für J1 |
| eine Form für das Lesen (K22), Vollständigkeit des Kopfs (K12), K10 | NG | nicht für J1 |
| wer den `:default` auswertet ([[NR-73]]); `:read :all` an einem Control ([[NR-75]]) | offene Fragen | bleiben offen; T3 ändert nichts daran |

## Überschneidungen mit offenen Pull Requests

- **Speichern und Laden (PR 211).** Es ändert [[61-ports]], [[PORT-22]], [[60-islands]] und `90-program` und bringt die Trennzeilen `;; ===` von ADR-0076 (PR 211). T1 lehnt Drehbuch-Zeilen in einem Block mit Trennzeilen ab, bis ein Beispiel beides braucht. `:persist` an einem Control gehört dorthin.
- **Reparaturen (PR 245).** Es gibt [[ISLAND-03]], [[PORT-06]], [[PORT-10]] und [[PORT-28]] einen neuen Wortlaut mit derselben Bedeutung. Wer als zweiter baut, zitiert den neuen.
- **Inkrementelles Rechnen (PR 247).** Es nennt Raten beim Senden und „eine Quelle sagt, wann sie neu geliefert hat“ als Sache von NG; dieses Paket nimmt sie nicht (oben). Ein Gerät liefert im Modell nur, was das Drehbuch schreibt; was das für „neu geliefert“ heißt, sagt jenes Paket.
- **Kern-Verweise (PR 221).** Keine Berührung mit den Sätzen dieses Pakets.
- **Bibliothek Teil 1 (noch ohne PR).** Ids abgesprochen: dort ADR-0088 und ADR-0089, Kapitel 73-library und 74-time, NR-68, `E-BIB-01`; hier ADR-0090 und ADR-0091, Kapitel 72-sources, `E-QUELLE-01` bis `-03`. J1 braucht beide Pakete gebaut; wer als zweiter baut, schreibt das Drehbuch in die Datei von SZ-16 und zeigt J1 (T2).

## Belege

- `python model/spec.py run` auf c3e60c2 für `docs/brainstorming/korpus/neu/SZ-16-malen-mit-dem-tablett.fuga`: 34 Halte, darunter die beiden `sources`-Halte an Zeile 34 und 35 und vier an den Angaben der Controls.
- Die Laufzeit in T3: `island_values` mit vier Controls und einer Island mit 120 Hz, 500, 1000 und 2000 Ticks, am 17.12.2026 in diesem Container.
- Die Schritte von `:slew` in F4: mit `numpy.float32`, Schritt 1/(0,2 · 120) gleich 0.0416666679084301, 24 Schritte bis 1.0; unter B 0.0016666667070239782.
- Beispiele, die heute mit `open=sources` anhalten: 27 in entschiedenen Regeln von [[48-for-each]], [[64-collections]], [[61-ports]] und [[70-modules]]; davon lesen 16 eine Quelle, die sie nicht deklarieren, und 4 bekommen nach dem Bau Werte (Tabelle oben). Dazu drei im Text der Kapitel [[20-expressions]] und [[61-ports]] und zwei in [[PURE-14]] (proposed).
- `kern.md` 1.4, 1.5, 7 Nr. 6 bis 9 und 12, 10.3 (NG, NK, NM, NE); `korpus/befunde.md` B2, W9, N35.2; `ne-abschluss.md` 6.2 Teil A, 8.2; `spec-v0.2.md`, Werte im Live-Betrieb; `blueprint-v4.md`, Stiftschicht; `research/research-showcontrol.md` zu `:slew`; `plan-durchsicht-2026-12-15.md` 2.2 und 3.3; Seite SZ-16 und ihre Datei im Korpus; SZ-01 Zeile 12; 15-strich-leben; abend-welt.

## Was danach passiert

Sagst du, dass du bereit bist, kommen die drei Karten nacheinander: K1, K3, dann K2. Dann baut der Pull Request: ADR-0090 mit jedem Punkt einzeln, ADR-0091 mit T1 bis T3, das Kapitel 72-sources mit den Sätzen N1 bis N19, die drei Codes, den Code im Modell und einen Review mit frischem Kontext. Gemergt wird nur auf dein „merge PR n“.
