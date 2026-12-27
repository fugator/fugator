---
type: page
title: "PRD"
---
# Fugator: Anforderungen an das Produkt

Wozu es Fugator gibt, für wen, und woran es gemessen wird. Geschrieben aus Blueprint v4 (`brainstorming/blueprint-v4.md`), Abschnitt 1 "Zweck und Leitentscheidungen" und Abschnitt 15 "MVP, Spikes und Roadmap", dazu seinen Abschnitten 7, 8 und 14; aus Spezifikation v0.2 (`brainstorming/spec-v0.2.md`), "Zweck und Leitprinzipien" und "Betrieb, Rollen, Inhalte und Sicherheit"; aus `brainstorming/nd-abschluss.md` und `brainstorming/ne-abschluss.md`; und aus Johannes' Antworten auf Karten vom 15. und 16.12.2026. Seit dem 22.12.2026 steht Fuga als allgemeine Sprache vorn ([[ADR-0120]]). Die ersten beiden Absätze des Leitbilds kommen aus Johannes' Nachricht im Projekt-Chat vom 26.12.2026. In Klammern steht, woher ein Satz kommt. Entscheidungen stehen unter `decisions/`, Regeln unter `spec/`.

## Leitbild

Fuga und seine UIs sind ein Werkzeugkasten für so ziemlich alle möglichen Medieninstallationen: von Projection Painting live mit Orchester über Dauerinstallationen, interaktive Installationen und Touchtables bis hin zu Spielen. Fugator ist ein "Artist Tool", um den perfekten Workflow für das jeweilige Szenario zu finden.

Man baut sich damit eine Art Workflow. Manchmal ist die Timeline eher so etwas wie ein Log, manchmal plant man die gesamte Show darin. Dazu kommen Cue-System, Presets und State Machine, und alles lässt sich in funktionaler Manier beliebig miteinander kombinieren. Ein LLM kann dabei helfen, den passenden Workflow zu finden und Fehler zu suchen, oder sogar selbst ganze Shows entwickeln.

So hat Johannes es am 26.12.2026 um 21:42:35 UTC im Projekt-Chat beschrieben, hier fast in seinen Worten, nur umgestellt.

Das Leitbild sagt, wohin es geht, nicht was heute schon gilt. Was Fuga und Fugator sind, steht unter "Zweck", was sich womit kombinieren lässt, in den Regeln unter `spec/`, und was zuerst gebaut wird, unter "Zuschnitt des MVP".

Beim Entwerfen hilft eine Frage, ein Vorschlag von Claude aus demselben Gespräch und keine Regel: Lässt sich ein neuer Baustein frei mit allen anderen kombinieren?

## Zweck

Fuga ist eine allgemeine, visuelle und funktionale Programmiersprache, gebaut mit Blick auf Medieninstallationen ([[ADR-0120]] Satz 1 und Johannes' Worte dort). Ein Programm ist Text und Graph zugleich: Beide zeigen dasselbe, und der Text ist die Wahrheit (v0.2 Leitprinzip 1). Fuga ist Lisp-artig und LLM-nativ, mit Nebenläufigkeit, Verteilung, Bedienung und Inhalten als Teil der Sprache (v0.2). Fugator ist die Engine, die Fuga auf CPU und GPU ausführt, und ein LLM kann sie genauso bedienen wie ein Mensch (Blueprint §1).

Installationen, Shows, Live-Coding und Projection Painting sind Anwendungen davon. Keine bestimmt den Kern der Sprache. Was nur eine von ihnen braucht, gehört in eine Bibliothek oder in ein Gerät.

## Für wen

Wer mit Fugator arbeitet ([[ADR-0120]]; Pult und Stift gelesen aus Blueprint §8 und §15):

- wer eine Medieninstallation baut und live ändert, als Text oder als Graph: Sensoren und Netz hinein, Bild, Ton und Licht hinaus;
- wer einfach programmiert: rechnet, Daten umformt, eigene Bibliotheken schreibt, auch ganz ohne Bild;
- wer die Show schreibt, live ändert (§15: Graph-Editor, Hot-Swap) und am Pult fährt (§15: Cue-Liste, Bindings, Panic-Taste);
- wer malt: Julia, mit dem Stift auf dem großen Huion-Stiftdisplay, das ihren Strich sofort zeigt (§8; §15: Stiftschicht), in einem Programm, das selbst in Fuga geschrieben ist;
- das LLM als Mitarbeiter: Es sieht dieselben IDs, Typen, Herkunft und Bilder wie Menschen und schreibt nie direkt in die laufende Show (v0.2 Leitprinzip 9).

Spezifikation v0.2 nennt fünf Rollen von Personen: `:painter`, `:animator`, `:operator`, `:customer` und `:llm` ("Betrieb, Rollen, Inhalte und Sicherheit"). Welche Rolle welche der Personen oben ist, sagt sie nicht. `:customer` arbeitet mit CMS und Kunden-UI (ebenda, "Inhalte und Kunden"), und die kommen nach der ersten Show.

## Ziele

1. Gewöhnliche Programme laufen ohne Fenster, ohne GPU und ohne Gerät auf der Kommandozeile (§12: "Headless-CLI"; der erste Schritt der Engine, [[ADR-0053]], fängt damit an).
2. Eine kleine Medieninstallation läuft live auf einem Rechner, in einem Prozess: Sensor oder Mikrofon hinein, Logik mit Gedächtnis, Bild, Ton oder Licht hinaus ([[ADR-0120]] Satz 2).
3. Jeder Stand des Graphen hat einen Text, auch ein halbfertiger (`brainstorming/ne-abschluss.md` 6.1a F9 Punkt 1), und jeder Text einen Graphen (v0.2 Leitprinzip 1). Eine Geste ändert im Text genau die betroffene Form (`brainstorming/korpus/befunde.md`, W2 Regel 3). Kein Zustand geht dabei still verloren: Beim Entwickeln fragt eine Änderung nicht vorher, aber der Bericht nennt den Verlust, und man kann ihn zurückholen (ebenda F5); sonst braucht er eine Bestätigung ([[SWAP-12]]).
4. Projection Painting lässt sich mit Fuga bauen, mit Bibliothek und Geräten und ohne eine Form der Sprache, die nur ihm dient ([[ADR-0120]] Satz 1). Das Szenario [[SZ-16]] prüft das.
5. Ein LLM bedient Fugator genauso wie ein Mensch (§1), von Anfang an ([[ADR-0120]] Satz 4). Jede Funktion der Engine ist ein Befehl, der mit Daten antwortet; Kommandozeile, MCP und Editor benutzen dieselben Befehle (§16: "jede Funktion über Command und MCP"; der Vorschlag vom 22.12.2026 in [[ADR-0120]]).
6. Die bewährte Fassung läuft weiter: kein schwarzes Bild, keine Exception auf der Leinwand (§1, Leitentscheidung 4: "Die letzte gute Revision läuft weiter").
7. Struktur ändert sich live, und der Zustand bleibt (§15: "Hot-Swap mit Zustandserhalt").
8. Nichts wird geraten: Fehler sind lokal und tragen ID, Ursachenkette und Fixes als Delta (§1, Leitentscheidung 6).
9. Live und Bake sehen gleich aus: Optimierung verändert das Bild nicht (§1, Leitentscheidung 5).
10. Kommt der Cluster, ändern sich weder Sprache noch Patches: Ein Rechner ist der Sonderfall eines Clusters (§1, Leitentscheidung 10).

Die übrigen Leitentscheidungen von §1 und Leitprinzipien von v0.2 stehen dort; das PRD wiederholt sie nicht.

## Nicht-Ziele

Nach dem ersten Bau und der ersten Show (§15, "Nach dem MVP"):

> Timeline-Editor; 3D-Maus als 6DoF-Eingabe; Strömungs-Operatoren, wenn ein Show-Konzept sie braucht; Cluster mit Log-Replikation, Watermarks, Failover und SoftSync; verteilte Actors; `defstream` jenseits einer Kamera; Forks; Previz der Venue; CMS und Kunden-UI; Showbook; WASM-Editor; WASM-Plugins; Bevy-Adapter; Hardware-Framelock.

Der Probelauf auf der CPU rechnet in einem Fork und gehört doch zur ersten Show (Zuschnitt des MVP, unten).

Gar nicht:

- Bevy als Fundament: "Bevy ist ein optionaler Adapter, kein Fundament" (§1, Leitentscheidung 1).
- Pflichten im Betrieb: "Fallback, Redundanz, Panic und Sync sind Angebote, die eine Show einbaut oder weglässt" (§1, Leitentscheidung 9).
- Bildinhalte messen oder begrenzen: "Die Sprache misst und begrenzt keine Bildinhalte" (v0.2 Leitprinzip 7).

## Szenarien

Die Szenarien der Schlussprüfung (`brainstorming/abgleich.md` Abschnitt 0): `20a`/`20b`, A1 bis A6, ein Abend, Ausfall, Springen, Neustart. Je Szenario eine Seite unter `product/`. Ihre Programme kommen als Dateien in einen eigenen Ordner unter `brainstorming/korpus/`, und der Treiber des Korpus prüft sie mit (Johannes am 15.12.2026 auf einer Karte, `brainstorming/plan-durchsicht-2026-12-15.md` Abschnitt 11, Frage 2).

Geschrieben sind vierzehn, je eine Seite. Die letzte Spalte sagt, wann Fugator das Szenario trägt: im ersten Bau, zur ersten Show oder später. Was sie heißt, steht unter der Tabelle.

| Seite | Szenario | Thema aus der Liste oben | Wann |
| --- | --- | --- | --- |
| [[SZ-01]] | Cues und Takt: eine Show-Minute mit Cues, Takt und einer Taste, die erst auf der nächsten Eins wirkt | | erste Show: Cue-Liste, Bindings |
| [[SZ-02]] | Klang treibt Bild: der Ton in seiner eigenen Island, das Bild folgt der Hüllkurve | | später: erzeugt Klang im Sample-Takt (Klang, unten) |
| [[SZ-03]] | Partikel: Teilchen und Halos, die mit den Besuchern entstehen und vergehen | | später: braucht einen Tracker für Körper (Tracker, unten) |
| [[SZ-04]] | Rückkopplung: ein Bild, das sein voriges Bild weiterträgt | | erster Bau: Regler und Taster (Stufe 2), Kamera und DMX (Stufe 3) |
| [[SZ-05]] | Ausfall, Springen und Neustart | Ausfall, Springen, Neustart | erste Show: Timecode; Journal mit Replay und Snapshots, OSC und Film schon im ersten Bau, `Timeline` ist Sprache |
| [[SZ-06]] | Live ändern: fünf Änderungen vor Publikum, jede ein Swap | Live ändern wie `20a`/`20b` | erster Bau: Ändern im Lauf (Stufe 2), das Mikrofon (Stufe 3) |
| [[SZ-07]] | Ein Abend: Pult, drei Akte, Pause, Notfall und Saallicht | ein Abend (Automat aus Korpus 16) | teils: Die Glut im Intro kommt aus dem Modul von SZ-03 und braucht dessen Tracker; Cues und Panic zur ersten Show, Pult über OSC, Kamera und Musik aus einer Datei schon im ersten Bau |
| [[SZ-08]] | Projection Mapping: zwei Beamer mit unsichtbarer Naht und ein Würfel, dessen Seiten ein dritter entzerrt trifft | | erste Show: mehrere Fenster an einer GPU, Warp und Blend |
| [[SZ-09]] | Generative GPU-Simulation: Reaktion und Diffusion über viele Bilder, von Händen eingeimpft | | später: braucht einen Tracker für Körper (Tracker, unten) |
| [[SZ-10]] | Bibliothek für mehrere Shows: ein eigenes Modul mit Effekten, das zwei Shows benutzen | | teils: Wie ein Projekt das Modul findet (Schritt 8), sagt keine Stelle; die Schritte 1 bis 7 sind Sprache, dazu das Mikrofon, also erster Bau |
| [[SZ-11]] | Timeline mit Spuren: Video, Ton, Keyframes und GPU-Funken, ein Automat lässt Abschnitte im Kreis laufen | Springen wie in Korpus 29 | erste Show: Keyframe-Logik (§15, Phase 1), der Timeline-Editor nicht; Ton aus einer Datei, OSC, DMX und Film schon im ersten Bau, `Timeline` ist Sprache |
| [[SZ-12]] | Garten aus reinen Funktionen: Pflanzen aus Regeln und Pollen im Wind, Zustand an genau zwei Stellen, und wie weit dieselben Funktionen auf der GPU kommen | | erster Bau: reine Funktionen auf CPU und GPU sind Sprache; Regler und Taster (Stufe 2); die Matte als Sensor (Tracker, unten) und das Mikrofon (Stufe 3) |
| SZ-13 bis SZ-15 | Touch-App, Game, Editor: Vorschläge in `brainstorming/szenarien-08-15.md` | | noch nicht eingeordnet, weil ohne Seite |
| [[SZ-16]] | Malen mit dem Tablett: Julia malt auf dem Huion, die Wand und ihr Display zeigen die Striche; ihr Programm ist die heutige Fassung von 01-julia | | erste Show: Stifttechnik, mehrere Ausgänge |
| [[SZ-17]] | Gemälde im Raum: Julia malt auf Ebenen im Raum, Johannes nimmt Bewegungen am Fader auf, und in der Show laufen nur die Kurven | | erste Show: Stifttechnik, Cue-Liste, Bindings, mehrere Ausgänge; Snapshots und MIDI schon im ersten Bau, Posen und Animationen sind Sprache |

Die Spalte "Wann":

- Erster Bau: Alles, was das Szenario braucht, nennt eine der drei Stufen unter "Zuschnitt des MVP", oder es ist ein Teil der Sprache, den "Nach dem MVP" nicht nennt.
- Erste Show: Es braucht dazu etwas, das der Zuschnitt für die erste Show nennt.
- Später: Ohne etwas aus "Nach dem MVP" oder etwas, das keine dieser Stellen nennt, zeigt das Szenario nichts.
- Teils: Ein Teil des Ablaufs braucht so etwas, der Rest läuft; die Zeile nennt den Teil und wann der Rest läuft.
- Klang: Im ersten Bau hört Fugator das Mikrofon und spielt Dateien ab; Klang im Sample-Takt zu erzeugen kommt danach, wie `brainstorming/nd-abschluss.md` N24 Punkt 6 es vorschlägt. So hat Johannes es am 16.12.2026 um 12:52:17 UTC auf einer Karte gewählt: "Hören und abspielen, nicht erzeugen".
- Tracker: Einen Tracker für Körper legt keine Stelle in den ersten Bau oder in die erste Show; §8 führt Tracking als Device-Actor ohne Phase. Die Sprache kennt ihn seit [[ADR-0169]]. Die Matte in SZ-12 zählt als Sensor, den §14 in Phase 1 legt (`serialport`); das Programm liest sie über OSC.

Jede Seite hat Lage, Ablauf und Programm, dazu was `python model/spec.py run` zum ganzen Programm sagt und was es an kleinen Programmen rechnet. Lage und Ablauf sagen, was die Show erwartet. Die Blöcke mit Fuga tragen keine Angaben und werden nicht geprüft; die Werte daneben gab `run`, und niemand rechnet sie nach, bis das Programm im Ordner des Korpus liegt. Die Programme der Szenarien liegen jetzt dort, in `brainstorming/korpus/neu/`, und ihre Seiten zeigen auf sie; nur Fassung B von SZ-06 steht allein auf ihrer Seite. Die Programme sind neu geschrieben, nur SZ-07 übernimmt den Automaten aus Korpus 16. SZ-10 schreibt seine Module nach den Antworten des Pakets Module (Pull Request 212), die das Modell noch nicht rechnet. Was SZ-08 bis SZ-12 für spätere Pakete gefunden haben, und drei Vorschläge für weitere Szenarien (Touch-App, Game, Editor), stehen in `brainstorming/szenarien-08-15.md`. Noch ohne Seite sind die Programme `20a`/`20b` selbst und die Änderungsaufgaben A1 bis A6 (`brainstorming/korpus/aenderungen`).

## Woran es gemessen wird

Was Fuga zusagt, steht als Satz mit einer Funktion in der Spezifikation, Kapitel [[80-guarantees]]; das Modell legt jeder Zusage alle kleinen Fälle vor. Welche Zusagen übernommen sind, zeigt die Tabelle; die übrigen stehen in `brainstorming/formal.md` Abschnitt 5.

![[guarantees.base]]

Für die Spezifikation zählt, wie viele Programme der Szenarien das Modell bestimmt (`brainstorming/plan-durchsicht-2026-12-15.md` Abschnitt 1.4). Zuerst zählen die zwanzig kleinen Programme unter `brainstorming/allgemeine-sprache/`: zwölf gewöhnliche und acht kleine Installationen, so geschrieben, wie man sie zuerst schreibt. Am 22.12.2026 bestimmt das Modell 3 von 20 ([[ADR-0120]] Satz 5; wie gezählt wird, steht in der `README.md` dort). Gemessen wird damit die Spezifikation, nicht der erste Bau: Zwei der Programme brauchen etwas, das er nicht bringt, `i05` eine Webseite und `i07` Klang im Sample-Takt. Danach kommt SZ-16 mit der heutigen Fassung von 01-julia, in vier Stufen von J0 bis J3; dort ist J1 das nächste Ziel (`brainstorming/plan-durchsicht-2026-12-15.md` Abschnitt 1.3; Johannes hat die Stufen am 15.12.2026 auf einer Karte gewählt, ebenda Abschnitt 11).

## Zuschnitt des MVP

Diesen Abschnitt füllt [[ADR-0120]]; vorher trug er nach [[ADR-0086]] den Zuschnitt aus Blueprint §15 ungeteilt. Das MVP bleiben die Phasen 0 bis 3 aus §15 (`brainstorming/nd-abschluss.md` N24 Punkt 1). Es kommt jetzt in zwei Teilen: zuerst der erste Bau, dann die erste Show. Die drei Stufen unten sind eine Reihenfolge im ersten Bau, keine neuen Phasen.

Der erste Bau ist Fuga als allgemeine Sprache auf einem Rechner, ein Prozess, eine GPU, in drei Stufen:

1. **Sprache ohne Fenster.** Die Engine rechnet alle Programme auf der CPU wie das Modell, mit Text, Daten, Dateien und Fehlerbehandlung. Ein Journal zeichnet auf, was von außen kommt; daraus und aus lokalen Snapshots lässt sich ein Lauf nachspielen (Replay). Über MCP kann ein LLM prüfen, rechnen lassen, Werte ansehen und nach dem Grund eines Fehlers fragen.
2. **Zeichnen und UI.** Ein Fenster auf der GPU, in dem man mit Stift oder Maus zeichnet. Daneben dasselbe Programm als Text und als Graph, mit Live-Werten. Regler und Taster des Programms bedient man dort. Änderungen im Lauf behalten den Zustand, im Editor und über MCP.
3. **Kleine Installation.** Bild und Film aus Dateien, Schrift im Bild, Kamera, Mikrofon, Ton aus Dateien, Tastatur, Sensoren, MIDI, OSC und DMX. Über MCP gibt es auch das Bild.

Was §15 unter "Im MVP" nennt, fällt nicht weg, es ist auf die zwei Teile verteilt:

| Aus §15, "Im MVP" | Wann |
| --- | --- |
| Sprache: Parser, kanonischer Printer, IDs, Typcheck mit Vorwärtsinferenz | erster Bau, Stufe 1 |
| MCP | erster Bau: `check` und Werte in Stufe 1, Delta in Stufe 2, Bild-Capture in Stufe 3 |
| Codegen nach WESL, Hot-Swap mit Zustandserhalt, Graph-Editor mit allem, was §15 dazu nennt | erster Bau, Stufe 2 |
| Journal mit Replay und lokalen Snapshots | erster Bau, Stufe 1 |
| Stiftschicht: Huion über Windows Ink bzw. WinTab, Pen-Overlay auf Julias Display und was §15 sonst dazu nennt | erste Show; das Zeichnen selbst in Stufe 2 |
| Presets mit Morph, Cue-Liste, Bindings als Tabelle mit Learn, Arbitration mit Playbacks, Ausgangsstufe mit Panic-Taste | erste Show; Regler und Taster in der UI in Stufe 2 |
| mehrere Fenster an einer GPU, Warp und Blend | erste Show; ein Ausgang in Stufe 3 |

Die erste Show folgt direkt auf den ersten Bau. Mit ihr wird Projection Painting gebaut. Was §14 und §15 sonst in die Phasen 1 bis 3 legen, etwa Timecode, NDI und Keyframe-Logik, gehört zur ersten Show, wenn keine Stufe es nennt. Phase 0, die Spikes, bleibt, wie sie ist; Phase 4 ist der Cluster.

Entschieden ist außerdem: "Phase 3 bekommt den CPU-Probelauf" (`brainstorming/nd-abschluss.md`, zu N24 Punkt 7; `brainstorming/ne-abschluss.md` 8.2, Entscheidung vom 03.12.2026). Phase 3 ist die erste Show. Der Probelauf rechnet eine neue Fassung einige Ticks auf der CPU, in einem Fork neben dem laufenden Programm (ebenda 8.2 Punkt 6).

Die Spezifikation beschreibt die Sprache ganz und nennt keine Phasen (`brainstorming/nd-abschluss.md` N24 Punkt 2); in welcher Reihenfolge sie wächst, steht in `brainstorming/plan-durchsicht-2026-12-15.md` Abschnitt 2.3. Der erste Schritt der Engine ist kein MVP ([[ADR-0086]] Satz 2): Er ist eine Referenz auf der CPU, ohne Fenster und GPU, die das Modell beurteilt ([[ADR-0053]] bis [[ADR-0055]]). Auf ihm baut Stufe 1 auf.

Offen, und nicht hier entschieden: in welche Phase welcher Teil des Hot-Swap gehört (`brainstorming/nd-abschluss.md` N24 Punkt 6) und welcher Teil der Proben (`brainstorming/ne-abschluss.md` 8.2 Punkt 8). Beides wird mit Abschnitt 15 von Blueprint v5 vorgelegt.
