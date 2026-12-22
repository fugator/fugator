# Native Operatoren: Fragen zum Entscheiden

Paket Native Operatoren, [Issue #413](https://github.com/fugator/fugator/issues/413). Stand vor der ersten Karte: 22.12.2026, geprüft an `main` bei bc2cdbd. Ab der ersten Karte kommt nur noch am Ende etwas dazu, als Nachtrag mit Datum und Uhrzeit (ADR-0043 Satz 5).

## Kurz

1. Ein nativer Operator ist ein Baustein, der nicht in Fuga geschrieben ist, sondern in Rust oder einer anderen Sprache. Der erste ist `delay`: Er gibt einen Wert von früher, etwa das Kamerabild von vor einer Sekunde.
2. Drei Punkte bekommen eine Karte: ob `delay` in Sekunden oder in Ticks zählt (Karte 1), ob ein Regler die Zeit stellen darf (Karte 2), und wer am Anfang native Operatoren schreiben darf (Karte 3). Bei jedem empfehle ich A.
3. Das meiste ist entschieden: wann eine Instanz entsteht, neu beginnt und verschwindet, was nach einem Abbruch gilt, und was in einer exakten Island erlaubt ist. Hier kommen die Wörter dazu, mit denen ein nativer Operator das von sich sagt, und die genaue Bedeutung von `delay`.
4. Ohne Karte entscheidet dein Merge 5 Wurzeln und Konflikte, 8 kleine Fragen und 6 Folgerungen. 41 Sätze kommen neu dazu; ihr Wortlaut steht am Ende.

## Worum es geht

**Umfang.** `kern.md` 4.1 Nr. 9 mit seinen zwei Nachträgen, der einzige Satz aus 4.1, den Pull Request 343 (Kern-Rest) hierher weitergibt, und aus der Liste NJ in `kern.md` 10.3, was Operatoren betrifft. Geräte aus derselben Liste gehören zu Pull Request 403.

**Stand.** Das Modell hält an `delay` und an `defnative` an (Kasten `library`). In `korpus/neu/` schreibt kein Programm eines von beiden; im alten Korpus stehen drei `defnative` in `23-auswege`, und `14-kamera`, `28-ledraum` und `40-modell` brauchen eine Verzögerung.

**So liest du es.** Eine Karte bekommt, was man beim Schreiben oder auf der Bühne spürt, an einem Programm eines Szenarios oder des Korpus (ADR-0079 Satz 1). Alles andere steht hier mit Empfehlung und Grund, Wurzeln und Konflikte in einem eigenen Abschnitt; dein Merge entscheidet es, und die Entscheidung nennt jeden Punkt einzeln (ADR-0047 Satz 4). An P1 zweifle ich, ob man die Antwort spürt; willst du dafür eine Karte, sag es (ADR-0079 Satz 5).

**Wie gerechnet ist.** `delay` lässt sich in Fuga schreiben, aus `prev`, einer Liste und `tick-dt`. Die Folgen in den Tabellen hat das Modell mit diesem Text gerechnet (unter „Belege“). Was der Prüfer zu `delay` und `defnative` meldet, habe ich von Hand aus den Sätzen bestimmt. In den Beispielen ist `t` der Zähler der Ticks, `t (+ (prev t 0) 1)`, also 1 im ersten Tick; `main` hat 60 Ticks je Sekunde, und 0.05 s sind 3 Ticks.

**Zusagen.** [[ZS-10]] (Noch einmal gleich) gilt für `delay` auf das Bit: Es rechnet mit Dauern, also mit ganzen Zahlen, und gibt einen Wert zurück, den es schon gab. [[ZS-26]] bis [[ZS-29]] (Swap und Neustart) gelten für `delay` wie für jede Zelle, weil es nur Werte hält, die auch ein `prev` hielte (W1). Für eine Instanz mit eigenem Speicher gelten sie so weit, wie [[AN-01]] trägt: „Nativer Code hält, was er angibt (rein, deterministisch, Snapshot, klein)“. [[ZS-29]] bekommt damit eine Grenze, die W4 nennt. [[ZS-30]] nimmt nativen Code schon aus, „der sich nicht als deterministisch ausweist“. [[ZS-19]] und [[ZS-25]] berührt das Paket nicht: Nativer Code liest und sendet hier nichts (W5). Drei Empfehlungen verengen oder ändern entschiedenen Text: W2 ändert ein Beispiel von [[PURE-43]], W4 macht eine Ausnahme von [[STORE-23]], und W3 legt „geprüft“ in [[PURE-43]] aus. Heute ist der Pull Request Klasse A, weil er nur dieses Dokument bringt; mit dem Bau wird er Klasse C.

## Einteilung: welche Punkte eine Karte bekommen

| Karte | Frage | Programm von der Bühne | was die Antworten daraus machen | entschiedener Text, den sie berührt |
| --- | --- | --- | --- | --- |
| 1 | Zählt `delay` in Sekunden oder in Ticks? | 14-kamera: das Kamerabild, gemischt mit sich selbst „von vor einer Sekunde“ | A (Sekunden): eine Sekunde an jedem Bildschirm. B (Ticks): eine Sekunde bei 60 Hz, eine halbe bei 120 | keiner; [[INCR-24]] schreibt `(delay 1.0 3)`, was beides sein kann |
| 2 | Darf ein Regler die Zeit von `delay` stellen? | SZ-09: Das Licht kommt zwei Ticks nach dem Bild, und du hältst die Wand zurück, bis beide zusammenpassen | A (ja, mit `:max`): am Regler. B (nur eine Zahl im Text): `E-FORM-03`, und jeder Versuch ist ein Swap | keiner; [[GPU-46]] als Vorbild für A, Pull Request 380 (`:depth`) für B |
| 3 | Wer darf am Anfang native Operatoren schreiben? | 23-auswege: `fft-real` und `lbm-step` in Rust, `barcode` als WASM | A (nur Fugator): alle drei `E-NATIV-01`. B (auch du, Rust): die ersten zwei laufen. C (auch du, WASM): der dritte läuft | v0.2 Kapitel 3 nennt beide Arten, `abgleich.md` stellt sie NJ anheim; das PRD legt WASM hinter das MVP |

Ohne Karte bleiben W1 bis W5, P1 bis P8 und Z1 bis Z6. Kein Programm von der Bühne bekommt unter einer anderen Antwort, die entschiedener Text zulässt, einen anderen Fehler oder zeigt etwas anderes; die Ausnahme ist vielleicht P1.

## Was schon gilt

- **Der Satz.** `kern.md` 4.1 Nr. 9: „Lange Verzögerungen über den nativen Operator `delay`. Native Operatoren haben undurchsichtigen Zustand mit der Schnittstelle anlegen, zurücksetzen, freigeben, Snapshot, wiederherstellen (E1; "übernehmen" kommt mit E18 dazu).“
- **Rückgängig.** Nachtrag 1: „In `:develop` wird eine Instanz ohne Snapshot, deren Node verschwindet, nicht sofort freigegeben, sondern beiseitegelegt; kehrt der Node zurück (Rückgängig, Verschieben), läuft sie weiter.“
- **Abbruch.** Nachtrag 2: „Bricht ein Aufruf ab, ist undurchsichtiger Zustand, der in place geändert wird, unbrauchbar; die Instanz wird nicht mit `zurücksetzen` weiterbenutzt, sondern freigegeben und neu angelegt. Zustand als Wert (der Operator bekommt den alten und gibt den neuen zurück) bleibt heil.“
- **Lieber als Wert.** E18 Regel 6 (`korpus/befunde.md`): „Zustand wenn möglich als gewöhnlicher Wert (dann gelten E16 und E17 ohne Sonderweg).“ Und: „Snapshots tragen die Version des Operators.“
- **Kein Fuga, aber Zustand.** „Zustand hat, was eine Zelle anlegt: `prev`, der gehaltene Wert eines `every-when`, ein `for-each` mit Zustand im Körper, `(entered?)` in einem eigenen Zweig, nativer Zustand.“ ([[PURE-01]]). „Nativer Zustand läuft in jedem Tick seines Kontexts.“ ([[INCR-24]]).
- **Reset.** „In einem Tick mit `c` wahr beginnt aller Zustand im Körper neu, auch in aufgerufenen Operatoren, in den Instanzen eines `for-each` und in nativen Operatoren.“ ([[RESET-02]]).
- **Kreise.** „Bei Kreisen über Operator-Grenzen muss das `prev` oder `readback` am Kreis sichtbar stehen; dass ein Operator innen verzögert, zählt nicht.“ ([[DEFOP-05]]).
- **Angaben.** `kern.md` 9.4: „Am `defop` gibt es zwei Zusagen (`:pure`, `:gpu`); Angaben macht nur nativer Code (Namen: NJ).“ Die Tabelle dort nennt `:state`, `:domain :gpu`, `:deterministic` und `:snapshot`, und ohne Namen: sendet, liest, kann scheitern, Fähigkeiten der Venue, klein.
- **Prüfen.** `nf-abschluss.md` 4: „Für nativen Code gilt, was er angibt; prüfen lässt sich davon nur, was der Compiler sieht.“
- **Scheitern.** `ne-abschluss.md` 3: „native Operatoren können scheitern, wenn sie es nicht ausschließen“.
- **Exakt.** `kern.md` 9.4: In einer `:exact`-Island läuft nativer Code „nur, wenn er sich als deterministisch ausweist, mit Zustand nur mit Snapshot“.
- **GPU.** „Ein nativer Operator pro Element einer GPU-Sammlung ist ein Fehler.“ ([[GPU-35]], `E-GPU-07`).
- **Tauschen.** E19 Regel 14, bestätigt in `nd-abschluss.md`: Rust-Code tauscht man mit einem Neustart, WASM im Lauf.

## Die Fragen mit Karte

### Karte 1: Zählt `delay` in Sekunden oder in Ticks?

**Worum es geht.** `14-kamera` mischt das Kamerabild mit sich selbst „von vor einer Sekunde“. Geschrieben ist es mit `history`, und das zählt Ticks: 30 Plätze sind bei 60 Ticks je Sekunde nur eine halbe Sekunde. Mit `delay` ist es eine Zeile:

```fuga
old  (delay keyed 1.0)                    ; das Bild von vor einer Sekunde
(output main (mix keyed old (control echo)))
```

**A (Empfehlung): Sekunden,** wie bei `smooth`, `:time` und `:for`. `delay` nimmt das Bild, das dieser Zeit am nächsten liegt.

**B: Ticks,** eine ganze Zahl im Text, wie `:depth` an `history` und `:delay` an `readback`.

| Was | A `(delay keyed 1.0)` | B `(delay keyed 60)` |
| --- | --- | --- |
| Bildschirm mit 60 Hz | vor 1 s | vor 1 s |
| derselbe Abend an einem Bildschirm mit 120 Hz | vor 1 s | vor ½ s |
| an einem Projektor mit 24 Hz | vor 1 s | vor 2½ s |
| Der Rechner schafft eine Zeit lang nur jedes zweite Bild | vor 1 s | vor 2 s |
| `(delay t 0.05)` gegen `(delay t 3)`, Ticks 1 bis 8 | 1 1 1 1 2 3 4 5 | 1 1 1 1 2 3 4 5 |
| genau zwei Ticks zurück, um ein `readback … :delay 2` auszugleichen | `(at (history x :depth 3) 2)` | `(delay x 2)` |

**Warum A.** Ein Echo denkt man in Sekunden, und das Programm sieht an jedem Bildschirm gleich aus. Unter B sagt `(delay x n)` nur, was `(at (history x :depth n+1) n)` schon sagt. **Gegenposition.** Mit A trifft man einen bestimmten Tick nur, wenn man die Bildrate kennt: Bei 60 Hz ist `0.02` ein Tick, `0.03` sind zwei. Wer Ticks meint, nimmt `history`.

**Sätze:** N6, N7 (unter B „`(delay x n)` ist der Wert von `x` bei der Aktivierung vor n Aktivierungen, und gab es sie noch nicht, bei der ältesten.“; N9 fällt weg).

### Karte 2: Darf ein Regler die Zeit von `delay` stellen?

**Worum es geht.** In SZ-09 rechnet die GPU ein Bild, und seine mittlere Helligkeit steuert das Licht. Die kommt über `(readback … :delay 2)`, also zwei Ticks nach dem Bild, und das Licht selbst braucht auch noch etwas. Damit Wand und Licht zusammen gehen, hält man die Wand zurück. Um wie viel, sieht man erst im Raum:

```fuga
(Control versatz :default 0.03 :range [0.0 0.2])
(output wand (delay (farbe feld.b) (control versatz) :max 0.2))
```

**A (Empfehlung): ja, wenn `:max` sagt, wie weit es höchstens zurückgeht.** Steht die Zeit als Zahl im Text, braucht es kein `:max`.

**B: nein, die Zeit ist eine Zahl im Text,** wie `:depth` an `history` (Pull Request 380).

| Was | A | B |
| --- | --- | --- |
| die Zeile mit `(control versatz)` | läuft | `E-FORM-03`; es heißt `(delay (farbe feld.b) 0.03)` |
| einstellen im Raum | am Regler, während es läuft | die Zahl im Text ändern, jedes Mal ein Swap |
| Zeit von 3 auf 6 Ticks, ab Tick 9; `x` ist `t`, Ticks 7 bis 13 | 4 5 3 4 5 6 7: Das Bild springt zurück und läuft weiter | 4 5 5 5 5 6 7: Das Bild steht drei Ticks, bis genug da ist |
| Zeit von 6 auf 3 Ticks, ab Tick 9; Ticks 7 bis 11 | 1 2 6 7 8 | 1 2 6 7 8 |
| Speicher für die Bilder in SZ-09 (1024 × 1024, 8 Byte je Texel) | 12 Bilder, rund 100 MB, auch wenn der Regler auf 0 steht | 2 Bilder, rund 17 MB |

**Warum A.** Eine Verzögerung stellt man mit dem Auge oder dem Ohr ein, und dazu ist ein Regler da. `:max` macht den Speicher im Text sichtbar, wie an `iterate`, wenn die Schrittzahl vom Pult kommt ([[GPU-46]]). **Gegenposition.** Man bezahlt den Speicher für das Höchste, was man je einstellt, und lernt eine Angabe mehr. **Nicht zur Wahl** steht ein Regler ohne `:max`: Fugator wüsste nicht, wie viele Bilder es aufheben soll.

Dreht man langsam oder schickt den Regler durch `smooth`, läuft das Bild kurz langsamer oder schneller, wie ein Tonband. Einen eigenen Schalter dafür braucht es nicht. Wählst du auf Karte 1 B, zählen t und `:max` Ticks; an dieser Frage ändert das nichts.

**Sätze:** N10 bis N12 (unter B „In `(delay x t)` ist t eine Zahl im Text, mindestens 0; anderes meldet der Prüfer mit `E-FORM-03`.“; N11 und N12 fallen weg).

### Karte 3: Wer darf am Anfang native Operatoren schreiben?

**Worum es geht.** Manches will man nicht in Fuga schreiben: eine Strömung, eine Fourier-Analyse, einen Strichcode-Leser um eine fremde Bibliothek. `23-auswege` nimmt an, dass jedes Projekt eigenen Code mitbringen kann:

```fuga
(defnative fft-real [(x (Block Float 1024))] -> (Array Complex 513) :crate "fugator-dsp" …)
(defnative barcode [(img (Image Gray8))] -> (List Detection) :wasm "plugins/barcode.wasm" …)
```

**A (Empfehlung): zuerst nur Fugator selbst.** Native Operatoren kommen mit Fugator, `delay` als erster. Wer einen braucht, baut ihn in Fugator ein. Danach kommt WASM für Projekte, danach Rust.

**B: auch du, in Rust.** Der Quelltext liegt im Projekt, und Fugator baut ihn beim Start mit.

**C: auch du, als WASM-Baustein.** Eine fertige Datei liegt im Projekt; WASM ist ein Format, in das sich Rust, C und andere übersetzen lassen, und es läuft abgeschottet.

| Was | A | B | C |
| --- | --- | --- | --- |
| `fft-real` (Rust) | `E-NATIV-01`, bis Fugator ihn mitbringt | läuft | `E-NATIV-01` |
| `lbm-step` (Rust, auf der GPU) | ebenso | läuft | `E-NATIV-01`: WASM kommt nicht an die GPU |
| `barcode` (WASM) | ebenso | `E-NATIV-01` | läuft |
| der Code hat einen schweren Fehler | – | Fugator stürzt ab und startet neu | nur dieser Baustein fällt aus |
| du änderst den Code, während die Show läuft | – | Neustart | ein Swap wie jeder andere |
| was der Rechner in der Show braucht | nichts | Rust, samt Bauzeit beim ersten Start | nichts |

**Warum A.** Der erste Bau braucht keinen fremden Code: Sensor, Mikrofon, Kamera und Licht sind Geräte, keine Operatoren, und das PRD legt WASM hinter das MVP. Die Schreibweise steht mit diesem Paket fest, also ändert sich später kein Programm. **Gegenposition.** Wer eine eigene Bibliothek mitbringt, wartet auf dich oder ändert Fugator selbst. C zuerst wäre auch richtig, wenn fremde Bausteine bald gebraucht werden; es kostet eine zweite Laufzeit in der Engine und eine Entscheidung über eine fremde Crate (ADR-0059 Satz 2).

**Sätze:** N40, N41 (unter B „Ein Projekt darf native Operatoren als Rust-Crate im Quelltext mitbringen.“, unter C „… als WASM-Baustein mitbringen.“). N32 gilt unter jeder Antwort.

## Wurzeln und Konflikte

### W1 `delay` heißt nativ, sein Zustand ist aber ein gewöhnlicher Wert (Konflikt)

**Frage.** `kern.md` 4.1 Nr. 9 nennt `delay` nativ und gibt nativen Operatoren „undurchsichtigen Zustand“. E18 Regel 6 sagt: „Zustand wenn möglich als gewöhnlicher Wert (dann gelten E16 und E17 ohne Sonderweg).“

**Empfehlung.** `delay` hält Werte von `x`, und sonst nichts. Was herauskommt, sagen N6 bis N14, und das Modell rechnet es als Text in Fuga; die Engine darf es als Ring bauen. So hält es Pull Request 380 mit `history`, das `kern.md` K6 ebenfalls „nativ“ nennt. Reset, Swap, Neustart und `:exact` folgen damit aus den Regeln für Zellen. Wo eine Regel „nativ“ sagt, etwa [[GPU-35]], zählt `delay` weiter als nativ (Z2).

**Warum.** Sonst verlöre jedes Echo bei einem Neustart mit `:resume` seinen Inhalt. **Gegenposition.** Der Zustand kann groß sein: eine Sekunde Kamerabild in 1920 × 1080 mit 8 Byte je Texel sind rund 1 GB. Reicht der Speicher nicht, gilt, was `ne-abschluss.md` 6.4 (L2) sagt: Der Ausdruck wartet mit dem Grund und versucht es wieder. Wer sparen will, verzögert die Zahlen, aus denen das Bild gerechnet wird, statt des Bildes.

### W2 Angaben ohne Wert, und ohne Angabe gilt die vorsichtige Lesart (Konflikt)

**Frage.** `23-auswege` schreibt `:pure true`, `:deterministic true`, `:snapshot false`, `:reset true`. „`:pure` steht ohne Wert zwischen Ergebnistyp und Körper, wie `:where`.“ ([[PURE-16]]), dort für den `defop`. Und was gilt, wenn eine Angabe fehlt?

**Empfehlung.** Wie am `defop`: Eine Angabe steht da oder nicht, ohne `true` und `false`. Fehlt sie, gilt das Vorsichtige. So sagt es entschiedener Text schon an vier Stellen (kann scheitern, nicht klein, nicht deterministisch, liest nichts).

| Angabe | sagt | ohne sie | wer es merkt, wenn es nicht stimmt |
| --- | --- | --- | --- |
| `:state :opaque` | merkt sich etwas in eigenem Speicher | merkt sich nichts | niemand (AN-01) |
| `:snapshot` | sein Zustand lässt sich sichern und wiederherstellen | geht nicht; in `:exact` `E-EXAKT-02` | der Test zu AN-01: Snapshot und zurück |
| `:deterministic` | dieselben Eingaben geben dieselben Bits | in `:exact` `E-EXAKT-02` | der Test zu AN-01: zweimal rechnen |
| `:pure` | kein Zustand, keine Wirkung | folgt aus den anderen Angaben | der Prüfer (W3) |
| `:total` | kann nicht scheitern | kann scheitern | die Meldung, wenn er es doch tut |
| `:small` | klein ([[INCR-15]]) | nicht klein | niemand; es kostet nur Zeit |
| `:domain :gpu` | rechnet auf der GPU | auf der CPU | niemand (AN-01) |

**Folge für Entschiedenes.** Das Beispiel in [[PURE-43]] schreibt `:pure true`; es heißt dann `:pure`. Neu sind die Wörter `:total` und `:small`. **Gegenposition.** `:snapshot false` sagt dem Leser, dass jemand daran gedacht hat; ein fehlendes Wort sagt es nicht. Dafür nennt der Fehler in `:exact` es.

**Sätze:** N20 bis N29.

| Programm | ergibt |
| --- | --- |
| F32: `rausche` ohne `:deterministic` in `:exact` | `E-EXAKT-02` am Aufruf |
| F67: `fluss` mit `:state :opaque`, ohne `:snapshot`, in `:exact` | `E-EXAKT-02` am Aufruf |
| `(defnative f [(x Float)] -> Float :crate "a" :symbol "f" :pure true)` | `E-FORM-03` |
| dieselbe Zeile mit `:snapshot` und ohne `:state` | `E-FORM-03` |

### W3 Was an `:pure` geprüft wird (Konflikt)

**Frage.** [[PURE-43]] nennt `:pure` am `defnative` „eine freiwillige, geprüfte Zusage“; `nf-abschluss.md` sagt, prüfen lasse sich „nur, was der Compiler sieht“, und Rust sieht er nicht.

**Empfehlung.** Geprüft wird gegen die anderen Angaben: `:pure` neben `:state` ist `E-REIN-06` an der Definition, wie ein `prev` im Körper eines `defop`. Dass der Code sich daran hält, nimmt [[AN-01]] an. Ohne `:state` ist ein nativer Operator rein, auch wenn er es nicht sagt, denn „Ob ein Operator rein und ob er umgebungsfrei ist, leitet der Compiler ab.“ ([[PURE-39]]).

**Warum.** Beide Sätze gelten dann wörtlich. **Gegenposition.** `:pure` sagt damit nichts Neues; es bleibt ein Wort für den Leser, wie am `defop`.

**Sätze:** N30, N31.

### W4 Ein Neustart mit `:resume`, wenn eine Instanz sich nicht sichern lässt (Konflikt)

**Frage.** „Mit `:resume true` rechnet eine Island nach einem Neustart weiter, als hätte sie nach ihrem letzten gerechneten Tick nicht angehalten.“ ([[STORE-23]]). Eine Instanz ohne `:snapshot` kann das nicht.

**Empfehlung.** Sie beginnt neu, alles andere rechnet weiter, und `check` sagt es vorher mit dem Hinweis `W-NATIV-01`. In einer exakten Island gibt es den Fall nicht (N29).

**Warum.** Die Strömung `lbm-step` beginnt nach einem Neustart von vorn; das ist besser als ein Programm, das deshalb nicht startet. **Gegenposition.** [[STORE-22]] sagt „CPU-Zustand zugesichert“; ein Fehler statt des Hinweises hielte das wörtlich, verböte aber jede fremde Bibliothek mit eigenem Speicher in einer Island, die sich merkt, wo sie war.

**Sätze:** N38, N39.

### W5 Nativer Code liest und sendet nichts (Wurzel)

**Frage.** NJ fragt, ob nativer Code „dort überhaupt etwas lesen darf (Uhr, Datei, Gerät) oder ob das immer eine Deklaration des Hosts ist“. [[EFFECT-01]] kennt daneben einen nativen Operator, „an dem "sendet" angegeben ist“.

**Empfehlung.** Beide Wörter kommen jetzt nicht. Ein nativer Operator bekommt alles als Argument und gibt alles als Ergebnis; Uhr, Datei, Netz und Gerät bleiben Deklarationen des Hosts, und gesendet wird mit `send` im Programm. Damit steht alles, was von außen kommt, im Journal, und ein Replay gibt dasselbe. Entschieden bleibt entschieden: „ohne eigene Angabe liest nativer Code nichts außerhalb seiner Argumente“, und ohne ein Wort für „sendet“ trifft der Satz in [[EFFECT-01]] niemanden. Es braucht keinen neuen Satz.

**Gegenposition.** Eine Bibliothek, die selbst eine Datei öffnet, passt nicht hinein. Sie ist ein Dienst des Hosts, wie die Geräte aus Pull Request 403.

## Kleine Fragen

**P1 Was gibt `delay`, bevor genug Zeit vergangen ist?** Den ältesten Wert, den es gibt; er liegt der gesuchten Zeit am nächsten, N6 sagt es also schon. `14-kamera` zeigt in der ersten Sekunde das erste Bild als Geist im Echo. Bei `history` hast du dieselbe Frage so entschieden („A: Der älteste Wert, den es gibt“, 22.12.2026). Wer am Anfang etwas anderes will, schreibt `if` davor. Hier zweifle ich, ob es eine Karte braucht: Man sieht es, und die Antwort gibt es schon.

**P2 Der nächste Wert, oder der, der mindestens so alt ist?** Der nächste. 0.05 ist als `Float` ein wenig größer als 0.05; „mindestens“ gäbe deshalb 4 Ticks statt 3. Bei Gleichstand gilt der ältere.

**P3 Der Rand.** `(delay x 0)` ist x; ist t negativ, auch, denn die jetzige Aktivierung hat das Alter 0. Ist t NaN, etwa aus 0 geteilt durch 0, ist es x. Eine `Duration` statt der Zahl ist `E-TYP-09`, wie bei `smooth`.

| Programm, Ticks 1 bis 6 | ergibt |
| --- | --- |
| `(delay t 0.0)`, `(delay t -1.0 :max 0.2)` | 1 2 3 4 5 6 |
| `(delay t 0.02)` (1.2 Ticks) | 1 1 2 3 4 5 |
| `(delay t 0.03)` (1.8 Ticks) | 1 1 1 2 3 4 |
| `(delay t z :max 0.05)`, `z` ist 5.0 | 1 1 1 1 2 3 |
| `(delay t -1.0)`, `(delay t z)`, `(delay t 0.1 :max z)` | `E-FORM-03` |

**P4 Ein Wert, der nicht endlich ist.** Er wird nicht aufgehoben, wie in einer Zelle (`kern.md` 4.1 Nr. 8: „Eine Zelle nimmt nichts an, was nicht endlich ist.“); an seiner Stelle gilt der nächste andere. Ist `x` 1, NaN, 3, 4, 5, 6, gibt `(delay x 0.05)` in den Ticks 1 bis 6: 1 1 1 1 1 3. In Tick 5 liegen 1 und 3 gleich weit weg, und der ältere gilt.

**P5 Was sich verzögern lässt.** Alles, was `prev` halten darf, auch ein Bild als Ganzes; ändert sich die Größe des Bildes, wird jedes aufgehobene umgerechnet wie das in einer Zelle ([[RASTER-58]]). `(Events T)` nicht: „Ist `e` in `(prev e start)` vom Typ `(Events T)`, meldet der Prüfer `E-ZUSTAND-01`.“ ([[PREV-13]]). Bei wechselnder Bildrate gäbe der nächste Tick ein Event zweimal oder keinmal. Ein Echo für Tasten schreibt man mit den Tönen, nicht mit den Events.

**P6 Was ein Swap tut, der die Zahl ändert.** `delay` behält, was es hat (N13, N14). Von 3 auf 6 Ticks steht der Wert drei Ticks lang, von 6 auf 3 springt er vor (die Tabelle in Karte 2, Spalte B). Neu beginnen wäre einfacher, aber dann verlöre jede Änderung an der Zahl das ganze Echo.

**P7 Die Schreibweise von `defnative`.** Wie `defop`, ohne Körper. Danach steht, wo der Code liegt: `:crate` und `:symbol`, oder `:wasm` und `:export`, wie in 23. `:reset` und `:capabilities` aus 23 entfallen: Neu beginnen kann jeder (N35), und zu lesen gibt es nichts (W5). Findet Fugator den Code nicht, oder passt er nicht zur Signatur, ist es `E-NATIV-01` an der Definition. Aufgerufen wird wie jeder Operator.

**P8 Fest oder flüchtig.** Ein Swap darf Flüchtiges ohne Rückfrage verlieren ([[SWAP-12]]). Nach B1 Regel 1 folgt die Klasse dem Typ der Zelle: CPU fest, GPU flüchtig. Eine Instanz hat keinen Typ; für sie entscheidet `:domain :gpu`. `lbm-step` ist flüchtig, ein Löser auf der CPU fest.

## Folgerungen

**Z1 Ein Echo mit Rückkopplung braucht ein `prev`.** `(let [y (+ x (* 0.5 (delay y 0.05)))] y)` ist `E-KAUSAL-01` ([[DEFOP-05]]). Es heißt `(delay (prev y 0.0) 0.05)`, und das Echo kommt dann einen Tick später: Ein Schlag 64 in Tick 1 gibt 64 0 0 0 32 0 0 0 16.

**Z2 Wo `delay` nicht stehen darf.** In einem `fn` und in einem Delegate `E-REIN-01`, weil es Zustand hat; im Körper eines `for-each` über Events `E-ZUSTAND-01` ([[EACH-32]]); je Element eines Pools auf der GPU `E-GPU-07` ([[GPU-35]]). In einem `for-each` auf der CPU hat jedes Element sein eigenes.

**Z3 Zeit in einem Zweig.** Ein `delay` in einem Zweig, der pausiert, steht mit ihm; die Pause zählt nicht mit ([[EVERY-13]]). Hängt der Rechner, zählt je Tick höchstens `:max-dt` ([[ISLAND-28]]). Läuft der Zweig in den Ticks 1 bis 5 und ab 9, gibt `(delay t 0.05)` dort 1 1 1 1 2, dann 3 4 5 9 10.

**Z4 Im Körper eines `every-when`.** Dort sieht `delay` nur die Ticks, in denen er läuft. E14 verlangt dafür einen Hinweis: „Lint: `history` oder `delay` im Körper auf einem äußeren Namen.“ Er heißt wie der für `history`, `W-HINWEIS-22` (N18).

**Z5 Funktionen an nativen Operatoren.** NJ: „native Operatoren haben nur reine Funktionen als Slots“. Das gilt schon, denn ein `fn` hat nie Zustand oder eine Wirkung ([[FN-02]]), und ein benannter Operator passt nur, „wenn er rein ist“ ([[FN-31]]).

**Z6 Was Fugator mit einer Instanz tut.** Alles aus entschiedenem Text, in einer Tabelle:

| Wann | Was | Woher |
| --- | --- | --- |
| Der Aufruf läuft zum ersten Mal, oder ein Element kommt dazu | anlegen, dann rechnen | E1 Regel 1; N34 |
| jeder Tick seines Kontexts | rechnen, auch wenn sich kein Argument ändert | [[INCR-24]] |
| Der Zweig läuft nicht | nichts; die Instanz bleibt liegen | [[PREV-03]] |
| `reset-when` | neu beginnen | [[RESET-02]]; N35 |
| Das Element geht | freigeben | E1 Regel 1 |
| Ein Swap findet den Aufruf wieder | weiterlaufen | [[SWAP-04]] bis [[SWAP-06]] |
| Ein Swap findet ihn nicht wieder | freigeben, aber erst nach der Bewährungszeit; in `:develop` ohne Snapshot beiseitelegen | [[SWAP-16]]; Nachtrag 1 |
| Neustart mit `:resume` | wiederherstellen, ohne Snapshot neu | N38 |
| Der Aufruf bricht ab | freigeben und neu anlegen, aus dem letzten Snapshot, wenn es einen gibt | Nachtrag 2; `ne-abschluss.md` 6.4 Nr. 4 |
| Der Aufruf kommt nicht zurück | Fugator startet neu und sperrt den Aufruf | `ne-abschluss.md` 6.6 Nr. 8 |

## Was die Engine von Anfang an bereithält

Das sagt nichts über Fuga und braucht keinen Satz; es ist die Liste, die der Bau der Engine bekommt. Kein Punkt hängt an einer Messung.

1. Zu einem Ort im Programm gehört neben den Zellen auch eine Instanz mit eigenem Speicher. Sie entsteht, friert ein und geht mit ihm.
2. Jeder native Operator kann drei Dinge: anlegen, rechnen, freigeben. Zurücksetzen darf er schneller können als neu anlegen. Sichern mit Wiederherstellen ist ein Paar, das er kann oder nicht.
3. Beim Rechnen erfährt er je Argument, ob es sich seit dem letzten Aufruf geändert hat, und er kann fragen, ob er abbrechen soll (beides verlangt NJ).
4. Ein Abbruch in seinem Code wird an der Grenze gefangen, und eine Spur nennt den letzten Aufruf (`ne-abschluss.md` 6.4, L11 und Nr. 8).
5. Ein Snapshot nennt Operator und Version (E18 Regel 6).

## Wörter, die warten

Entschiedener Text kennt diese Angaben, aber kein Operator braucht sie, solange nur `delay` und die Bibliothek nativ sind. Der erste, der eine braucht, bringt ihr Wort mit; bis dahin gilt die vorsichtige Lesart.

| Angabe | Wo sie steht | bis dahin |
| --- | --- | --- |
| kann beim Swap mit neuen Parametern weiterrechnen („übernehmen“) | E18 Regel 6 | Die Instanz läuft weiter; ihre Argumente kommen beim nächsten Aufruf |
| Strukturstellen | W8 Regel 4 | kein Argument ist eine |
| übersteht Abbrüche | `ne-abschluss.md` 6.4 Nr. 3 | nach einem Abbruch neu |
| liest, sendet | `kern.md` 9.4, [[EFFECT-01]] | tut beides nicht (W5) |
| braucht Fähigkeiten der Venue | `kern.md` 9.4 | braucht keine |
| darf lange dauern | `kern.md` 10.3 | gehört zur Island für lange Rechnungen, und die ist noch nicht entschieden |

## Nicht in diesem Paket

- **Operatoren in WGSL** (`:wgsl`, `:wgsl-pass` in 23; N23.1 bis N23.4) und **Material mit eigenem Code** für `render`: eigenes Paket zu Shadern.
- **Geräte**: Pull Request 403. **Fehler fangen** und was ein Abbruch für den Rest des Ticks heißt: Pull Request 407.
- **Lange Rechnungen** (`39-kalibrierung`): Sie stehen nach `nf-abschluss.md` 6 „in einer Arbeits-Island“ oder beim Host; die Arbeits-Island ist vorgelegt, nicht entschieden.
- **Ein festgehaltener Tick** und das Beiseitelegen im Einzelnen: Werkzeuge.
- **Typvariablen** am `defnative` (N25.3) und **Pakete** mit Versionen (v0.2 Kapitel 3).
- Alles, was eine **Messung** braucht: ab welcher Größe sich nativer Code lohnt, was ein Aufruf kostet.

## Überschneidungen

| Mit | Was |
| --- | --- |
| Pull Request 380 (Operatoren mit Zustand) | `history` und sein Hinweis `W-HINWEIS-22`; das hier baut danach |
| Pull Request 350 (Swap) | welche Zelle ein Swap wiederfindet; N14 braucht es |
| Pull Request 336 (Zeichnen und Raster) | wann sich die Größe eines Rasters in einer Zelle ändert ([[NR-84]]); P5 folgt der Antwort |
| Pull Request 407 (Löcher und Fehler) | Ob ein Name auf `!` endet, sagt dort Karte 2; ein `defnative` folgt der Antwort für `defop` |
| Paket „Knoten überbrücken“ | keine gemeinsamen Sätze |

## Was der Bau rechnet

Nach den Karten bringt der eine Pull Request: die Entscheidung (vorgesehen ist ADR-0131), das Kapitel `89-native` (Präfix `NATIVE`) mit N1 bis N39, und im Modell `delay` als Text in Fuga und `defnative` als Form, die der Prüfer liest. Fremden Code rechnet das Modell nicht; an einem Aufruf hält es an (neuer Kasten `native-code`). Diese Beispiele an entschiedenen Regeln ändern sich:

| Wo | heute | danach |
| --- | --- | --- |
| [[INCR-24]] `(delay 1.0 3)` | hält an `library` an | 1.0 in jedem Tick |
| [[42-reset-when]], Kasten `native-state` | `(reset-when true (delay 1 3))` hält an | 1 in jedem Tick; der Kasten entfällt |
| [[PURE-01]], letztes Beispiel | hält an | `E-REIN-01` in Zeile 4 |
| [[PURE-43]] | `:pure true`, hält an `library` an | `:pure`, hält an `native-code` an |
| [[GPU-35]] | hält an `schubse` an | dazu ein Beispiel mit `E-GPU-07` |

## Belege

Die Folgen gab das Modell mit diesem Text statt `delay` (an `Int`; der dritte Parameter ist `:max`), die mit einem Swap am Stand von Pull Request 350 (d698b70), alle anderen an `main` bc2cdbd und dort ebenso:

```fuga
(defrecord Alt (wert Int) (alter Duration))
(defop abstand [(a Duration) (b Duration)] -> Duration (if (< a b) (- b a) (- a b)))
(defop naechster [(h (List Alt)) (s Duration)] -> Alt
  (fold (Alt :wert 0 :alter (seconds 1000000)) h
    (fn [b e] (if (< (abstand e.alter s) (abstand b.alter s)) e b))))
(defop delay [(x Int) (s Float) (m Float)] -> Int
  (let [alt    (for-each [e (prev h (list Alt))] (Alt :wert e.wert :alter (+ e.alter tick-dt)))
        voll   (append alt (list (Alt :wert x :alter (seconds 0))))
        grenze (naechster voll (seconds m))
        h      (filter voll (fn [e] (<= e.alter grenze.alter)))
        w      (naechster voll (seconds (min s m)))]
    w.wert))
```

Der Prüfer hält an diesem Text am Kasten `rates` an (ein Hinweis zu den Kosten); gerechnet ist deshalb ohne ihn. Von Hand sind: alles mit Hertz und Speicher, P4, die Codes, und was ein Bild betrifft. Die Speicherzahlen nehmen 8 Byte je Texel, wie `ne-abschluss.md` 6.4 („3840 × 2160 × 8 Byte“).

## Was danach passiert

Eine frische Durchsicht hält jeden Punkt gegen den entschiedenen Text; was sie findet, ist vor der ersten Karte eingearbeitet. Dann kommen die drei Karten; keine hängt an der Antwort einer anderen. Gebaut wird erst, wenn du es sagst, und dann wartet der Pull Request auf „merge PR <n>“.

## Wortlaut der neuen Sätze

Jeder Satz ist eine Regel, außer N40 und N41, die nur in der Entscheidung stehen. Wo eine Karte ihn ändert, steht es dabei.

**Aus `kern.md` 4.1 Nr. 9, wörtlich**

- N1: Lange Verzögerungen über den nativen Operator `delay`.
- N2: Native Operatoren haben undurchsichtigen Zustand mit der Schnittstelle anlegen, zurücksetzen, freigeben, Snapshot, wiederherstellen (E1; "übernehmen" kommt mit E18 dazu).
- N3: In `:develop` wird eine Instanz ohne Snapshot, deren Node verschwindet, nicht sofort freigegeben, sondern beiseitegelegt; kehrt der Node zurück (Rückgängig, Verschieben), läuft sie weiter.
- N4: Bricht ein Aufruf ab, ist undurchsichtiger Zustand, der in place geändert wird, unbrauchbar; die Instanz wird nicht mit `zurücksetzen` weiterbenutzt, sondern freigegeben und neu angelegt.
- N5: Zustand als Wert (der Operator bekommt den alten und gibt den neuen zurück) bleibt heil.

**`delay`** (Karte 1, Karte 2, W1, P1 bis P6, Z4)

- N6 (Karte 1 A): `(delay x t)` ist der Wert, den `x` bei der Aktivierung hatte, deren Alter t Sekunden am nächsten ist, bei Gleichstand bei der älteren.
- N7 (Karte 1 A): Das Alter einer Aktivierung ist die Summe von `tick-dt` über die Aktivierungen nach ihr.
- N8: Es zählen die jetzige Aktivierung und die früheren seit dem letzten Reset, außer denen, in denen `x` nicht endlich war.
- N9: Ist t NaN, ist `(delay x t)` x.
- N10 (Karte 2 A): Ohne `:max` ist t in `(delay x t)` eine Zahl im Text, mindestens 0; anderes meldet der Prüfer mit `E-FORM-03`.
- N11 (Karte 2 A): In `(delay x t :max m)` ist t ein beliebiger Ausdruck vom Typ `Float`, und ist er größer als m, gilt m.
- N12 (Karte 2 A): Hinter `:max` steht an `delay` eine Zahl über 0 im Text; anderes meldet der Prüfer mit `E-FORM-03`.
- N13: `delay` hält die Werte bis zu der Aktivierung, deren Alter m am nächsten ist, ohne `:max` t.
- N14: Ändert ein Swap m oder ohne `:max` t, rechnet `delay` mit den Werten weiter, die es hält.
- N15: `delay` liegt in `core`.
- N16: `delay` hat Zustand.
- N17: Ist `x` in `(delay x t)` vom Typ `(Events T)`, meldet der Prüfer `E-ZUSTAND-01`.
- N18: Steht `delay` im Körper eines `every-when` auf einem Namen, der außerhalb gebunden ist, gibt `check` den Hinweis `W-HINWEIS-22`.

**`defnative`** (W2, W3, P7)

- N19: Ein `defnative` hat die Gestalt `(defnative name [(p Typ) …] -> Typ angaben…)`, ohne Körper, und für seinen Namen, seine Parameter, seinen Platz und seine Aufrufe gilt, was für `defop` gilt.
- N20: Ein `defnative` nennt seinen Code mit `:crate` und `:symbol` oder mit `:wasm` und `:export`, jeweils mit einem Text dahinter.
- N21: Die übrigen Angaben sind `:state :opaque`, `:snapshot`, `:deterministic`, `:pure`, `:total`, `:small` und `:domain :gpu`, jede höchstens einmal; anderes meldet der Prüfer mit `E-FORM-03`.
- N22: Ohne `:state :opaque` hat ein nativer Operator keinen Zustand.
- N23: Ohne `:snapshot` lässt sich sein Zustand nicht sichern.
- N24: Ohne `:deterministic` gilt er als nicht deterministisch.
- N25: Ohne `:total` kann er scheitern.
- N26: Ohne `:small` ist er nicht klein.
- N27: Ohne `:domain :gpu` rechnet er auf der CPU.
- N28: `:snapshot` ohne `:state :opaque` ist `E-FORM-03`.
- N29: In einer `:exact`-Island ist ein Aufruf, der einen nativen Operator ohne `:deterministic` oder einen mit `:state :opaque` und ohne `:snapshot` erreicht, `E-EXAKT-02`; der Fehler steht am Aufruf und nennt den Weg.
- N30: `:pure` neben `:state :opaque` ist `E-REIN-06` an der Definition.
- N31: Ein nativer Operator ohne `:state :opaque` ist rein.
- N32: Hat Fugator den Code eines `defnative` nicht oder passt er nicht zur Signatur, ist es `E-NATIV-01` an der Definition.

**Instanzen** (W4, P8, Z6)

- N33: Ein Aufruf eines Operators mit `:state :opaque` hat eine Instanz an der Stelle, an der ein `defop` seine Zellen hat.
- N34: Eine Instanz entsteht, läuft, friert ein und verschwindet wie eine Zelle an ihrer Stelle.
- N35: Nach einem Reset gibt eine Instanz auf dieselben Eingaben dieselben Werte wie eine neu angelegte.
- N36: Eine Instanz, die aus einem Snapshot wiederhergestellt ist, gibt auf dieselben Eingaben dieselben Werte wie die, von der er stammt.
- N37: Der Zustand eines nativen Operators ist fest, mit `:domain :gpu` flüchtig.
- N38: Nach einem Neustart mit `:resume true` beginnt eine Instanz ohne `:snapshot` neu.
- N39: Erreicht ein Aufruf in einer Island mit `:resume true` einen nativen Operator mit `:state :opaque` und ohne `:snapshot`, gibt `check` den Hinweis `W-NATIV-01`.

**Der Weg** (Karte 3)

- N40 (Karte 3 A): Im ersten Bau bringt nur Fugator selbst native Operatoren mit.
- N41 (Karte 3 A): Danach kommen zuerst WASM-Bausteine aus Projekten, dann Rust-Crates aus dem Quelltext.
