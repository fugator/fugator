# Architektur-Review: Sprachspezifikation v0 und Architektur-Blueprint v3

Stand 24.11.2026. Ein Reviewer, der nicht an den Entscheidungen beteiligt war.

**Gelesen:** Sprachspezifikation v0 vollständig (rev 32), Blueprint v3 vollständig (rev 27, einschließlich des eingebetteten Diagramms „Architektur auf einen Blick“), `research-croquet.md` und `rust-landscape.md` vollständig. Von `research-lichtpult.md`, `research-videomischer.md` und `research-showcontrol.md` habe ich die Übersichtstabellen, die Top-8-Abschnitte und die Abschnitte zu Session, Failover und Sicherheit gelesen, nicht jedes Einzelkonzept.

**Kürzel:** „Spec“ ist die Sprachspezifikation, „BP“ der Blueprint. Abschnittsnamen der Spec stehen in Anführungszeichen, da die Spec keine Nummern hat. BP-Abschnitte stehen als „BP §n“.

---

## 1. Kurzurteil

Die beiden Dokumente sind ein sehr breiter und in sich durchdachter Ideenkatalog: Lichtpult, Medienserver, OTP, Croquet und VL werden zu einer einzigen Sprache verschmolzen. Als Architektur für ein Team von ein bis zwei Personen mit einem MVP in 9–12 Monaten tragen sie nicht. Die Roadmap im Blueprint stammt noch aus v2. Sie enthält weder Islands, Tick-Log, Replikation, Failover, Actors und Pipelines noch Expander, Forks, Previz und CMS, obwohl die Spec genau diese Dinge zum Kern „von Anfang an“ erklärt. Der Kernmechanismus hat drei logische Lücken, die das Determinismus-Versprechen brechen:

- Werte laufen über Datagramme und `set_pin` am Tick-Log vorbei.
- Lokale, nichtdeterministische Ereignisse fließen ungehindert in replizierte Islands: Fehler und „hold last good value“, Pending, Readback-Alter, Warm-up „mit dem, was bereit ist“, Medien-Ports.
- Die Zustellregel mit rationaler Zeit widerspricht der Ankunftsordnung am Server.

Mehrere technische Grundannahmen sind ungeprüft, die Architektur hängt aber schon an ihnen:

- getrennte Prozesse pro Rolle mit geteilten GPU-Texturen,
- „Server kompiliert einmal, verteilt Artefakte“ trotz unterschiedlicher GPUs,
- Present-Timing und Framelock mit wgpu,
- WASM-Clients im selben QUIC-Protokoll,
- „Bake sieht aus wie Live“.

Zwischen Spec und BP gibt es harte Widersprüche: wer die Wahrheit ist (Text oder Modell), Effektreihenfolge gegen topologischen Schedule, Bevy als Adapter gegen einen Interpreter, der `&mut World` bekommt. Der BP trägt sichtbare v2-Reste. Für den eigentlichen Anwendungsfall, Projection Painting live, optimiert das Design auf Synchronität über mehrere Rechner und Ausfallsicherheit. Das kostet Latenz zwischen Stift und Wand und vor allem Entwicklungszeit, und der Fall mit nur einem Rechner, der in der Praxis dominiert, wird dadurch nicht besser. Empfehlung: Mit einem lokalen Kern auf einem Rechner und einem Prozess beginnen, der dieselben Datenformate (IDs, Deltas, Event-Journal) verwendet. Verteilung, Failover und die Lichtpult-Schicht kommen danach Stück für Stück, abgesichert durch Spikes.

---

## 2. Befundliste nach Schwere

Schweregrade:

- **kritisch**: Die Architektur kippt oder das MVP ist so nicht erreichbar.
- **hoch**: führt zu falschem Verhalten auf der Bühne oder zu großem Umbau, wenn es spät entdeckt wird.
- **mittel**: echte Inkonsistenz oder Lücke, lokal behebbar.
- **gering**: Kosmetik, Präzision.

### Kritisch

**K1 – Umfang gegen Team und Zeit; die Roadmap passt nicht zu v3**
- *Ort:* BP §17 „Roadmap-Skizze“ („9–12 Monate“, „danach Boygrouping als eigenes Projekt“), BP §1 („Roadmap neu zu schätzen (Abschnitt 12)“), BP §16 „Selbst zu bauen“ (11 Großbausteine), Spec „Status“ („Nebenläufigkeit, Verteilung … sind von Anfang an Teil der Sprache“).
- *Problem:* Die 9–12 Monate decken ungefähr den v2-Umfang ab: Parser, Interpreter, Typcheck, Bevy-Adapter, GPU-Codegen, Editor. Neu in v3 und nicht geschätzt sind:
  - Islands mit Tick-Log, Determinismus-Klassen, Hash-Heilung, Late Join und Seek,
  - Server-Standby mit Zeugen und openraft, PTP bzw. Presentation Delay,
  - verteilte OTP-Semantik, eine eigene Membrane-artige Pipeline-Schicht,
  - Arbitration-Stapel, sechs Expander mit je eigenem Spezial-Editor, Forks mit Dreiwege-Merge, Bus/compose/Tally/Move in Black,
  - Stage-Modell, Previz, Kalibrierung, CMS mit Kunden-UI im Browser, Showbook, LSP, git-Merge-Treiber, WASM-Editor, LTC-Decoder, MCU-Motorfader.

  Jeder dieser Punkte ist für sich ein Projekt von mehreren Monaten. Eine realistische Größenordnung für den vollständigen Spec-Umfang sind mehrere Personenjahre (eigene Schätzung, nicht gemessen).
- *Warum es zählt:* Ohne harten Schnitt entsteht nach zwölf Monaten eine Sammlung halbfertiger Subsysteme statt eines Werkzeugs, mit dem man auftreten kann. Dazu kommt: Die Spec erklärt Verteilung zur Grundlage („Ein einzelner Rechner ist der Sonderfall eines Clusters“, BP §12). Damit muss die Cluster-Maschinerie mit Server-Rolle, Log, QUIC und Zwei-Phasen-Revisionen auch für die einfachste Show gebaut und debuggt werden.
- *Lösung:* Den MVP-Kern aus Abschnitt 4 als verbindlichen Schnitt in BP §17 übernehmen. Alles andere bekommt den Status „entworfen, nicht geplant“. Die Roadmap pro Baustein mit Spike-Ergebnissen neu schätzen. Das Leitprinzip umdrehen: Ein einzelner Rechner ist der Normalfall, der Cluster eine Erweiterung, die dieselben Datenformate nutzt.

**K2 – Die Werte-Ebene umgeht das Tick-Log; replizierte Islands divergieren**
- *Ort:*
  - BP §3 „Netzwerk: Strukturdeltas zuverlässig über einen QUIC-Stream, Werte als Datagramme“ und „Wertrevision (last writer wins)“,
  - BP §11 `set_pin` „am Typcheck vorbei, sofort sichtbar“ und „Parameter-Optimierung läuft über set_pin in Frame-Geschwindigkeit“,
  - BP-Diagramm „Werte per set-pin ohne Recompile“ direkt in den Executor,
  - Spec „Leitprinzipien“: „Vier Ebenen … Werte (live, ohne Compile) … Bedienung (Events im Tick-Log)“,
  - Spec „Senden“: „Kanal :latest (Werte, Datagramm)“.
- *Problem:* Nach der Spec stehen nur Bedien-Events im Tick-Log. Pin-Werte sind eine eigene Ebene, gehen als Datagramm mit „last writer wins“ hinaus und werden zusätzlich verzögert in die Datei geschrieben. Eine replizierte Island braucht aber jede zustandswirksame Änderung zum selben Tick auf allen Replikaten. Kommt ein Slider-Wert per Datagramm an, wendet ihn jeder Viewer bei einem anderen Tick an. Eine `:exact`-Island divergiert sofort, und ein Replay aus dem Log reproduziert den Abend nicht, weil die Wertänderungen fehlen. Derselbe Wert hat außerdem drei Wege mit drei Wahrheiten: Datei/git, Datagramm, Log. Daneben gibt es einen zweiten Widerspruch: Das LLM darf laut Spec „nie direkt in die laufende Show“ schreiben, laut BP optimiert es per `set_pin` in Frame-Geschwindigkeit.
- *Warum es zählt:* Determinismus, Replay, Bake, Failover und Late Join hängen alle daran. So spezifiziert, funktioniert keiner dieser Mechanismen, sobald jemand einen Regler bewegt.
- *Lösung:*
  - Regel in die Spec: Jede Änderung, die den Zustand einer replizierten Island beeinflusst (Pin-Wert, Preset-Recall, Programmer, Kalibrierung, Content-Publish), ist ein Log-Eintrag mit Tick. Datagramme sind nur der Transport vom Sender zum Server. Erst der Server macht daraus einen Log-Eintrag und verteilt ihn zuverlässig.
  - „Last writer wins“ gilt am Server pro Tick und pro Pin. Viewer übernehmen nie direkt einen Datagrammwert.
  - Die Datei ist ein Folgeprodukt, nämlich der Log-Zustand zum Commit. Sie ist nie eine Quelle im laufenden Betrieb.
  - `set_pin` aus dem MCP ist im Show-Modus nur in Forks erlaubt. Die vier Ebenen umbenennen: Werte sind Log-Ereignisse mit der Eigenschaft „ohne Compile“.

**K3 – Lokale, nichtdeterministische Ereignisse fließen in replizierte Islands**
- *Ort:*
  - Spec „Fehlermodell“: „letzter guter Wert (:on-error :hold)“, „Panics in nativen Nodes … bei Wiederholung wird der Node-State zurückgesetzt“, „GPU-Validierungsfehler sind Node-Fehler“, Pending mit „Platzhalter“,
  - BP §2: „Langsame Nodes … liefern den letzten Wert plus Pending“,
  - BP §3: „Readback … liefert Wert, Quell-Frame und Alter (1–3 Frames)“,
  - Spec „Vorbereiten“: „GO wird immer ausgeführt (:max-wait, sonst mit dem, was bereit ist)“, „:prewarm für Simulationen“, BP §13 „Warm-up: Manager pro Viewer … LRU-Freigabe“,
  - Spec „Platzierung auf CPU und GPU“: „Datenlage: … große Populationen ziehen ihre Ops auf die GPU“,
  - BP §8 Chunked Execution: „Plugins können SIMD-Versionen liefern“, „parallel mit rayon“.
- *Problem:* Die Determinismus-Klassen kontrollieren nur die Arithmetik, also welche Ops erlaubt sind. Ebenso entscheidend sind lokale Ereignisse, und die werden nicht erfasst:
  - Ein Asset lädt auf Viewer A schneller als auf B, also ist der Slot auf B im Tick N noch Pending.
  - Ein Fehler oder Panic tritt nur auf einem Rechner auf (Treiber, VRAM, Datei fehlt). Dort gilt „hold“, die anderen rechnen weiter.
  - Ein Readback ist auf A 1 Frame alt, auf B 3 Frames.
  - Der Warm-up-Manager hat auf A die Simulation schon vorlaufen lassen, auf B wegen LRU nicht.
  - Die automatische Platzierung legt eine große Population einer `:exact`-Island auf die GPU, also in Float-Arithmetik.
  - Ein Plugin liefert eine AVX2-Variante auf x86 und eine NEON-Variante auf ARM.

  Jeder dieser Fälle erzeugt eine Divergenz, die zwar Hash-geprüft und geheilt, aber nie verhindert wird.
- *Warum es zählt:* Divergenz wird damit zum Regelfall. Der Croquet-Bericht §8.2 sagt genau das. Die Heilung kostet bei jedem Vorkommen einen Snapshot-Transfer, ein Nachrechnen und einen sichtbaren Crossfade auf einem Ausgang.
- *Lösung:* Eine Regel „Replikations-Hygiene“ in die Spec, die der Typcheck durchsetzt:
  1. In replizierten Islands sind Readiness, Fehler und Pending keine lokalen Slot-Zustände, sondern Log-Ereignisse. Der Server sammelt die Bereitschaft (wie bei der Zwei-Phasen-Revision) und legt den Tick fest, ab dem ein Asset als „da“ gilt.
  2. Ein lokaler Fehler in einer replizierten Island lässt die Island auf diesem Viewer *anhalten* und die Heilung anfordern, statt lokal „hold“ zu fahren. Render-Islands dürfen „hold“ weiterhin lokal nutzen.
  3. Readback in replizierten Islands nur mit festem, deklariertem Tick-Versatz (blockierend auf Tick N+k) oder gar nicht.
  4. Die Platzierung ist durch die Replikationsklasse begrenzt: In `:exact` keine automatische GPU-Platzierung von Float-Ops.
  5. `:deterministic` für native Plugins nur mit einer Pflicht-Testsuite: gleiche Hashes auf der CI-Matrix, sonst Ablehnung.
  6. Prewarm von Simulationen in replizierten Islands ist ein Log-Ereignis.

  Medien-Ports siehe H7.

**K4 – Die Zustellregel mit rationaler Zeit widerspricht der Ankunftsordnung am Server**
- *Ort:* Spec „Replikation“: „Zeit zwischen Islands: … Eine Nachricht, gesendet zur Zeit t, erreicht den ersten Empfänger-Tick mit Zeit echt größer t“, dagegen Spec „Tick-Log“: „Die Ankunftsreihenfolge beim Server ist maßgeblich“ und BP §12 „der Server ordnet nach Ankunft und vergibt Ticks“. Das Beispiel `Sensors` (200 Hz, `{:role :sensor}`) sendet an `World` (120 Hz, `:each-viewer`).
- *Problem:* Für eine Island auf einem anderen Rechner ist die Sendezeit t die Show-Zeit ihres eigenen Ticks. Die Nachricht erreicht den Server physisch später, nach Netz-Latenz und Scheduling. Bis dahin hat der Server Ticks der Empfänger-Island mit Zeit > t womöglich schon ins Log geschrieben und verteilt. Die Regel lässt sich dann nur auf zwei Wegen einhalten:
  - Der Server hält die Ticks des Empfängers zurück, bis alle möglichen Sender bestätigt haben, dass sie über t hinaus sind (Lockstep bzw. konservative Synchronisation nach Chandy-Misra). Das kostet die Latenz des langsamsten Senders, und ein ausgefallener Sensor blockiert die Welt.
  - Oder die Regel wird gebrochen und die Nachricht landet in einem späteren Tick.

  Die Spec schreibt beides gleichzeitig vor. Auch das Croquet-Papier lässt die „Kausalität zwischen Islands“ offen (§8.6).
- *Warum es zählt:* Die Regel ist die Grundlage für Replay-Gleichheit über Island-Grenzen und für konsistente Snapshots. Ist sie nicht implementierbar, sind beide nicht definiert.
- *Lösung:* Zwei Zustellklassen definieren:
  1. *Intern deterministisch*: Sender und Empfänger werden auf denselben Replikaten berechnet. Dann gilt die k/f-Regel, lokal und ohne Netz.
  2. *Extern*: Der Sender ist nicht repliziert oder sitzt woanders, also Sensor, Actor, Tablet, Pipeline. Dann bestimmt allein der Server-Ankunftstick. Die Quellzeit t steht nur als Datum in der Nachricht (z. B. für Quantisierung oder Interpolation, wie in Croquet §7.5 empfohlen).

  Dazu eine dokumentierte Tie-Break-Regel innerhalb eines Ticks (Server-Ankunft, dann Quell-ID, dann Quell-Sequenz). Für externe Sender kein Warten.

**K5 – Laufzeit-Topologie ungeklärt: Prozesse, GPU-Teilung, Bevy**
- *Ort:*
  - BP §12 „Show: getrennte Prozesse pro Rolle, auch auf einem Rechner“,
  - Spec „Islands“: `Render … :in [(world (sample World :state) :mode :interpolate)]` mit `:placement :local`,
  - BP §13 „Ausgabeprozess … separater Prozess pro Viewer, reicht Frames durch (Shared Texture)“,
  - BP §2 „Der Core (Modell, Typcheck, Interpreter, GPU-Executor) hängt nur an wgpu“, dagegen BP §2 „DAG-Interpreter: Ein exklusives System … damit Kernels &mut World bekommen“ und BP §9 „Experimentelle wgpu-Features werden … über Bevys WgpuSettings angefordert“,
  - BP §2 „Ein Bevy-Plugin registriert in build() alles zu seinen Node-Typen“.
- *Problem:*
  1. Render-Islands lesen den World-Zustand, und der liegt zum großen Teil auf der GPU: Canvas, Partikel, Texturen. Laufen World und Render in getrennten Prozessen, braucht man prozessübergreifendes Teilen von GPU-Ressourcen samt Synchronisation (Fences/Semaphoren). wgpu bietet dafür keine portable API. Es geht nur über backend-spezifische, unsafe hal-Interop pro Backend (Vulkan External Memory, DX12 Shared Handles, Metal IOSurface). Dass das im Detail geht, ist [zu prüfen], aber es ist schon als Spike gelistet (BP §17), während die Spec bereits darauf baut.
  2. Der separate Ausgabeprozess schützt vor Abstürzen der Anwendung, nicht vor einem GPU-Hang. Ein TDR unter Windows setzt in der Regel den ganzen Adapter zurück, und dann verlieren alle Prozesse ihr Device, also auch der Ausgabeprozess. Zusätzlich kostet er typischerweise einen Frame Latenz.
  3. „Core hängt nur an wgpu“ stimmt nicht: Der Interpreter ist ein Bevy-System mit `&mut World`, Plugins sind Bevy-Plugins, Features kommen über Bevys `WgpuSettings`. Teilen sich Core und Bevy ein Device, gibt Bevy die wgpu-Version vor. Der Core kann wgpu nicht unabhängig aktualisieren, die Entkopplung ist also nur Schein. Ob Bevy 0.20 wgpu 30 nutzt, steht in keinem der Berichte (nannou 0.20 steht auf Bevy 0.19 und wgpu 29).
  4. Entwicklung („eine Exe, Engine- und Editor-Thread“) und Show („getrennte Prozesse pro Rolle“) haben verschiedene Topologien. Fehler an Prozessgrenzen treten dann erst auf der Bühne auf.
- *Warum es zählt:* Das ist das Fundament jeder Zeile Laufzeitcode. Ein später Wechsel bedeutet, Scheduler, Ressourcenverwaltung, Executor und Plugin-API neu zu schreiben.
- *Lösung:*
  - Verbindlich festlegen: **ein Prozess pro GPU und Rechner** mit allen Islands, Render-Islands und Ausgängen. Islands sind Tasks bzw. Threads in diesem Prozess. Zusätzliche Prozesse nur für Dinge ohne GPU-Teilung: Device-Actors, Pipelines mit CPU-Frames, Editor-UI.
  - Den Ausgabeprozess aus Spec und BP streichen und durch einen Watchdog ersetzen. Bei Ausfall schaltet er auf ein vorab geladenes Notbild in einem eigenen Prozess mit eigenem Fenster bzw. Overlay, ohne geteilte Textur, oder auf eine Hardware-Matrix.
  - Entwicklung und Show mit derselben Topologie betreiben.
  - Bevy aus dem MVP nehmen (siehe Ü1). Der eigene Host läuft auf wgpu und winit. Den Interpreter von Bevys `World` lösen und die Plugin-API ohne Bevy definieren (`#[node]` registriert in einer eigenen Registry). Ein Bevy-Adapter kommt später als optionaler Szene-Renderer, der auf eine Textur rendert.

### Hoch

**H1 – Die Zwei-Phasen-Revision ist für Live-Coding zu langsam, und „einmal kompilieren, Artefakte verteilen“ geht bei verschiedenen GPUs nicht**
- *Ort:* Spec „Replikation“: „Revisionen im Log … Server kompiliert einmal und verteilt Artefakte per Hash, Viewer wärmen vor und melden bereit, dann Wechsel am Tick N … Meldet ein Viewer nicht bereit, wird im Show-Modus nicht gewechselt“. BP §8: Fusion abhängig von „Binding-Limits und (live) Gruppengröße“. BP §9 B: Pipeline-Cache pro Treiber.
- *Problem:*
  1. Der teure Schritt ist das Kompilieren der Pipeline im Treiber (WGSL → nativ → PSO). Das passiert zwangsläufig auf jedem Viewer und dauert je nach Treiber und Kernelgröße von Millisekunden bis Sekunden. Der Server kann WGSL bzw. IR verteilen, aber keine fertigen „Artefakte“.
  2. Hängen die Fusionsentscheidungen von den Limits der jeweiligen GPU ab, sind die Pläne auf verschiedenen GPUs verschieden. Das ist entweder ein Widerspruch zu „Platzierung … auf allen Rechnern identisch“, oder man rechnet überall mit den kleinsten gemeinsamen Limits.
  3. Latenz einer Änderung = Typcheck + Codegen + Verteilung + max(Treiber-Compile aller Viewer) + Bereit-Runde + Vorlauf bis Tick N. Der langsamste Viewer bestimmt die Latenz für alle. Beim Tippen entstehen Revisionsstürme.
  4. Ein Viewer, der nie „bereit“ meldet (fehlende Capability, Absturz), blockiert im Show-Modus stillschweigend jede Strukturänderung.
- *Warum es zählt:* Live-Coding ist ein Kernversprechen. Ein Feedback-Zyklus von über einer Sekunde ändert das Spielgefühl grundlegend.
- *Lösung:*
  - Revisionen zusammenfassen: höchstens eine je etwa 200–500 ms, die letzte gewinnt.
  - Im Develop-Modus einen „lokalen Schnellpfad“: Der Autor-Desktop wechselt sofort, und bei replizierten Islands wechselt der Cluster nachgezogen (der Desktop darf kurz abweichen, das wird markiert).
  - Timeout für die Bereitschaft mit Diagnose.
  - Fusion für replizierte Islands gegen deklarierte Mindest-Limits des Venue-Profils planen.
  - Mit Spike S2 echte Compile-Zeiten auf DX12, Vulkan und Metal messen, bevor das Protokoll festgelegt wird.

**H2 – Fehlende Watermark: „Leere Ticks stehen nicht im Log“**
- *Ort:* Spec „Replikation“ (Rechenbudget): „Leere Ticks stehen nicht im Log“. BP §12 „danach werden leere Ticks nachgeholt“.
- *Problem:* Ein Viewer kann „Tick k war leer“ nicht von „Tick k ist noch unterwegs“ unterscheiden. Ohne Heartbeat bzw. Watermark („alle Ticks ≤ n sind final“) muss er entweder warten, bis der nächste nichtleere Tick kommt, und läuft dann leer, oder er rät und divergiert. Croquet löst das mit Heartbeat-Ticks (Croquet-Bericht §3.1, §4, §8.5). In der Spec fehlt die Empfehlung, obwohl dort „Abgleich mit Croquet: erledigt“ steht.
- *Warum es zählt:* Ein Logikfehler im Kernprotokoll. Je nach Implementierung äußert er sich als Stottern oder als Divergenz.
- *Lösung:* Der Server sendet pro Island eine Watermark mit fester Rate (z. B. 60 Hz, gebündelt für alle Islands). Die Presentation Delay D muss größer sein als das Watermark-Intervall plus Jitter. `:on-late` bezieht sich auf die Watermark.

**H3 – Fehlermodell gegen GPU-Realität: kein „Nicht-Committen“ bei In-Place-State, Fehler kommen verspätet**
- *Ort:* Spec „Fehlermodell“: „defprocess-State wird bei einem Fehler im Tick nicht committet“, „GPU-Validierungsfehler sind Node-Fehler“. BP §9 D: „Verlauf: in place bei punktweisem Zugriff auf State“.
- *Problem:*
  1. Wird GPU-State an Ort und Stelle geschrieben, gibt es nach einem Fehler keinen alten Zustand mehr, der „nicht committet“ werden könnte. Das zweiphasige Verfahren bräuchte überall Double Buffering, also doppelten VRAM.
  2. wgpu meldet Validierungsfehler über Error Scopes bzw. Callbacks asynchron, im Zweifel erst Frames später. Ein ungültiger Command Buffer kostet eher den ganzen Submit als einen einzelnen Node. Fehler pro Node bräuchten Error Scopes pro Pass, deren Overhead nicht gemessen ist.
  3. „Letzter guter Wert“ für eine Textur heißt, die vorige Version aufzubewahren, also wieder doppelten Speicher.
  4. Ohne NaN-Prüfung im Show-Modus breitet sich ein NaN in einer GPU-Simulation unbemerkt aus, bis der Ausgang schwarz ist. Das ist ein „Bildinhalt“, den der Fallback per Definition nicht erkennt.
- *Lösung:*
  - Für GPU-State ehrlich definieren: Fehler in GPU-Passes führen zu einem Rollback auf den letzten Snapshot bzw. Reset der Region und nicht zu „nicht committen“. `:on-error :hold` gilt auf der GPU nur für zustandslose Passes.
  - Pro Pass-Gruppe einen Error Scope (Kosten messen).
  - Eine NaN/Inf-Bereinigung vor jedem Ausgang ist immer an, weil sie billig ist und Schwarzbilder durch NaN verhindert.
  - Device Lost: Den Wiederanlauf aus einem lokalen Snapshot als festen Teil des Designs aufnehmen.

**H4 – Der Arbitration-Stapel hat Prioritätsfehler, die mit den eigenen Beispielen kollidieren**
- *Ort:* Spec „Arbitration-Stapel“ (:base < :playback < :timeline < :cues < :sensors < :live < :park < :override), Spec „Expander“ („ein Cue startet eine Timeline“), Spec „Controls“ (`(bind crowd-energy -> intensity …)`), BP §13 Arbitration „Auf der GPU für Populationen als Compute-Pass“ gegen Spec `:exact` „Gut für: … Arbitration“.
- *Problem:*
  1. Ein Cue, der eine Timeline startet, deren Spur ein vorher getrackter Cue-Wert ist, wird nie sichtbar: Die Timeline liegt unter :cues, und Tracking hält den Cue-Wert.
  2. Ein dauerhaft gebundener Sensor (:sensors über :cues) setzt alle Cues für diesen Parameter außer Kraft, und das für immer, weil ein Sensor nie „released“.
  3. Die Automation in :playback liegt unter Timeline und Cues, `:touch`/`:latch` funktionieren also nur, solange kein Cue den Parameter je berührt hat.
  4. „Es springt nie etwas“ gilt nicht für diskrete Typen.
  5. Arbitration als GPU-Float-Compute-Pass verträgt sich nicht mit der Klasse `:exact`.
  6. `safe` weicht von der Bedeutung bei Audiokonsolen ab („der verdeckte Wert wird trotzdem geschrieben“). Ein `unsafe` nach der Show lässt Werte zu Recalls morphen, die niemand beabsichtigt hat.
- *Warum es zählt:* Der Stapel bestimmt jeden Wert auf der Bühne. Solche Fehler fallen erst in der Probe auf, und dann mit der Frage „warum tut mein Cue nichts?“.
- *Lösung:*
  - Die Priorität nicht fest pro Quellenart vergeben, sondern pro Playback bzw. Quelle mit einem Default (wie MA3, Hog, Eos; siehe Lichtpult-Bericht Top 1). Quellen gleicher Priorität werden mit LTP nach Auslösezeit kombiniert.
  - Eine Timeline, die ein Cue startet, erbt die Priorität des Cues.
  - Sensoren standardmäßig relativ (`:add`/`:mul` auf das Ergebnis darunter) statt absolut.
  - Release für diskrete Typen nach `:snap`, in der Spec ausdrücklich so benannt.
  - Arbitration für Populationen auf der GPU nur in `:visual`, oder als Integer/Fixed-Point.
  - `safe` im Sinne der Konsolen: nicht geschrieben. Die heutige Semantik bekommt einen anderen Namen, z. B. `mask`.

**H5 – „Update kompiliert nie“ gegen Expander, die beim Compile zu Graph werden**
- *Ort:* Spec „Programmer“: „Im Show-Modus: Update kompiliert nie“. Spec „Regeln für Expander“: „Hinzufügen von Cues, States, Spuren ist Struktur; … Parameter sind Werte“. BP §13 „Expander … expandieren beim Compile zu Graph mit abgeleiteten IDs“.
- *Problem:* Ein Update, das einen Parameter erstmals in einen Cue schreibt, und jedes `Store` ändern die Expansion: neuer Slot, neue Kante. Das ist also ein Compile. Bei Tracking-Cues braucht „cue-only“ außerdem einen Restore-Wert im Folge-Cue (Eos-Semantik), also eine zweite Strukturänderung. Ein Lichtpult legt Cues in Millisekunden an. Hier löst jeder neue Cue einen Compile und eine verteilte Zwei-Phasen-Revision aus (H1).
- *Lösung:* Cues, Presets, Timelines und Schedules sind **Daten**, die eine feste Laufzeit-Engine pro Expander interpretiert: Tabellen in einem Content-ähnlichen Speicher, als Log-Ereignisse geändert. Sie werden nicht zu Graph expandiert. Den Graph gibt es nur als Ansicht. Abgeleitete IDs bleiben als Adressen (`#c7k/storm/xfade`). Damit gilt „Update kompiliert nie“ tatsächlich, und das Problem mit H1 entfällt für den Bediener.

**H6 – „Live und Bake sehen gleich aus“ ist für Simulationen falsch**
- *Ort:* BP §1 Leitprinzip, BP §8 Profile („Fusionsgruppen maximal, neu optimiert“, „Literale → Konstanten“, „Enum spezialisiert“), BP §9 D („Größen relativ zur Ausgabe (rel 0.5)“), Spec „Show-Lebenszyklus“: „jeden Abend im Profil Bake neu rendern (z. B. 8K)“, Spec „Pipelines“: „Im Profil Bake … alle :drop-Regeln werden zu :block“.
- *Problem:*
  - Andere Fusion, Constant Folding und Spezialisierung ändern die Float-Rundung (FMA-Contraction, Reassoziation; Croquet-Bericht §6). Bei chaotischen bzw. akkumulierenden Simulationen (Partikel, Fluide, Feedback-Pinsel) laufen Live- und Bake-Ergebnis auseinander.
  - In 8K mit relativen Ressourcengrößen ändern sich auch die Simulationsgitter, also die Simulation selbst.
  - `:drop` → `:block` heißt: Im Bake werden Kameraframes benutzt, die live verworfen wurden.
  - Die Kamera im Bake kommt aus einer H.265-Aufzeichnung in 1080p, nicht vom Live-Signal.
- *Warum es zählt:* Ein Versprechen an Kunden bzw. für das Archiv, das nicht zu halten ist.
- *Lösung:* Das Leitprinzip präzisieren: Gleich sind nur `:exact`-Islands und rein funktionale Render-Pfade. Bake heißt: Simulationen in Originalauflösung und mit Original-Revision bzw. Original-Plan nachrechnen und nur das *Rendering* hochskalieren. Kameraframes über die aufgezeichnete Zuordnung Tick ↔ PTS wählen, nicht über `:block`. Für Projection Painting den Canvas als Funktion der Striche entwerfen, ohne akkumulierendes Feedback (siehe H10). Dann ist ein 8K-Bake aus Vektordaten tatsächlich möglich.

**H7 – Medien-Verweise in replizierten Islands: Die Taint-Regel ist nicht durchsetzbar, und `:cam` ist ein Log-Port, der lokal gefüllt wird**
- *Ort:* Spec „Grenzen: Ports“: „Aus :in ergibt sich das Schema des Tick-Logs“ und „Medien-Ports dürfen Bild und Rendering beeinflussen, nicht den simulierten Zustand“. Beispiel `World :in [(cam CameraFrame :mode :latest)]` und Pipeline `(to-island World :port :cam :sync :nearest-pts …)`.
- *Problem:*
  1. Jeder `:in`-Port gehört laut Spec zum Log-Schema. `:cam` wird aber pro Viewer lokal von einer Pipeline gefüllt, mit lokalen Drops und lokaler PTS-Wahl. Der Port ist damit gleichzeitig Log-Input und lokaler Input.
  2. „Darf nicht in den Zustand fließen“ bräuchte eine Informationsfluss-Analyse (Taint-Typen) im Typsystem. Die ist nicht spezifiziert. Ohne sie ist die Regel eine Hoffnung.
  3. „Frame 4711 von StageCam“ setzt voraus, dass alle Viewer denselben Frame unter derselben Nummer haben. Bei NDI-Empfang pro Viewer mit eigenen Drops stimmt das nicht.
- *Lösung:*
  - Eine eigene Portklasse `:local` (nicht im Log), mit Typ-Markierung `Local<T>`. Der Typcheck verbietet, dass ein `Local<T>` in `defprocess`-State oder Log-Ausgänge einer replizierten Island fließt.
  - Wo Medien den Zustand beeinflussen sollen: ein Feature-Extraktor auf genau einem Knoten, der Ergebnisse als Log-Input schreibt (Croquet-Bericht §7.4).
  - Die Frame-Identität kommt aus Quell-PTS und Asset-Hash, nicht aus lokalen Zählern.

**H8 – Forks: promote einer lokalen Fork mit reduzierter Qualität ist undefiniert**
- *Ort:* Spec „Fork“: `(fork World :as blind :mode :follow :placement :local :quality {:scale 0.5 :tick (hz 60)})`, „promote den ganzen Zustand“. BP §13 „promote tauscht Zustand per Crossfade“.
- *Problem:* Eine Fork mit 60 Hz und halber Auflösung auf *einem* Desktop hat einen Zustand, der zur Live-Island (120 Hz, volle Auflösung, auf N Viewern) nicht passt. „promote“ hieße: einen degradierten GPU-Zustand über das Netz an alle Viewer übertragen und dort mit anderer Rate weiterrechnen lassen. Danach gibt es keine gemeinsame deterministische Herkunft mehr. Bei `:visual` divergiert die Fork ohnehin vom Live-Zustand. Der Dreiwege-Merge löst nur die Struktur, nicht den Zustand.
- *Lösung:* `promote` aus dem MVP streichen. `apply` ist eine normale Revision mit Zustandsübernahme per ID, und das genügt für LLM-Vorschläge. Falls `promote` später kommt: nur für Forks in derselben Qualität und Tick-Rate, die auf allen Replikaten repliziert laufen, also als „Revision R′ rückwirkend ab Fork-Tick, alle rechnen nach“, mit Kostenwarnung.

**H9 – Server-Failover: Welt hält an, Aufholen verzerrt, Zeugenprotokoll und Actor-Replikation sind unspezifiziert**
- *Ort:* Spec „Optional“: „Server-Standby … repliziert Tick-Log und Actor-Zustand; Viewer als Zeugen gegen Split-Brain; Welt hält an, Render läuft weiter, danach Aufholen“. BP §12 („für drei Server Konsens über openraft“, „danach werden leere Ticks nachgeholt“).
- *Problem:*
  1. Während des Wechsels friert das Painting auf der Bühne ein, während Julia weitermalt. Danach kommen alle gepufferten Striche in einem Tick an (Ankunftsordnung), und das Bild springt.
  2. „Leere Ticks nachholen“ heißt schnell vorspulen, was auf dem Ausgang sichtbar ist. Bei Timecode-gebundenen Shows ist das Pflicht, bei freien Simulationen schadet es. Der Croquet-Bericht §7.6 empfiehlt `:on-outage :catch-up | :pause`, übernommen wurde nur das Aufholen.
  3. Offen ist, ob der Server einen Tick erst nach Bestätigung durch den Standby verteilt (sonst geht Log verloren, Croquet-Bericht §7.6) und wie der neue Primary das Log-Präfix der Zeugen rekonstruiert.
  4. Mit zwei Servern und Viewern als „Zeugen“ ist das ein selbstgebautes Quorum-Protokoll ohne Epochen bzw. Fencing-Tokens. Bei einer Partition (Server A + Viewer 1 gegen Server B + Viewer 2) gibt es Gleichstand.
  5. Actors sind nichtdeterministisch, ihr Zustand wird repliziert. Ob der replizierte Actor-Zustand zum replizierten Log-Präfix passt (Transactional Outbox), ist nicht definiert.
  6. Drei Server pro Venue für ein Team von zwei Personen sind betrieblich unrealistisch.
- *Lösung:*
  - Failover aus dem MVP-Kern nehmen.
  - Später: **Viewer-Autonomie** statt Anhalten (Videomischer-Bericht Top 4). Leere Ticks sind deterministisch, also rechnen Viewer nach der PTP-Uhr weiter. Der neue Server übernimmt die höchste Watermark der Zeugen als Startpunkt, und neue Inputs kommen in die darauf folgenden Ticks.
  - Leader-Wechsel mit Epochen-Nummern in jedem Log-Eintrag, Ticks erst nach Standby-Ack verteilen.
  - Actors, deren Zustand zählt, schreiben ihn ins Log bzw. in den Content-Store, statt dass Actor-Zustand repliziert wird.

**H10 – Presentation Delay und Verteilungspfad kosten Latenz genau im Kern-Anwendungsfall**
- *Ort:* Spec „Replikation“: „Presentation Delay … Jeder Ausgang zeigt jetzt − delay … Ausgänge der Klasse :performer ohne Verzögerung … Ton bekommt denselben Delay“. Spec „Geräte an Desktops“ (`:local-predicted` nur auf dem Desktop). Port-Modus `:interpolate` („ein Quell-Tick Latenz“).
- *Problem:* Malt Julia mit Blick auf die Projektion, summiert sich die Latenz von Stift zu Wand (eigene Schätzung): 1€-Filter und fit-curve, Weg zum Server, Tick-Quantisierung (bis 8,3 ms), D (nach Croquet-Empfehlung p99,9-Jitter plus Decode plus Scanout), `:interpolate` (+1 Tick), Pipelined Rendering (+1 Frame), Eingangsverzögerung des Beamers. Grob kommt man auf 70–130 ms. Das ist für Zeichnen deutlich spürbar. Das Overlay mit `:local-predicted` hilft nur auf dem Desktop-Monitor. Dazu kommt: „Ton bekommt denselben Delay“ ist bei einer Live-Band im Raum falsch.
- *Lösung:*
  - D gilt pro *Gruppe synchroner Ausgänge*, nicht pro Venue. Werden alle Bühnenausgänge von einem Viewer bedient (der häufige Fall), ist D = 0 und der Render läuft direkt auf dem neuesten Tick.
  - Ton nur für Zuspielungen verzögern.
  - Ein Latenzbudget von Stift zu Wand als messbares Ziel festlegen (Spike S1) und jede Architekturentscheidung daran messen.
  - Overlay-Rückzug zum *Präsentationszeitpunkt* des Ticks, nicht bei Ankunft. Sonst flackert das Overlay, wenn der Desktop die Welt mit Verzögerung zeigt.

**H11 – Blend-Zonen über mehrere Viewer brauchen Framelock, und wgpu liefert kein Present-Timing**
- *Ort:* Spec „Replikation“: „Blend-Zonen: Überlappen Beamer verschiedener Viewer, sind :visual-Abweichungen als Doppelbild sichtbar“, „gemeinsame Uhr (PTP …; Framelock wo vorhanden)“.
- *Problem:* Auch identischer `:exact`-Inhalt zeigt in einer Blend-Zone zweier Rechner Versatz und Tearing, weil die Scanouts zweier GPUs ohne Genlock bzw. Swap-Lock frei laufen und bis zu einer Bildperiode (16,7 ms) auseinanderdriften. PTP synchronisiert die Uhren, nicht den Scanout. „Jetzt − delay“ setzt außerdem voraus, dass man den Präsentationszeitpunkt eines Frames kennt. wgpu bietet keine Present-Timing- bzw. Frame-Statistik-API und keinen Zugriff auf Swap-Groups [zu prüfen, Stand meines Wissens]. Mehrere Ausgänge mit unterschiedlicher Bildrate in *einem* Prozess (60-Hz-Beamer plus 50-Hz-LED) brauchen getrennte Present-Threads.
- *Lösung:* In Spec bzw. Venue festschreiben: Blend über Rechnergrenzen nur mit Hardware-Framelock (z. B. Quadro Sync, über native Interop) oder mit beiden Beamern am selben Viewer. Das Stage-Modell soll das *für jede* Klasse prüfen, nicht nur für `:visual`. Present-Timing per Spike prüfen (native Extensions über `as_hal`). Ein Present-Thread pro Ausgang.

**H12 – WASM-Editoren im selben Protokoll wie native Clients**
- *Ort:* BP §12 „Transport quinn (QUIC) im LAN, iroh für WAN“, „Membership und Presence über chitchat oder foca“, „editor (WASM, CPU-UI ohne Spielwelt, ggf. NDI-Stream)“. Spec „Previz … im Editor und im WASM-Editor“ mit Quelle `:live`, Spec „Determinismus-Regeln“: „kanonische NaNs in WASM, CI vergleicht Hashes … auf … WASM“.
- *Problem:*
  1. Browser sprechen kein rohes QUIC/UDP, nur WebTransport (HTTP/3), WebRTC oder WebSocket. quinn ist kein WebTransport-Server, chitchat/foca (UDP-Gossip) ist im Browser nicht möglich, iroh im Browser läuft nur über Relays.
  2. WebTransport mit selbstsignierten Zertifikaten im Offline-Venue-LAN geht nur über `serverCertificateHashes`, und dann mit maximal 14 Tagen Gültigkeit des Zertifikats. Das ist ein Betriebsproblem.
  3. NDI im Browser gibt es nicht.
  4. BP sagt „ohne Spielwelt“, die Spec verlangt Previz mit `:live` und WASM-Determinismus, also replizierte Islands im Browser auf WebGPU. Das ist ein Widerspruch.
- *Lösung:*
  - Ein Gateway auf dem Server: WebTransport bzw. WebSocket für Browser-Clients, mit demselben *Nachrichtenschema* und anderem Transport. Presence für Browser über das Gateway.
  - Video zum Browser per WebRTC oder MJPEG.
  - Festlegen, dass WASM-Clients keine replizierten Islands rechnen. Previz im Browser zeigt einen gestreamten Zustand bzw. Video. WASM aus der Determinismus-CI streichen.

**H13 – Sicherheit und Authentifizierung fehlen**
- *Ort:* Spec „Rollen und Rechte“ („Der Server prüft jedes Delta und Event“), BP §12 („iroh für WAN und Fernwartung“), Spec „Inhalte und Kunden“ (Kunden-UI im Browser), Spec „LLM als Mitarbeiter“.
- *Problem:* Rechte gibt es, aber es fehlt alles, was sie wirksam macht:
  - Identität und Login, Schlüssel- und Zertifikatsverwaltung, Transportverschlüsselung im LAN,
  - Schutz der Kunden-UI in Museumsnetzen, Absicherung der Fernwartung,
  - Signaturen für Bundles und native dylibs (beliebiger Code),
  - Rate-Limits gegen fehlerhafte Clients.

  Inputs über OSC, MIDI und Art-Net sind von Natur aus nicht authentifiziert. Jeder im Venue-WLAN kann „GO“ senden. Dazu kommt ein LLM-spezifisches Risiko: Das LLM liest CMS-Inhalte und Previz-Bilder von Kunden. Darin enthaltene Anweisungen (Prompt Injection) könnten Generator-Tools auslösen.
- *Lösung:* Ein eigener Abschnitt „Sicherheit“:
  - Geräteidentität per Schlüsselpaar (iroh-NodeId bzw. QUIC-mTLS), Personenidentität per Login mit Rollen.
  - OSC/MIDI-Eingänge nur auf deklarierten Interfaces bzw. Quellen (Allowlist in der Venue).
  - Signierte Bundles.
  - Für das LLM: Inhalte sind Daten, Tool-Rechte pro Modus, keine Generator-Ausführung, die aus Content-Text abgeleitet ist, ohne Bestätigung durch einen Menschen.

**H14 – Panic und Blackout hängen am Server und am Tick-Log**
- *Ort:* Spec „Optional“: „Panic … Cue bzw. Stack auf :override“, Spec „Schutz gegen Fehlbedienung“, Spec „Not-Halt und Freigaben kommen erst mit bewegter Technik“.
- *Problem:* Panic ist ein Cue und damit ein Log-Ereignis über den Server. Hängt der Server oder das Netz, gerade wenn man Panic braucht, wirkt es nicht. DMX geht heute schon an Strobe, Haze und eventuell Laser. Laut Showcontrol-Bericht C5/Top 6 sind ein sicherer Zustand und eine Grenze hinter allen Ebenen unverzichtbar.
- *Lösung:* Einen lokalen Panic- bzw. Blackout-Pfad *an jedem Ausgang* und in jedem Device-Actor (Taste bzw. Hardware-Eingang direkt am Viewer, ohne Log, selbsthaltend), danach als Ereignis nachgemeldet. Einen Grand-Master bzw. ein `:limit` pro Ausgabe, immer vorhanden, auch wenn nicht konfiguriert. `defsafe-state` als Minimalform in v0 aufnehmen.

**H15 – Typsystem mit großem Forschungsanteil**
- *Ort:* Spec „Typsystem“ (HM mit Typklassen, inkrementell, Row-Types, HasField, Multi-Parameter-Interfaces mit assoziierten Typen, polymorphe Literale, Lifting als Rückfall, bidirektionale Koerzionen), BP §7, BP §17 („Typcheck mit Diagnosen … ca. 1–1,5 Monate“).
- *Problem:* Die Kombination von Multi-Parameter-Typklassen mit assoziierten Typen (`(Mul a b) (type Out)`), polymorphen Literalen, Koerzionen und „Instanz vor Lifting“ macht die Inferenz mehrdeutig und *nicht monoton*. Eine neue Instanz ändert die Bedeutung bestehenden Codes stillschweigend, etwa von geliftet zu instanzbasiert. Die Fehlermeldungen werden für Menschen und LLM schwer verständlich. Für diese Kombination gibt es keine Bibliothek (Rust-Landscape: „Selbst bauen“). Anderthalb Monate dafür einzuplanen ist unrealistisch.
- *Lösung:*
  - Für v0 einparametrige Interfaces. Ausgabetypen für die eingebauten numerischen Operationen über eine feste Überladungstabelle (wie die Builtins in WGSL).
  - Lifting nur explizit per Regel: eine Op auf `(List T)`, wenn keine Listen-Instanz deklariert ist, entschieden zur Definitionszeit der Op und nicht der Instanzsuche.
  - Row-Types und HasField später.
  - Polymorphe Literale nur für Skalare und Vektoren (siehe G1).

**H16 – Viele Begriffe sind doppelt belegt, das schadet gerade einer „LLM-nativen“ Sprache**
- *Ort:* Spec durchgehend.
- *Problem:* Für ein LLM sind gleiche Wörter mit verschiedener Bedeutung eine Quelle für Fehler. Gefunden:
  - **group**: Graph-Gruppe ohne Semantik / `defgroup` (Selektion) / `(group :all …)` in Cues / `(group :fx :blend :add …)` in compose
  - **hold**: `:on-error :hold` / Port-Modus `:hold` / Hold-Resume von Cues / `:on-late :hold` / `:guard :hold` / BP `when … :otherwise :hold` / Timecode `:then :hold`
  - **Emitter**: Replikations-Emitter (`:emitter :auto`) / Partikel-Emitter in Selektionen
  - **Stage**: `defstage` (Venue) / Bevy-Render-Stages (`:pre-opaque`) / Pipeline-Stages (`#[stage]`) / `.stage`-Datei
  - **Pipeline**: `defpipeline` (Medien) / GPU-Pipelines (Pipeline-Cache, Pipeline-Manifest, `.pipelines/`) / Pipelined Rendering
  - **Rolle**: Rechnerrollen (server, viewer, input) / Personenrollen (painter, animator, light-op) / Rechteträger (customer, llm). Die Spec mischt das in einer einzigen Liste.
  - **Platzierung/Placement**: CPU/GPU-Platzierung (`:on :gpu`) / Rechner-Placement (`:placement`)
  - **:device**: GPU-Platzierung der Island / Eingabegerät (`:device "wacom-julia"`, `defdesk :device`)
  - **Layer/Ebene**: Arbitration-Ebenen / compose-Layer / „vier Ebenen von Änderungen“
  - **State**: defprocess-State / `states`-Expander / Actor-`:state` / `(state :feld …)` / Island-Name `WorldState`
  - **:mode**: Port, Fork, Automation, Modulator, Betriebsmodus
  - **follow, freeze, update, snapshot, export, fallback**: je zwei bis vier Bedeutungen
  - **Namenskollision im Beispiel**: `(defbus Main-Out …)` und `(defcompose Main-Out …)`, dazu `cues Main` und die Island `Show` neben dem Modus `:show`
- *Lösung:* Ein Glossar mit genau einer Bedeutung pro Wort, das der Linter durchsetzt. Umbenennungsvorschläge:
  - `defgroup` → `defset`
  - compose-`group` → `stack`
  - Cue-`group` → `together`
  - `:emitter` → `:speaker`
  - `defpipeline` → `defstream`
  - Rechnerrollen → `node-kind`, Personenrollen → `role`
  - Port-Modus `:hold` → `:last`

  Glossar und Linter auch dem LLM als Kontext mitgeben.

### Mittel

**M1 – Wahrheit: Text oder Modell?**
- *Ort:* Spec „Leitprinzipien“: „Der Text ist die Wahrheit“. BP §6: „Das Patch-Modell im Speicher ist die Wahrheit; der Text ist seine kanonische Projektion“. BP §1: „Wo Blueprint und Spezifikation abweichen, gilt die Spezifikation“. BP §6 baut aber die ganze Delta-Pipeline auf dem Modell auf.
- *Problem/Lösung:* Das wirkt sich auf den Datei-Watcher, Merge, das Format-on-Save-Rennen mit Fremd-Editoren und Auto-Commits aus. Festlegen: Zur Laufzeit ist das Modell maßgeblich. Persistiert wird der Text, der Text ist die Wahrheit für git. Die Invariante `parse(print(m)) == m` ist die Brücke. Den Watcher im Show-Modus sperren, damit ein `git checkout` keine Revision auslöst.

**M2 – Effektreihenfolge per Textreihenfolge gegen topologischen Schedule**
- *Ort:* Spec „Reihenfolge der Effekte. Die Textreihenfolge ist die semantische Reihenfolge der Effekte … Umordnen ist ein Struktur-Delta“. BP §2: „Schedule: einmal pro Strukturrevision topologisch sortiert“. BP §6 Delta-Operationen (kein Umordnen, nur `move`, unklar ob Layout oder Reihenfolge). BP §6: „neue Einträge kommen ans Ende“, dagegen Spec: „reine Nodes direkt vor ihrem ersten Verbraucher, Effekte am Ende ihres Blocks“.
- *Lösung:* Effekt-Kanten als eigene Abhängigkeitsart ins Modell aufnehmen (Sequenzkanten zwischen Effekten auf dieselbe Ressource), der Schedule respektiert sie. Delta-Operation `reorder-effect`. Eine Einfügeregel für Spec und BP.

**M3 – Druckregeln weichen ab**
- *Ort:* Spec „Regeln des Printers“ (`|>` ab drei Nodes, let ab zwei Verbrauchern oder Namen) gegen BP §6 (`|>` für jede Kette über den primären Input, fehlende Labels werden „sprechend vergeben“).
- *Lösung:* Die Regel nur an einem Ort pflegen (Spec), der BP verweist darauf. Automatisch vergebene Labels sind fraglich, weil sie Namen erzeugen, die später „einmal benannt, bleibt er let“ festschreiben.

**M4 – Beispiele verstoßen gegen die eigenen Regeln**
- *Ort und Befund:*
  - `(defisland Painting … (receive #r2x StrokePoint :mode :all))` liest im Körper, obwohl Ports laut Spec im Kopf deklariert werden. `defsignal crowd-energy` benutzt `receive` außerhalb jeder Island.
  - `(defactor Tablet … (|> (device-samples) (one-euro …) (fit-curve …) (send-to Painting :strokes)))`: ein Actor ohne `on`-Handler und ohne `defmessages`, mit zustandsbehafteten Filtern. Das widerspricht direkt „In Actors … nicht erlaubt: defprocess (braucht einen Tick)“.
  - Er sendet „StrokeSegment + StrokeTail“ an *einen* Port, `World` deklariert aber zwei Ports (`strokes`, `tail`) mit verschiedenen Typen, und das Ziel heißt einmal `Painting`, einmal `World`.
  - `Render :in [(world (sample World :state) :mode :interpolate)]`: An der Typposition steht ein Ausdruck. `:interpolate` auf `WorldState` würde ein `Lerp` für den ganzen Weltzustand samt Texturen verlangen.
  - „IDs stehen in der Datei immer“, aber fast kein Beispiel trägt IDs (`(time)`, alle cues/presets/defsignal). Abgeleitete IDs wie `#c7k/storm/xfade` setzen eine Basis-ID am `cues`-Form voraus, die fehlt.
  - Platzierung des Tabletts: Text „Eingabegeräte hängen meist an Desktops“, Beispiel `{:role :input}`.
  - `:fallback` steht in der Tabelle an der Island, im Beispiel in `defcompose`.
- *Warum es zählt:* Bei einer LLM-nativen Sprache sind Beispiele Trainingsdaten. Inkonsistente Beispiele erzeugen inkonsistenten Code.
- *Lösung:* Alle Beispiele durch Parser und Typcheck laufen lassen (Doctest), sobald der Parser steht, bis dahin von Hand korrigieren. Für kontinuierliche Eingaben eine vierte Ausführungsart klären, z. B. eine Input-Island mit `(hz 240)` und `:placement :local` statt eines Actors.

**M5 – v2-Reste im Blueprint**
- *Ort und Befund:*
  - BP §1: „v2 hält die Entscheidungen … fest. Editor und Layout, Export und Boygrouping sind noch offen (Abschnitt 12)“. Die Tabelle hat nur die Spalten v1 und v2.
  - Das Leitprinzip „Determinismus, wo das Boygrouping ihn braucht: stabile Kompaktierung, feste Reduktionsbäume, Zeit vom Master“ widerspricht den Determinismus-Klassen: Feste Reduktionsbäume machen GPU-Float nicht bitgleich (Croquet-Bericht §6).
  - BP §17 „Boygrouping (offen)“: „Clients kompilieren nicht selbst“, „I/O nur auf dem Master“, „gemeinsamer Reset an einem Cue oder Berechnung auf dem Master“. Das widerspricht v3 (Viewer rechnen, `:resimulate`).
  - BP §17 widerspricht sich selbst („Noch zu entscheiden sind … Boygrouping“ und direkt danach „Boygrouping … entschieden“).
  - Verweis „Spezifikation, Abschnitt 12“: Die Spec hat keine Nummern.
  - Spec „Offene Punkte … als Nächstes zu klären“ listet Typen, Fehlermodell, Actor-Körper, Island-Grenzen und Pipelines. Alle sind inzwischen beschrieben.
  - BP §2: „Fusion von Inseln zu Bevy-Systems“, wobei „Insel“ etwas anderes meint als „Island“.
  - Das Diagramm „Auf einen Blick“ zeigt noch v2: ein Rechner, kein Log, Werte direkt in den Executor, Bevy als Ziel.
- *Lösung:* Die v2-Teile des BP in einen Anhang „Historie“ verschieben, und Diagramm und Leitprinzipien auf v3 bringen.

**M6 – Snapshots: „keine Übertragung“ gegen Heilung und Late Join; Speicherbedarf; konsistenter Schnitt mit Actors**
- *Ort:* Spec „Seek und Late Join“: „speichert lokal auf jedem Viewer (alle rechnen identisch, keine Übertragung)“, gegen Spec „Prüfen und heilen … Minderheit holt einen Snapshot … von der Mehrheit“ und BP §12 „übertragen wird nur beim Late Join“. Spec „(snapshot :at T) erzeugt einen konsistenten Schnitt aller Islands“.
- *Problem:*
  - `:visual`-Islands rechnen gerade *nicht* identisch, und `:resimulate` „exakt“ gilt nur für `:exact`.
  - Ein Fluid-Zustand von 1 GB alle 30 s ergibt grob 120 GB pro Stunde ohne Aufbewahrungsregel. Der Readback dafür kostet ohne Aufteilung in Chunks Frames.
  - Was zum „konsistenten Schnitt“ gehört, ist offen: `:local`-Islands, Actors (nichtdeterministisch, Zustand geht beim Absturz verloren), Pipelines.
- *Lösung:* Die Snapshot-Semantik pro Klasse definieren. Aufbewahrung festlegen (Ring der letzten n Snapshots plus Abschnittsanfänge). Nur akkumulierten Zustand speichern (Croquet-Bericht §7.3). Den Schnitt ausdrücklich auf replizierte Islands plus Log begrenzen. Actors liegen außerhalb, ihr relevanter Zustand gehört in den Content-Store.

**M7 – Emitter mit deterministischen IDs: Deduplizierung geht bei externen Geräten nicht**
- *Ort:* Spec „Senden“: „Aus replizierten Islands sendet nur der Emitter … Duplikate beim Emitter-Wechsel werden verworfen. Lokale Effekte sendet jede Kopie selbst“.
- *Problem:*
  - Art-Net, sACN, OSC und MIDI-Empfänger deduplizieren nicht.
  - Beim Wechsel muss der neue Emitter wissen, was der alte schon gesendet hat. Dafür braucht jede Kopie einen Ausgangspuffer bis zur Bestätigung, und der ist nicht spezifiziert.
  - Bei `:visual` sendet der neue Emitter *andere* Inhalte unter denselben IDs, also ein inhaltlicher Sprung.
  - Offen ist, wann gesendet wird: zur Simulationszeit oder zur Präsentationszeit (jetzt − D). Licht muss zur Projektion passen.
  - „Lokale Effekte“ sind nicht klassifiziert.
  - Das Beispiel `(lighting DmxFrame :to Lighting …)` von einer Island auf jedem Viewer an einen Actor auf dem Server bekommt eine undefinierte Latenz.
- *Lösung:*
  - Externe Ausgaben laufen über einen Device-Actor mit Sequenznummer, der Lücken bzw. Duplikate am Übergang selbst behandelt.
  - Senden zur Präsentationszeit mit gemeinsamer Uhr.
  - Effekt-Klassen `:once` (Emitter) und `:local` (jede Kopie) am Effekt-Node deklarieren.
  - Ausgangspuffer bis Server-Ack.

**M8 – Datagramme und Transport**
- *Ort:* Spec „Kanal … :latest (Werte, Datagramm)“, BP §3/§12.
- *Problem:*
  - QUIC-Datagramme (RFC 9221) passen in genau ein Paket (≈1200–1450 Byte) und werden nicht fragmentiert. Eine Pose mit 30 Personen (≈20 KB) passt nicht hinein.
  - Läuft das Tick-Log über *einen* zuverlässigen Stream, blockiert ein verlorenes Paket alle Islands (Head-of-Line). Im WLAN, etwa beim Tablet-Desktop, gibt das Jitter von 10–100 ms.
  - PTP über WLAN ist unbrauchbar.
- *Lösung:* Ein Stream pro Island. Inputs per Datagramm mit redundanter Wiederholung bis zum Ack (Fiedler, Croquet-Bericht §7.6), große Werte per Stream. Für Performer-Desktops Kabel verlangen bzw. D entsprechend ansetzen.

**M9 – Uhren: Audio-Drift, externe Ticks gegen k/f**
- *Ort:* Spec „Ticks“ (`(block n)` replizierbar, `(external …)`), „Tick k bei k/f als rationale Zahl“, „Ton bekommt denselben Delay“.
- *Problem:* Der Quarz eines Audio-Interfaces driftet gegen PTP bzw. die Show-Zeit. Eine Island mit `(block n)` läuft entweder mit dem Gerät (und weicht von k/f ab) oder braucht Resampling. MIDI-Clock-Ticks folgen keinem festen f. Die Zeit wird aus k berechnet *und* „kommt aus dem Log“. Welche Angabe gilt bei Abweichung?
- *Lösung:* Show-Zeit ist allein k/f. Externe Takte sind *Signale* (Kurven der Taktposition), keine Tick-Quellen für replizierte Islands. Audio-Islands nur `:local` mit adaptivem Resampling am Übergang. Die Zeit nicht ins Log schreiben, sondern daraus berechnen.

**M10 – Actor-Beispiele und Persistenz widersprechen dem eigenen Grundsatz**
- *Ort:* Spec „Actors“: „State geht beim Absturz verloren (wertvoller Zustand gehört in Content-Store oder Tick-Log)“ gegen das Beispiel `defactor ContentStore … (on :every 60.0 (persist current))`.
- *Problem:* Der Content-Store *ist* ein Actor, dessen Zustand bis zu 60 s Publish-Daten verlieren kann. Speicherort, Haltbarkeit (fsync), Content-Adressierung, Verteilung an Viewer, Garbage Collection und Backup sind nicht spezifiziert. Es gibt drei Speichersysteme: git-LFS für Assets, Content-Store für CMS-Inhalte, „Artefakte per Hash“ für Revisionen.
- *Lösung:* Einen inhaltsadressierten Store (Hash → Blob) mit Journal einführen, für alle drei Zwecke. Publish wird erst nach fsync bestätigt. Replikation zu Standby bzw. Viewern, Offline-Vorhalt mit Lookahead (Showcontrol-Bericht F5, „unverzichtbar“), Backup-Ziel in der Venue-Konfiguration.

**M11 – Persistenz über Neustarts und Aufbewahrung des Logs fehlen**
- *Problem:* Installationen laufen monatelang, mit Neustarts im Wartungsfenster. Offen ist: Wird das Tick-Log persistiert (fsync bei 120 Hz?), wie wird es kompaktiert, und wie startet der Cluster kalt (welcher Snapshot, welcher Log-Rest, oder `:reset`)? Tracking-Daten vieler Personen ergeben mehrere MB/s, also GB pro Stunde.
- *Lösung:* Ein Abschnitt „Lebenszyklus des Zustands“: pro Island `:persist :none | :snapshot | :log`, Log-Segmente mit Kompaktierung hinter dem ältesten benötigten Snapshot, ein definiertes Verhalten beim Kaltstart.

**M12 – Versionierung von Protokoll, Engine und Stdlib fehlt**
- *Ort:* Spec „Ports“ („Schema des Tick-Logs, versioniert“), Spec „Wartung … Update auf Tag, Rollback“.
- *Problem:*
  - Versioniert ist nur das Nutzlast-Schema. Kein Thema sind die Versionierung des Wire-Protokolls, gemischte Engine-Versionen im Cluster während eines Rolling Updates, die Versionierung des `.patch`-Formats und die Semantik der Stdlib.
  - Ein Replay alter Logs braucht das *alte* Engine-Binary: Interpreter, libm und Codegen beeinflussen `:exact` bzw. `:visual`.
  - „Artefakte per Hash“ ohne Engine-Version im Hash reichen nicht.
- *Lösung:* Engine-, Protokoll- und Stdlib-Version in Revision, Snapshot und Session-Handshake aufnehmen. Ein Viewer mit anderer Version wird abgelehnt oder läuft nur render-only. Alte Engine-Builds für Replays archivieren.

**M13 – Testbarkeit des verteilten Teils**
- *Ort:* Spec „Tests: deftest … Tests gegen aufgezeichnete Tick-Logs (geplant)“.
- *Problem:* Failover, Zeugen, Heilung, Late Join und Revisionen über mehrere Knoten lassen sich ohne deterministische Simulation (alle Knoten in einem Prozess, simuliertes Netz und simulierte Uhr, Fehlerinjektion im Stil von FoundationDB oder TigerBeetle) praktisch nicht testen.
- *Lösung:* Einen Simulationsharness als Voraussetzung für jeden verteilten Baustein einplanen. Für GPU-Golden-Images Toleranzen pro GPU-Klasse.

**M14 – Leistungsbudgets fehlen**
- *Problem:* Es gibt kein Budget pro Tick und pro Feature. Bei 120 Hz stehen 8,3 ms zur Verfügung für: alle Islands, Arbitration pro Control, Selektionen, die jeden Tick neu ausgewertet werden, Provenance für `why`, Hashes, Snapshot-Kopien, Interpolation. Der CPU-Interpreter ist ohne JIT (Cranelift gestrichen), und Expander erzeugen viele Nodes. Laut BP sind die Zielwerte „Annahme, nicht gemessen“. Warum der Default bei 120 Hz liegt, wenn die Beamer mit 60 Hz laufen, wird nicht begründet.
- *Lösung:* Ein Budget pro Baustein (z. B. Arbitration ≤ 0,5 ms für 1000 Controls), einen Benchmark pro Release, Default-Tick 60 Hz mit Interpolation. 120 Hz nur dort, wo es gemessen nötig ist.

**M15 – Seek und Late Join sind nicht „derselbe Mechanismus“**
- *Ort:* Spec „Seek und Late Join“.
- *Problem:* `:resimulate` braucht ein Log vom Snapshot bis zum Ziel. Bei einem Vorwärts-Seek im Timecode, also in einen Bereich, der noch nie gespielt wurde, gibt es keine Inputs (Julias Striche existieren noch nicht). Ein Nachrechnen im Hintergrund „schneller als Echtzeit“ konkurriert mit der Live-Island um dieselbe GPU. Läuft die Island schon mit 50 % des Frame-Budgets, ist doppelte Geschwindigkeit nicht drin.
- *Lösung:* Seek rückwärts und Late Join sind Resimulation. Seek vorwärts ist Simulation mit leeren bzw. aufgezeichneten Inputs, ausdrücklich so benannt. Resimulation bekommt ein Rechenbudget mit Zulassungskontrolle (Croquet-Bericht §8.4).

**M15b – `:reanchor` für `:visual`**
- *Ort:* `:reanchor {:every 10.0 :from :emitter}`.
- *Problem:* Alle 10 s den GPU-Zustand vom Emitter an alle Viewer zu schicken kostet Readback auf dem Emitter, Bandbreite (z. B. 32 MB bei 1 Mio. Partikeln) und einen sichtbaren Sprung in Blend-Zonen. Der Anker gilt für Tick T, kommt aber später an. Ersetzt man ihn bei Ankunft, springt das Bild. Rechnet man nach, divergiert es erneut.
- *Lösung:* Neu verankern nur an Szenenwechseln bzw. im Unsichtbaren (Move in Black) oder deterministisch neu initialisieren (Croquet-Bericht §7.2). Kein Intervall als Default.

**M16 – Undo GO, Jump und Tracking bei laufenden Prozessen**
- *Ort:* Spec „Cues“: „Jump berechnet den getrackten Zustand exakt“, „Undo GO (stellt den Zustand vor dem letzten GO wieder her und stoppt ausgelöste Ketten)“.
- *Problem:* Exakt geht das nur für Werte. Gestartete Timelines (Position abhängig von der Laufzeit), Follow Actions mit Zufall, gestartete Pipelines bzw. Videos und schon gesendete DMX- und OSC-Nachrichten lassen sich nicht „exakt“ zurücknehmen. Struktur-Cues mischen Take, Aktionen und Werte (`(cue :finale (group :all (scene-c) (start StageCam) (recall Light :warm)))`).
- *Lösung:* Den Umfang auf Werte im Arbitration-Stapel und laufende Expander-Positionen begrenzen. Für alles andere „bestmöglich mit Diagnose“.

**M17 – ID-Länge und Kollisionen**
- *Ort:* BP §6 („3–4 Zeichen Base32 … eindeutig pro Patch. Zufällig, damit Branches in git nicht kollidieren“; „Bei doppelter ID … behält das erste Vorkommen sie“; „IDs gelten pro Definition“).
- *Problem:*
  - 32³ = 32 768 IDs. Fügen zwei Branches je 50 Nodes hinzu, kollidieren sie mit etwa 7 % Wahrscheinlichkeit (bei 4 Zeichen etwa 0,24 %).
  - Beim Merge benennt „erstes Vorkommen behält“ stillschweigend einen Node um. Kanten, die über `(Ziel-ID, Pin)` adressiert sind, und die Zustandszuordnung können dann falsch werden.
  - BP sagt zugleich „pro Patch“ und „pro Definition“.
  - In den Beispiel-IDs kommen `1`, `8` und `9` vor, die es in RFC-4648-Base32 nicht gibt. Gemeint ist vermutlich Crockford-Base32, das muss gesagt werden.
- *Lösung:* 5–6 Zeichen, Crockford-Base32, eindeutig pro Datei. Der Merge-Treiber *meldet* Kollisionen, statt still umzubenennen. Fehlende IDs in LLM-Ausgaben nicht als „neu“ behandeln, sondern strukturell abgleichen (LCS wie Glicol), damit Zustand nicht unbeabsichtigt zurückgesetzt wird.

**M18 – Pipelines: `tee` und `:block` widersprechen sich**
- *Ort:* Spec „Pipelines“: Ein `tee`-Zweig mit `:buffer 120 :on-full :block` steht neben „tee entkoppelt seine Zweige; eine langsame Aufzeichnung bremst nie das Live-Bild“.
- *Lösung:* Festlegen, dass `tee` pro Zweig bei vollem Puffer verwirft und Diagnose meldet. `:block` gilt nur innerhalb eines Zweigs bis zu dessen Eingang.

**M19 – Native Plugins: stabby trägt keine wgpu-Typen**
- *Ort:* Spec „Pakete“: „Show als dylib mit stabiler ABI (stabby)“. BP §2: „Ein Bevy-Plugin registriert in build()“.
- *Problem:* Nodes geben `wgpu::Device`, `wgpu::Texture` und Bevy-Typen über die dylib-Grenze. Die sind nicht ABI-stabil, also braucht man denselben Compiler und dieselbe wgpu- bzw. Bevy-Version. stabby hilft hier nicht. Jede Bevy-Version (zweimal im Jahr) bricht alle nativen Pakete.
- *Lösung:* Die Plugin-ABI auf eigene, schmale Handles beschränken (Slot-Adapter, Buffer- bzw. Textur-IDs aus dem Pool). GPU-Code von Plugins als WESL statt als Rust-Code, der wgpu direkt anspricht. Native dylibs nur für CPU-Kernels.

**M20 – Zu viele Konzepte und Werkzeuge für Menschen und LLM**
- *Ort:* Spec „Schlüsselwörter“ (über 120 Schlüsselwörter plus mehrere hundert Optionen), „Jeder Generator ist automatisch … MCP-Tool“.
- *Problem:* Feine Unterschiede wie `safe`/`park`/`hold`/`freeze` oder `fork`/`bus`/`xfade`/`:swap`/`promote` führen beim LLM zu Verwechslungen. Hunderte MCP-Tools verschlechtern die Tool-Auswahl.
- *Lösung:* Einen Kern von etwa 25 Formen festlegen, alles andere als Bibliothek mit Doku-Seiten, die das LLM bei Bedarf liest. MCP-Generatoren hinter einem einzigen Tool `run_generator(name, args)` mit Suchfunktion.

**M21 – Dynamische Selektion, Move in Black und Warm-up als lokale Entscheidungen**
- *Ort:* Spec „Vorbereiten“ („Budget nach Nähe“, „Simulationen werden zurückgesetzt und vorgelaufen“), BP §13.
- *Problem:* Siehe K3: Ein Vorlauf, über den jeder Viewer selbst entscheidet, führt in replizierten Islands zur Divergenz.
- *Lösung:* Den Vorlauf replizierter Islands als Log-Ereignis vom Server auslösen. Lokal entschieden werden nur Pipeline-, Textur- und Video-Prewarm.

**M22 – Showbook-REPL `(in World …)` ist semantisch offen**
- *Problem:* Eine Auswertung in einer replizierten, laufenden Island ist entweder eine Leseabfrage auf einem Replikat oder eine Revision. Beides ist nicht festgelegt.
- *Lösung:* Die REPL nur lesend auf einem Replikat bzw. in einer Fork erlauben. Schreiben nur über Delta oder Revision.

### Gering

- **G1 – Polymorphe Literale bei Color:** „Color: Alpha 1“ bzw. „RGB-Splat mit Alpha 1“ heißt, `(add c 0.1)` erhöht Alpha um 1. Es gibt keinen Splat, der für Addition und Multiplikation zugleich stimmt. *Lösung:* kein `FromFloat` für Color, stattdessen Literal-Koerzion pro Operation mit Identitätselement, oder ausdrückliches `(gray 0.1)`.
- **G2 – i32 → f32 ist nicht „erweiternd“** (BP §4 Koerzionen). Genauigkeitsverlust über 2²⁴. *Lösung:* aus der Liste der erweiternden Koerzionen nehmen.
- **G3 – „Es gibt nichts, was sich nicht überblenden lässt“** (Spec „Leitprinzipien“) übertreibt: Effekte (DMX-Trigger, OSC), Videoposition und Audio sind ausgenommen. Umformulieren zu „alle Werte und Strukturen im Bild“.
- **G4 – `:fallback` „opt-in“, aber „`:none` schaltet ab“:** Daraus folgt, dass es standardmäßig an ist, also keine Option.
- **G5 – Revisionen: Standard „harter Schnitt“ (BP §9 E) gegen „Struktur crossfadet“ (Spec):** Einen Default festlegen. Ein Crossfade einer Revision heißt, beide Revisionen gleichzeitig zu simulieren, auf allen Replikaten, also bei doppelten Kosten.
- **G6 – Defaults-Kaskade:** Island- bzw. Actor-Defaults vor Modul-Defaults heißt, die äußere Umgebung überschreibt die Entscheidungen des Modulautors. Die Reihenfolge begründen oder umdrehen.
- **G7 – `.journal.jsonl (merge=union)`:** Ein per Union gemergtes Journal lässt sich nicht als „Determinismus“-Quelle wiederabspielen. Nur als Lesehistorie nutzen.
- **G8 – `:verify … :heal :auto` in der Show:** Eine automatische Heilung erzeugt einen sichtbaren Sprung auf einem Ausgang. Bei `:exact` bedeutet Divergenz einen Bug, also lieber Alarm plus Heilung an der nächsten unsichtbaren Stelle.
- **G9 – Portschema-Änderung bei Revisionen:** Nachrichten, die noch nach altem Schema unterwegs sind (Sender außerhalb der Tick-Synchronisation, etwa Actors und Tablet), brauchen eine Migration oder Versionsmarken.
- **G10 – „Die Sprache misst und begrenzt keine Bildinhalte“:** Für öffentliche Installationen gibt es Empfehlungen zu Photosensitivität (Flash/Strobe). Wenigstens eine `:limit`-Option für die Strobe-Rate anbieten (Showcontrol-Bericht Top 6).

---

## 3. Getrennt nach Art

Die Befunde aus Abschnitt 2 werden hier per ID referenziert. Punkte ohne ID sind kleine Ergänzungen.

### 3.1 Widersprüche

Zwischen Spec und Blueprint:
- Wahrheit Text gegen Modell (M1).
- Druckregeln und Einfügeposition (M2, M3).
- Effektreihenfolge per Text gegen topologischen Schedule (M2).
- LLM „nie direkt live“ gegen `set_pin` in Frame-Geschwindigkeit (K2).
- WASM-Editor „ohne Spielwelt“ gegen Previz `:live` und WASM-Determinismus (H12).
- defprocess: Commit „am Tick-Ende“ (Spec) gegen „am Ende von update“ (BP).
- Revision harter Schnitt gegen Struktur-Crossfade (G5).
- Boygrouping-Liste (Master rechnet, Clients nicht) gegen v3-Replikation (M5).
- Leitprinzip „feste Reduktionsbäume“ gegen Determinismus-Klassen (M5).

Innerhalb der Spec:
- „Text ist die Wahrheit“ und „IDs stehen immer“ gegen Beispiele ohne IDs (M4).
- Ports im Kopf gegen `receive` im Körper (M4).
- Tablet-Actor mit Processes gegen das Process-Verbot in Actors (M4).
- Snapshots „keine Übertragung“ gegen Heilung per Snapshot-Transfer (M6).
- Content-Store-Grundsatz gegen das ContentStore-Beispiel (M10).
- `:fallback` opt-in gegen Default an (G4).
- Fallback-Ort Island gegen compose (M4).
- `defbus` und `defcompose` mit gleichem Namen `Main-Out` (H16).
- „Update kompiliert nie“ gegen Expander-Struktur (H5).
- Arbitration `:exact` gegen GPU-Compute-Pass (H4).
- „Offene Punkte“, die längst beschrieben sind (M5).

Innerhalb des Blueprints:
- „Core hängt nur an wgpu“ gegen Interpreter mit `&mut World`, Bevy-Plugins und `WgpuSettings` (K5).
- IDs „pro Patch“ gegen „pro Definition“ (M17).
- §17 „offen“ und „entschieden“ im selben Absatz (M5).
- Diagramm im Stand v2 (M5).

### 3.2 Logische Fehler in den Kernmechanismen

- **Tick-Log und Replikation:** Werte am Log vorbei (K2), keine Watermark (H2), lokale Ereignisse ohne Kontrolle (K3), Head-of-Line-Blocking über einen Stream (M8).
- **Determinismus-Klassen:** prüfen nur die Arithmetik, nicht lokale Ereignisse (K3); automatische GPU-Platzierung in `:exact` (K3); SIMD-Plugins und rayon (K3); Arbitration als GPU-Float (H4).
- **Zustellregel mit rationaler Zeit:** mit externen Sendern unvereinbar (K4); externe bzw. MIDI-Ticks und Audio-Drift passen nicht zu k/f (M9).
- **Konsistente Snapshots:** Umfang offen, Actors außerhalb (M6).
- **Revision in zwei Phasen:** Artefakte nicht GPU-unabhängig, der langsamste Viewer bestimmt die Latenz, Blockade ohne Timeout (H1); Portschema bei Nachrichten unterwegs (G9).
- **Seek, Late Join, `:resimulate`:** Vorwärts-Seek ohne Inputs, GPU-Konkurrenz (M15); „exakt“ bei `:visual` nicht möglich (M6).
- **Emitter:** externe Geräte deduplizieren nicht, Inhaltssprung bei `:visual`, Sendezeitpunkt offen (M7).
- **Failover:** Welt friert ein, Aufholen springt, Log-Verlust, Zeugen-Quorum, Actor-Zustand (H9).
- **Presentation Delay:** pro Venue statt pro synchroner Gruppe; Ton bei Live-Band (H10); ohne Present-Timing nicht umsetzbar (H11).
- **`:local-predicted`:** Rückzug bei Ankunft statt zur Präsentationszeit; die Welt kann den Strich verändern (Offset, Smooth), also springt die Darstellung bei der Übergabe; „Rollback optional“ ist nicht definiert (H10).
- **Arbitration:** Timeline unter Cues, Sensoren über Cues, Automation unter Cues, Release diskreter Typen, `safe` mit umgedrehter Branchenbedeutung (H4).
- **Tracking-Cues:** Jump und Undo GO „exakt“ bei laufenden Prozessen (M16); cue-only verlangt eine Änderung im Folge-Cue (H5).
- **Forks:** `promote` lokaler Forks mit reduzierter Qualität (H8).
- **Programmer/Update:** Compile durch neue Parameter (H5); Auto-Commit in git aus der Show heraus: Welches Repo auf welchem Rechner, und mit welcher Plattenlatenz, ist offen.
- **Fehlermodell:** In-Place-GPU-State lässt sich nicht „nicht committen“, Fehler kommen asynchron (H3); lokales „hold“ in replizierten Islands führt zur Divergenz (K3).
- **Actor-Semantik:** Replikation bei Nichtdeterminismus (H9); kontinuierliche Eingaben passen nicht ins Actor-Modell (M4); `receive` ist für Ports und Actor-Antworten doppelt belegt.
- **Ports und Abtastmodi:** `:interpolate` auf Weltzustand (M4); Tie-Break innerhalb eines Ticks fehlt (K4); `:latest` per Datagramm gegen Gleichheit im Log (K2).
- **Medien-Verweise:** Log-Port wird lokal gefüllt, Taint nicht durchsetzbar (H7).
- **Pipelines mit Back-Pressure:** `tee` gegen `:block` (M18); `:drop` → `:block` im Bake (H6).
- **Typen:** Nichtmonotonie durch „Instanz vor Lifting“ (H15); Color-Literal (G1); i32 → f32 (G2).

### 3.3 Wackelige Annahmen

Technisch:
- GPU-Texturen zwischen Prozessen und separater Ausgabeprozess als Schutz gegen GPU-Fehler (K5).
- Bevy neben eigenem wgpu-Kern ohne Versionskopplung (K5, M19).
- Present-Timing und Framelock mit wgpu, Blend über Rechner mit PTP allein (H11).
- „Server kompiliert einmal“ (H1).
- Latenz beim Live-Coding mit Zwei-Phasen-Revisionen (H1).
- `:exact` auf CPU bitgleich über x86/ARM/WASM *einschließlich nativer Plugins* (K3; ohne Plugins mit Disziplin machbar, siehe Box2D und Rapier im Croquet-Bericht).
- `:visual`-Divergenz „sieht gleich aus“ bei akkumulierenden Pinseln bzw. Feedback (H6, H10): Über 90 Minuten Show divergieren Feedback-Simulationen garantiert.
- Bandbreite des Tick-Logs: im LAN unkritisch (eigene Schätzung: etwa 100 KB/s pro Viewer für 10 Islands bei 120 Hz, Striche weniger als 10 KB/s). Kritisch sind die Aufbewahrung (Tracking mit mehreren MB/s, M11), WAN-Clients ohne Abo-Filter und Datagrammgrößen (M8).
- WASM-Editoren im selben QUIC-Protokoll (H12).
- Hardware-Decode ohne Kopie: gpu-video ist laut Bericht vermutlich nur für Vulkan (Rust-Landscape [U]). Unter Windows mit DX12 und unter macOS mit Metal fällt dieser Weg weg.
- NDI liefert CPU-Frames, also ist ein Upload nötig. Das ist machbar, aber nicht ohne Kopie.
- Arbeitstempo des Typcheckers (H15).

Organisatorisch:
- 9–12 Monate für einen Umfang, der nicht geschätzt wurde (K1).
- Zwei Major-Releases von Bevy pro Jahr als Dauerlast (K5, M19).
- Drei Server pro Venue (H9).
- Über 120 Schlüsselwörter bzw. Hunderte Optionen und Hunderte MCP-Tools für ein LLM (M20, H16).
- Sechs Spezial-Editoren für die Expander, dazu Showbook, Previz, Multiviewer, Graph-Editor mit Regions (Fork von egui-snarl) und Kunden-UI.

### 3.4 Lücken

Fehlt ganz:
- Sicherheit, Authentifizierung, Signaturen, LLM-Tool-Grenzen (H13).
- Lokaler Panic-Pfad, Grand Master, Safe State (H14).
- Watermark bzw. Heartbeat (H2).
- Backup, Haltbarkeit und Garbage Collection des Content-Stores (M10).
- Persistenz über Neustarts, Aufbewahrung des Logs (M11).
- Versionierung von Protokoll, Engine und Stdlib, Upgrade-Pfad (M12).
- Deterministischer Simulationstest für den Cluster (M13).
- Leistungsbudgets (M14).
- Zulassungskontrolle für langsame Viewer (M15).
- Latenzbudget von Stift zu Wand (H10).
- Klärung des Single-Viewer-Falls (D = 0).
- Glossar (H16).

Unterspezifiziert:
- Taint-Regel für Medien-Ports (H7).
- Zustellklassen (K4).
- Umfang des konsistenten Schnitts (M6).
- Emitter-Puffer und Sendezeitpunkt (M7).
- Replikation des Actor-Zustands (H9).
- Rückzug des Overlays und Bedeutung von „Rollback optional“ (H10).
- Wo der git-Auto-Commit im Show-Modus stattfindet.
- REPL in replizierten Islands (M22).
- Welche Effekte „lokal“ sind (M7).
- Wie der Server die Bereitschaft für GO bzw. `:max-wait` einsammelt (K3).
- Uhr für Audio (M9).

### 3.5 Überkomplexität

- **Ü1 – Bevy im Kern.** Für Projection Painting (2D-Striche, Partikel, Compositing, Mapping) braucht man weder PBR noch Solari, DLSS, Meshlets oder Reflect-Import. Bevy bringt Versionsbrüche, ECS-Kopplung, einen zweiten Executor-Pfad („Standalone-Player direkt“) und eine von außen vorgegebene wgpu-Version. *Verschieben:* Bevy als optionaler Szene-Renderer nach dem MVP.
- **Ü2 – Drei Ausführungsarten plus ECS plus DAG-Interpreter plus GPU-Executor.** Das sind sechs Laufzeitmodelle. *Zusammenlegen:* Im MVP gibt es nur Islands (getaktete Graphen) und Device-Threads. Actors und Pipelines kommen später als Bibliothek über einer kleinen Task-Laufzeit.
- **Ü3 – Lichtpult-Schicht vollständig in v0** (Arbitration mit 8 Ebenen, Tracking/Block/Assert, Programmer mit Update-Modi, Safes, Park, Ownership, Calling mit 7 Zuständen, Follow Actions, Modulatoren auf Clocks, motorisierte Fader mit MCU). *Vereinfachen:* drei Ebenen (Basis, Cue/Preset, Live) plus Master. Eine Cue-Liste ohne Tracking (jeder Cue setzt seinen Scope). Presets mit Morph. Bindings mit Soft-Takeover. Der Rest bleibt als Entwurf.
- **Ü4 – Determinismus-Klassen, Hash-Heilung, Reanchor, Failover mit Zeugen, openraft, Understudy, Presentation Delay, PTP.** *Verschieben:* MVP mit einem Viewer. Danach als erster Verteilungsschritt nur `:exact` für kleine Daten (Striche, Cues, Werte) plus „Canvas als Funktion der Striche“ auf jedem Viewer. `:visual`, `:authoritative`, Heilung und Failover erst mit konkretem Bedarf.
- **Ü5 – Typsystem** (H15). *Vereinfachen*, wie dort beschrieben.
- **Ü6 – Expander als Compile-Zeit-Graph mit eigenem Editor pro Expander** (H5). *Ersetzen* durch Daten plus feste Laufzeit-Engines. Editoren nacheinander: zuerst Cue-Liste als Tabelle, dann alles Weitere.
- **Ü7 – Forks mit promote, Dreiwege-Merge, `:ahead`, A/B/C-Multiviewer.** *MVP:* eine Fork mit `:follow`, Ausgabe auf einen Monitor, `apply` als normale Revision.
- **Ü8 – Optimierer mit Fusion, Hysterese, Kostenmodell und Autotuning.** *MVP:* ein Kernel pro GPU-Node plus Fusion nur für punktweise Ketten. Der Rest kommt nach Messung.
- **Ü9 – Kunden-CMS, Showbook, Previz mit Projektionsstudie, MVR/GDTF-Import, Kalibrierungs-Workflow, LTC-Decoder.** Alles wertvoll, nichts davon trägt die Live-Performance. *Verschieben.*
- **Ü10 – Prozess pro Rolle auf einem Rechner** (K5). *Streichen.*

---

## 4. Verkleinerter MVP-Kern und Spike-Reihenfolge

### 4.1 Der minimale Kern, der Projection Painting live tragen kann

**Szenario:** ein Render-Rechner mit Projektor(en) und Bedienmonitor. Julia am Tablet direkt an diesem Rechner, oder an einem zweiten Rechner mit einem einfachen Input-Forwarder. Johannes am selben Rechner oder an einem Laptop. Ein Prozess.

| Baustein | Im MVP | Ausdrücklich nicht im MVP |
|---|---|---|
| Host | eigener wgpu- und winit-Host, ein Prozess, ein Present-Thread pro Ausgang, NaN-Bereinigung vor jedem Ausgang | Bevy, Ausgabeprozess, mehrere Prozesse |
| Sprache | S-Expr-Text mit IDs (Crockford, 5 Zeichen), kanonischer Printer, toleranter Parser, `defop`, `defprocess`, `defrecord`, `defenum`, Regions `for-each :key`, `if`/`switch`, `xfade`, `let`, `\|>` | Typklassen mit mehreren Parametern, Row-Types, Generatoren, Module mit Paketen |
| Typen | Monomorphe Typen und eine feste Überladungstabelle für Mathe, Vektor, Color, Motor; explizite Generics nur für Stdlib-Nodes | eigene Interfaces, polymorphe Literale über Skalare hinaus |
| Ausführung | Island-Begriff mit festem Tick (60 Hz) oder Display-Tick; zweiphasiger Process-State auf der CPU; GPU-Nodes als WGSL bzw. WESL pro Node; Fusion punktweiser Ketten | Actors, Pipelines, verteilte Islands, Determinismus-Klassen |
| Live-Coding | Delta-Format mit Basis-Revision, Hot-Swap an der Frame-Grenze, Zustand bleibt per ID erhalten, letzte gute Revision, asynchrones Kompilieren mit Generationsnummer | Zwei-Phasen-Revision im Cluster |
| Werte | `set-pin` ohne Compile, Datei verzögert geschrieben, **jede Wertänderung als Ereignis im lokalen Journal** | Datagramme |
| Eingabe | Tablet mit 1€-Filter (optional fit-curve), Striche als Daten in einer Island; `:local`-Ports | Overlay mit `:local-predicted` (unnötig, wenn alles in einem Prozess läuft) |
| Canvas | **als Funktion der Striche** (Pinsel ohne akkumulierendes Feedback, oder Feedback nur in einer klar markierten Effekt-Island), damit später Bake und Verteilung möglich sind | Bake in 8K |
| Aufzeichnung | Lokales Event-Journal (Input-Ereignisse, Wertänderungen, Revisionen mit Hash, Cue-GOs), Format so geschnitten, dass es später das Tick-Log wird; Replay auf demselben Rechner | Replikation, Hash-Heilung, Late Join |
| Bedienung | MIDI- bzw. OSC-Bindings mit Soft-Takeover, Presets mit Morph, **eine** Cue-Liste als Daten (GO, Back, Fade-Zeiten), Arbitration mit 3 Ebenen plus Master, lokale Panic- bzw. Blackout-Taste | Tracking, Programmer mit Update-Modi, Safes, Park, Calling, Motorfader |
| Ausgabe | Vollbild pro Ausgang, Mesh-Warp und Soft-Edge-Blend auf *demselben* Rechner, Notbild bei Hänger über einen externen Watchdog | Stage-Modell, Previz, Kalibrierungs-Workflow |
| Werkzeuge | Textansicht (LSP light oder externer Editor plus Watcher), egui-Inspektor mit Slidern und Fehleranzeige pro Node-ID, MCP: `patch://current`, `apply_patch_delta` (`:dry-run`), `check`, `capture_viewport`, `inspect_pin` | Graph-Editor mit Regions (Phase 2), Showbook, WASM-Editor, Spezial-Editoren |
| Sicherheit | MCP nur lokal (Unix-Socket bzw. localhost mit Token), keine Netzrollen | Rechte und Rollen im Netz |

**Danach, in dieser Reihenfolge:**
1. Graph-Editor mit Regions.
2. Zweiter Rechner als Input-Client mit Server-gestempeltem Journal. Daraus wird das Tick-Log mit Watermark, Zustellklasse „extern“ und Werten im Log.
3. Zweiter Viewer mit Strichen in `:exact` und dem Canvas als Funktion der Striche. Blend nur mit Framelock oder auf einem Rechner.
4. Fork mit `:follow` und `apply` für LLM-Vorschläge.
5. Cue-Tracking und Arbitration-Ebenen nach Bedarf.
6. Pipelines für Kamera bzw. NDI mit `:local`-Ports.
7. CMS und Installationsbetrieb.
8. Failover mit Viewer-Autonomie.

### 4.2 Entscheidungen vor der ersten Zeile Laufzeitcode

1. Ein Prozess pro GPU und Rechner (K5).
2. Bevy nicht im Kern (K5, Ü1).
3. Werte sind Log- bzw. Journal-Ereignisse (K2).
4. Zur Laufzeit ist das Modell maßgeblich, der Text ist die Wahrheit für git (M1).
5. Ein einzelner Rechner ist der Normalfall (K1).
6. Ein Latenzbudget von Stift zu Wand als Abnahmekriterium (H10).
7. Glossar (H16).

### 4.3 Spike-Reihenfolge

Sortiert danach, was die Architektur am ehesten zum Kippen bringt. Jeder Spike hat eine Zeitgrenze und ein Abbruchkriterium.

| # | Spike | Frage | Abbruch- bzw. Entscheidungskriterium | Zeitbox |
|---|---|---|---|---|
| S1 | **Latenz von Stift zu Wand** | Wacom → 1€ (± fit-curve) → wgpu-Render → Beamer, gemessen mit Fotodiode oder Highspeed-Kamera; Pipelined Rendering an/aus, Fifo/Mailbox, Fenster gegen Exklusiv-Vollbild | Ziel z. B. ≤ 50 ms ohne Beamer-Eingangsverzögerung. Daraus folgt das zulässige Budget für D, Tick und `:interpolate` | 1 Woche |
| S2 | **Hot-Swap- und Compile-Latenz** | Delta → WGSL/WESL → naga → Pipeline auf DX12, Vulkan, Metal; kleine und fusionierte Kernels; p50/p99; Zustandserhalt per ID; Pipeline-Cache kalt und warm | p99 unter etwa 300 ms für typische Edits, sonst Revisionsmodell (H1) und Fusionsumfang anpassen | 1–2 Wochen |
| S3 | **Ausgabe-Topologie** | mehrere Ausgänge mit unterschiedlicher Hz in einem Prozess; Present-Thread pro Ausgang; ist Present-Timing per Extension über `as_hal` erreichbar; Verhalten bei Device Lost bzw. TDR; Wiederanlauf aus CPU-Snapshot | bestätigt oder verwirft „ein Prozess pro GPU“ und den Fallback-Ansatz (K5, H11) | 1–2 Wochen |
| S4 | **Typcheck-Prototyp** | HM mit fester Überladungstabelle und Lifting-Regel auf 30 echten Nodes; Qualität der Fehlermeldungen für das LLM (ein LLM korrigiert Fehler anhand der Diagnosen); inkrementelle Zeiten | Zeigen Mehrdeutigkeiten oder Fehlerqualität Probleme, bleibt v0 monomorph mit Überladungen (H15) | 2 Wochen |
| S5 | **LLM-Ergonomie** | ein LLM bekommt eine Teil-Spec und Beispiele; gemessen werden Patch-Korrektheit, ID-Erhalt (M17) und Begriffsverwechslungen bei 25 gegen 120 Schlüsselwörtern | Größe des Kerns und Glossar (M20, H16) | 1 Woche |
| S6 | **Canvas als Funktion der Striche** | Pinsel-Look ohne akkumulierendes Feedback erreichbar? GPU-Kosten bei Tausenden Strichen (Kacheln, Caching); Re-Render in 8K aus dem Journal | ist das künstlerisch akzeptabel, sind Bake und Verteilung über viele Viewer realistisch. Sonst bleibt nur ein einzelner bzw. autoritativer Render-Knoten (H6, H10) | 2 Wochen |
| S7 | **Zwei Rechner, Tick-Log** | Server stempelt Inputs, Watermark mit 60 Hz, Werte im Log, `:exact`-Striche auf x86 und ARM gleich gehasht, Versatz in einer Blend-Zone ohne Framelock gemessen | bestätigt K2, K4, H2 und H11 praktisch. Danach erst Replikation in die Roadmap | 2–3 Wochen |
| S8 | **Bevy-Koexistenz** (nur falls 3D-Szenen gebraucht werden) | gemeinsames Device und wgpu-Version, eigene Textur als Bevy-Image und zurück, Aufwand beim Versions-Upgrade 0.19 → 0.20 | ob Bevy als optionaler Renderer lohnt (Ü1) | 1 Woche |
| S9 | **Determinismus-CI** | `:exact`-Island mit eigener libm auf x86, ARM; Hash-Vergleich in CI | erst nach S7; WASM nur, wenn H12 anders entschieden wird | 1 Woche |
| S10 | **Failover-Simulation** | Harness mit simuliertem Netz und simulierter Uhr; Viewer-Autonomie, Epochen, Log-Präfix der Zeugen | erst, wenn Installationen mit Server-Redundanz tatsächlich verkauft werden (H9, M13) | 3+ Wochen |

Die Spikes aus BP §17 (Solari-TLAS, Mesh-Shader im G-Buffer, Bindless-Kosten, Bevy-Pipelines vorwärmen) betreffen Features außerhalb des MVP und rücken hinter S8.
