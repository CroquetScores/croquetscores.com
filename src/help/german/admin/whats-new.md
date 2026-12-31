# Was ist neu für Verantwortliche

## Veröffentlicht am 31.12.2026

### Das Turnier

- **Eine Schaltfläche, die zweimal gedrückt wird, tut es einmal.** Ein Doppelklick auf eine Schaltfläche wie **Archivieren** oder **Nach oben** konnte die Änderung zweimal senden. Die Website sagte dann, sie könne nicht gespeichert werden, obwohl sie es war, oder verschob einen Spieler um zwei Plätze. Ein zweiter Druck wird jetzt übergangen, bis der erste erledigt und die Liste neu gelesen ist. Scheint eine Schaltfläche nichts zu tun, warten Sie einen Moment und drücken Sie sie noch einmal. Tut sie immer noch nichts, was vorkommen kann, wenn Ihre Verbindung mittendrin abgebrochen ist, laden Sie die Seite neu.

- **Es wird nichts gefragt, solange etwas anderes erledigt wird.** **Entfernen** und **Zurückziehen** auf dem Reiter **Spieler** eines Wettbewerbs und **Archivieren** auf dem des Turniers warten, bis die letzte Änderung fertig ist, bevor sie fragen, ob Sie sicher sind, damit die Antwort dem Spieler gilt, bei dem Sie gedrückt haben.

### Wettbewerbe

- **Die Runden eines Blocks werden nach Namen gewählt.** **Runden** ist jetzt eine Auswahl aus **Einfaches Jeder-gegen-jeden**, **Doppeltes Jeder-gegen-jeden** und **Dreifaches Jeder-gegen-jeden**, wo bisher eine Zahl einzutippen war. Ein Block, der schon mehr als drei Runden hat, behält sie, solange Sie keine davon wählen.

- **Ein Spieler, der nicht hinzugefügt werden kann, bleibt ausgewählt,** mit dem Grund darunter, sodass Sie sehen, um wen es geht. Der nächste Spieler kann gewählt werden, während der letzte noch hinzugefügt wird, und geht nicht mehr verloren, wenn die Liste zurückkommt.

### Ergebnisse

- **Tore und Ziel sind ganz zu lesen** im Dialog **Ergebnis hinzufügen** eines Advantage-Wettbewerbs, wo beide Wörter abgeschnitten waren. Auf einem schmalen Handy hat der Spieler eine eigene Zeile darüber.

- **Die Hilfe sagt, wie ein Wettbewerb als Advantage Golf Croquet gespielt wird,** unter [Wettbewerbe](../tournament-managers/standard-tournament/competitions.md), und [wie seine Ergebnisse eingegeben werden](../tournament-managers/standard-tournament/scores.md#entering-an-advantage-score).

### Ihr Konto

- **Einen Weg zurück ins Konto anzufordern braucht Skripte,** wie das Registrieren, da die Seite jetzt Google reCAPTCHA nutzt, um einen Menschen von einem Programm zu unterscheiden.

### Apps

- **Eine App kann mehr von dem tun, was Sie hier tun.** Mit Ihrem Schlüssel kann sie Notizen für Verantwortliche lesen, bearbeiten und löschen, die Ergebniserfasser, die Teams und ihre Spieler auflisten, Spieler, Teams und Tests korrigieren, einen Wettbewerb ändern oder zu einer anderen Art machen und festlegen, was ein Spieler übernimmt. Der Schlüssel eines Ergebniserfassers darf weiterhin nur, was mit Ergebnissen getan wird. [Die GET-Endpunkte](../api/get-endpoints.md#managers-only) und [die POST-Endpunkte](../api/post-endpoints.md) sagen wie.

- **Eine App kann [die Turniere, die Sie betreuen](../api/get-endpoints.md#my-tournaments), auflisten,** sodass Sie eines auswählen können, statt seine Adresse einzutippen.

## Veröffentlicht am 20.12.2026

### Ihr Konto

- **Ein neues Passwort setzt Ihre API-Schlüssel außer Kraft.** Wenn Sie eines über den Link setzen, den ein vergessenes Passwort schickt, oder es in Ihrem Profil ändern, wird jeder API-Schlüssel Ihres Kontos widerrufen, sodass eine App, der Sie einen Schlüssel gegeben haben, einen neuen braucht. Die Seite oder die E-Mail danach sagt es, und die Schlüssel bleiben in Ihrer Liste, als widerrufen markiert.

- **Die [Datenschutzerklärung](../privacy.md) sagt, wer Ihren Namen sieht:** die anderen Verantwortlichen Ihrer Turniere, die Weltranglistenbeauftragten ihrer Sportart und die Administratoren der Website, und bei einem Kommentar, den Sie schreiben, alle.

### Was die Öffentlichkeit sieht

- **Die Turniere dieses Jahres sind von jeder Seite aus einen Klick entfernt,** über **Turniere** unter den Links und auf dem Handy in der festgepinnten Leiste neben dem Haus.

- **Eine Notiz oder ein Kommentar, deren Zeile mit zwei Zugnummern beginnt, wird angezeigt.** Eine Zeile wie „1. 1. Sam roquets Alex“ verhinderte, dass die ganze Notiz angezeigt wurde. Sie wird jetzt so angezeigt, wie sie geschrieben wurde.

- **Die [Datenschutzerklärung](../privacy.md) richtet sich auch an Spieler:** Sie sagt, was über sie gespeichert wird und wer es sieht, und wie ein Spieler verlangen kann, dass sein Name entfernt wird.

### Apps

- **Eine App kann ein Turnier über seine Adresse finden und seine Angaben ändern.** `GET .../tournaments/at/{year}/{sport}/{slug}` antwortet mit dem Turnier unter dieser Adresse, und [`PATCH .../tournaments/{id}`](../api/post-endpoints.md#change-tournament) ändert nur die gesendeten Felder, sodass ein unter einem Namen angelegtes Turnier umbenannt werden kann und seine Adresse behält.

- **Eine App, die mit Ihrer eigenen Anmeldung arbeitet, kann fragen, was Sie** in einem Turnier tun dürfen, und ihr Lesen wird Ihrem Konto angerechnet, statt mit allen unter ihrer Adresse geteilt zu werden.

- **Die Spiele eines Wettbewerbs sagen einem Verantwortlichen oder Ergebniserfasser, ob ihre Spieler geändert werden können,** als `playersChangeable`, sodass eine App vorher weiß, ob eine Berichtigung abgelehnt wird.

## Veröffentlicht am 2026-12-18

### Das Turnier

- **Spieler und Wettbewerbe lassen sich per Ziehen in die richtige Reihenfolge bringen.** Auf den Reitern **Spieler** und **Wettbewerbe** eines Turniers und auf dem Reiter **Spieler** eines Wettbewerbs bringt ein Griff am Anfang jeder Zeile sie mit Maus oder Finger in einem Zug an eine andere Stelle, statt für jeden Platz einmal **Nach oben** oder **Nach unten** zu drücken. Loslassen an der Stelle, an der man angefangen hat, oder Escape drücken, verschiebt nichts. Der Griff steht überall dort, wo **Nach oben** und **Nach unten** stehen, und die beiden bleiben für die Tastatur erhalten.

### Spieler

- **Jeder angebotene Weltranglistenspieler nennt das Land, aus dem er kommt,** damit sich zwei Spieler gleichen Namens unterscheiden lassen, und zwei Golf-Croquet-Spieler gleichen Namens werden als zwei angeboten.

- **Ein Weltranglisten-Name folgt einem Namen, der auf den eines anderen Spielers geändert wurde.** Wird der Name eines Spielers in einen geändert, der mit dem bisherigen kein Wort gemeinsam hat, ohne Rücksicht auf Groß- und Kleinschreibung und Akzente, folgt der Weltranglisten-Name ihm, so wie er schon einer Korrektur eines Namens folgte, den die Ranglisten nicht kennen. Er geht zurück, sobald der Name wieder eine Korrektur ist, und ein Weltranglisten-Name, den Sie selbst eingetragen haben, wird nie geändert.

- **Ein aus den Angeboten gewählter Weltranglisten-Name ist an diesen Weltranglistenspieler gebunden,** sodass, wenn die Weltranglisten ihn umbenennen, jeder Spieler, der an ihn gebunden ist, mit umbenannt wird. Der Reiter **Ranglisten** listet jede Umbenennung auf, die die Website vorgenommen hat, mit den Namen davor und danach und dem Tag, damit, wer einen geänderten Weltranglisten-Namen findet, sehen kann, warum.

### Wettbewerbe

- **Der Reiter Ranglisten beginnt mit der Angabe, welche Wettbewerbe die Datei für die Weltrangliste auslässt, und warum:** mit Vorgaben gespielt, Unentschieden zugelassen, Advantage Golf Croquet oder nicht als für die Weltranglisten zählend angekreuzt. Wo keiner ausgelassen wird, steht da „Alle Wettbewerbe sind enthalten.“ Ein Weltranglistenbeauftragter, dem der Reiter **Wettbewerbe** nicht gezeigt wird, kann jetzt einen Fehler von einer Entscheidung unterscheiden.

- **Das Raster eines Blocks zeigt, was jeder Spieler übertragen hat,** in einer Gruppe von Spalten mit der Überschrift **Übertrag** zwischen den Spalten der Spieler und den Summen, sobald jemand im Block etwas überträgt. Ein mit 0 übertragener Wert zeigt sich als 0, einer, der nie übertragen wurde, bleibt leer. In einem Block aus Einzelspielen, in dem ein Spieler übertragene Match-Siege hat, die nicht seine Siege in Spielen sind, zeigt das Raster **Matches**, **Siege** und **Tordifferenz**.

- **Ein Advantage-Wettbewerb überträgt die SF%-Differenz, nicht die Tore.** Ein übertragenes Tor ist kein Prozentpunkt, deshalb zählt es nicht mehr zur SF%-Differenz eines Spielers in einem Advantage-Block oder im Schweizer System. Der Dialog Übertrag eines Advantage-Wettbewerbs fragt statt nach Toren nach der SF%-Differenz, die auch unter 0 liegen darf, und das Raster eines Advantage-Blocks zeigt sie unter **SF%-Differenz**. Beim Speichern des Dialogs bleibt jede Zahl erhalten, nach der er nicht fragt.

### Was die Öffentlichkeit sieht

- **Der Name eines Turniers scrollt mit der Seite weg,** auf einem Streifen unter der grünen Leiste oben am Fenster, damit ein langer Name nicht mehr zwei oder drei Zeilen jedes Bildschirms belegt.

- **Auf dem Handy liegt der Weg nach Hause neben der Menü-Schaltfläche,** in der festgepinnten Leiste.

- **Leser können ein Turnier von Zuletzt besuchte Turniere entfernen,** über das Kreuz am Ende seiner Zeile.

- **Die Regionen Spaniens sind seine autonomen Gemeinschaften,** wo sie früher seine Provinzen waren. Ein Turnier, das in einer Provinz stattfindet, gehört zur Gemeinschaft dieser Provinz.

### Apps

- **Die Spieler und Freilose eines Wettbewerbs lassen sich lesen und an einen Platz setzen.** `GET .../competitions/{competition}/players` listet sie in der Reihenfolge des Wettbewerbs auf, jeder mit seinem Platz, von 1 an gezählt. Ein Spieler oder ein Freilos lässt sich an einem Platz eintragen und mit `move?place=n` direkt an einen anderen verschieben, sodass eine App ihre eigene K.-o.-Auslosung so machen kann, dass die Freilose dort stehen, wo die Auslosung sie hat. Die Spieler und Wettbewerbe eines Turniers lassen sich auf dieselbe Weise an einen Platz verschieben.

- **Die Spieler eines Turniers werden in der Reihenfolge des Turniers gelesen,** jeder mit `position`, und die Tabelle eines Blocks nennt als `displayOrder`, in welcher Zeile seines Rasters jeder Spieler steht.

## Veröffentlicht am 2026-12-14

- **Die Website wurde von TypeScript auf Rust umgestellt, für eine bessere Leistung.**

### Wettbewerbe

- **Die Art eines Wettbewerbs lässt sich ändern, bis ein Spiel darin gespeichert ist.** **Bearbeiten** fragt jetzt nach der Art, sodass aus einem Block, einem K.-o.-Turnier oder einem Schweizer System jede der anderen mit ihrer neuen Gestalt gemacht werden kann, statt ihn zu archivieren und neu hinzuzufügen. Sobald ein Spiel darin gespeichert ist, wird die Änderung abgelehnt. Die Art eines Verlierer-K.-o.-Turniers wird nicht angeboten.

- **Nach einem Walkover wird gefragt, wie auch immer er geschrieben ist.** „wo“, „walkover“, „walk over“ und „walk-over“ in einem Ergebnis öffnen jetzt den Dialog, der fragt, ob der Gegner zurückgezogen werden soll, so wie „w/o“. Es sind die englischen Wörter, nach denen die Website sucht. Wörter, die die Buchstaben nur enthalten, wie „two“ oder „won“, tun das nicht.

- **Der Reiter Ergebnisse zeigt auf dem Handy den Stift von Bearbeiten und den Papierkorb von Archivieren.** Die Schaltflächen wurden als leere Kästchen gezeichnet.

### Was die Öffentlichkeit sieht

- **Der Name eines Spielers und das, was über ihn bekannt ist, bleiben jeweils zusammen.** Handicap, was er vertritt, und seine Flagge werden nie über Zeilen getrennt. Auf dem Handy stehen sie in einer Zeile unter dem Namen; auf allem Breiteren neben ihm, wo Platz ist. Bei einem Spieler, der zurückgezogen hat, ist alles durchgestrichen.

- **Haben beide Spieler eines K.-o.-Spiels zurückgezogen, lässt die öffentliche Seite den weiterkommen, der später zurückgezogen hat,** wie der Wettbewerb es tut.

- **Leser können dem Administrator aus der Fußzeile schreiben,** über den Namen in der Copyright-Zeile, für eine Frage, die kein Fehler ist.

## Veröffentlicht am 2026-11-25

### Das Turnier

- **Vor dem Speichern eines Turniers, das wie ein Test heißt, wird nachgefragt.** Wer ein Turnier anlegt, in dessen Namen das ganze Wort „test“, „testing“, „trial“, „fake“ oder „dummy“ vorkommt, sieht zuerst einen Dialog. Er sagt, dass das Turnier für alle aufbewahrt und aufgelistet wird, und verweist auf die Testwebsite, wo ein Test hingehört. **Dieses Turnier speichern** legt es an, **Abbrechen** lässt das Formular so, wie Sie es eingegeben haben. Auf einer Testwebsite wird nicht gefragt, und auch nicht, wenn ein Turnier geändert wird.

### Wettbewerbe

- **Ein als Ergebnis getipptes Walkover fragt, ob der Gegner zurückgezogen werden soll.** Wer bei einem Ergebnis mit „w/o“ auf **Spiel hinzufügen** drückt, sieht einen Dialog, der den Verlierer nennt: **Gegner zurückziehen**, **Ergebnis hinzufügen** oder **Abbrechen**. Den Gegner zurückzuziehen fügt kein Spiel hinzu und leert den Ergebnisdialog für das nächste. Ein zurückgezogener Spieler spielt nicht mehr, und die Spiele, die er nicht gespielt hat, werden ohne ihn entschieden, was besser zählt als ein Spiel, das nie stattfand. Gefragt wird nur bei einem neuen Ergebnis und nicht in einem Test- oder Advantage-Wettbewerb.

### Apps

- **Die API ist jetzt `v1`.** Die Adressen einer App liegen unter `/api/v1`, wo sie unter `/api/v0` lagen. Eine App, die noch `/api/v0` aufruft, wird durch eine Weiterleitung an die neue Adresse geschickt und funktioniert so weiter, sollte aber geändert werden, da die Weiterleitung entfallen kann.

## Veröffentlicht am 2026-11-24

### Wettbewerbe

- **Die Übersicht eines Blocks nennt auch die Spieldifferenz.** Wo die Begegnungen eines Blocks auf mehr als ein Spiel gehen, nennt die Übersicht Siege, Niederlagen, Spieldifferenz und Tordifferenz, da die Spieldifferenz bei Gleichstand vor der Tordifferenz entscheidet. Die Übersicht sagt nicht mehr, wie ihre Spieler eingestuft werden.

- **Die Kachel eines Wettbewerbs in der Leiste der Bereiche ist so breit wie sein Name.** Ein kurzer Name hat keine Kachel mehr, die so breit ist wie die eines langen.

### Apps

- **Ein Schlüssel kann jetzt etwas ändern.** Ein Schlüssel, der zum Lesen und Schreiben gemacht wurde, darf in einem Turnier tun, was das Konto tun darf, für das er gemacht wurde: der Schlüssel eines Verantwortlichen alles, der eines Ergebniserfassers, was mit Ergebnissen getan wird, und sonst nichts. Legen Sie unter **API-Schlüssel** in Ihrem Konto einen an, beschränken Sie ihn nach Wunsch auf ein Turnier und widerrufen Sie ihn jederzeit. **Die POST-Endpunkte der API** in der Hilfe sagen, was eine App senden darf. Sie werden noch festgelegt, und einige werden wieder entfernt. Halten Sie einen Schlüssel so geheim wie ein Passwort.

## Veröffentlicht am 2026-11-22

### Das Turnier

- **Die Croquet-Regionen Neuseelands können gewählt werden.** Central Districts, Counties Manukau, Marlborough Nelson West Coast, South Canterbury und die anderen Regionen, in die Neuseelands nationale Turniere aufgeteilt sind, sind als Region eines Turniers aufgeführt, neben den Provinzen.

- **Die E-Mail über einen entfernten nationalen oder internationalen Status sagt das.** Wenn die Administratorin oder der Administrator einem Turnier den Status entzieht, sagt die E-Mail an seine Verantwortlichen jetzt, dass er entfernt wurde, und bittet Sie zu sagen, warum Sie nicht einverstanden sind, falls Sie es nicht sind. Sie nennt die Australian Open als Beispiel für eine nationale Veranstaltung und die WCF Association Croquet Singles als Beispiel für eine internationale.

### Spieler

- **Ein Weltranglistenname, den die Weltrangliste nicht kennt, folgt einem korrigierten Namen.** Eine Korrektur des Namens ließ den **Name des Weltranglistenspielers** bisher, wie er war, sodass ein Spieler, der als „aaa“ hinzugefügt und zu „Tim Murphy“ korrigiert wurde, der Rangliste weiter als „aaa“ bekannt war. Wo die Rangliste den Namen nicht kennt, mit dem der Spieler geöffnet wurde, wird er jetzt zum korrigierten Namen, während Sie ihn tippen, bis Sie selbst in den Weltranglistennamen tippen. Einer, den die Rangliste kennt, was das Häkchen daneben zeigt, bleibt.

- **Eine Vorgabe wird als die Zahl angezeigt, die sie ist.** Die Liste der Spieler zeigt „4“ für eine Vorgabe, die Sie als „4.0“ getippt haben, und „4“ für „+4“. Eine Vorgabe mit Nachkommastelle, etwa „-1.5“, wird angezeigt, wie sie ist. Sie können sie weiterhin mit Vorzeichen oder Punkt tippen.

### Apps

- **Eine App kann Ihre Turniere über die API der Website lesen.** Die Website hat eine öffentliche API (siehe **Hilfe für App-Entwickler**), die vorerst nur liest. Sie können unter **API-Schlüssel** in Ihrem Konto einen Schlüssel erstellen, um einer App ein eigenes Kontingent zu geben: Er kann nur zum Lesen oder zum Lesen und Schreiben erstellt werden, kann auf ein Turnier beschränkt werden und kann jederzeit widerrufen werden. Halten Sie einen Schlüssel so geheim wie ein Passwort.

### Was die Öffentlichkeit sieht

- **Die kommenden Turniere auf der Startseite enthalten ein Turnier, das in den letzten zwei Tagen begonnen hat.** Ein Turnier wird von sechzig Tagen vor seinem Beginn bis zu dem Tag aufgeführt, an dem es endet, aber eines, das vor mehr als zwei Tagen begonnen hat, entfällt. So ist es an den Tagen, an denen gespielt wird, zu finden, bevor jemand ein Spiel eingetragen hat, und nach den ersten zwei Tagen steht es unter den neuesten Ergebnissen, sobald ein Spiel hinzugefügt wurde.

- **Ein K.-o.-Turnier sagt, über wie viele Spiele die Matches jeder Runde gehen.** Über jeder Runde im Raster eines K.-o.-Turniers und in der Übersicht unter dem Namen jeder Runde steht jetzt "Maximal 3 Spiele" (oder was Sie für die Runde gewählt haben), damit niemand die Ergebnisfelder zählen muss.

## Veröffentlicht am 2026-11-15

### Das Turnier

- **Die beiden Häkchen für eine nationale und eine internationale Veranstaltung stehen in einem Kasten unter "Optional".** Auf der Seite, die ein Turnier anlegt oder ändert, waren **Veranstaltung auf nationaler Ebene** und **Veranstaltung auf internationaler Ebene** das Einzige, wonach unter dem Untertitel gefragt wurde, und manche hielten sie für eine Wahl, die getroffen werden muss. Ein Turnier muss keines von beiden sein, und der Kasten sagt das jetzt. Das Wort ist in jeder Sprache der Website ergänzt, und die Übersetzungen außer dem Englischen brauchen den Blick eines Muttersprachlers.

- **Ein Turnier, das nur zum Testen angelegt wurde, darf der Administrator archivieren, und er benachrichtigt Sie.** Wer die Website kennenlernt, legt manchmal auf der echten Website ein Turnier an, das immer nur ein Test war. Der Administrator kann es jetzt archivieren und seinen Verantwortlichen eine E-Mail schicken, in der eine Website zum Ausprobieren genannt wird, auf der sie üben können. Nichts wird gelöscht, ein archiviertes Turnier lässt sich also wiederherstellen. Verantwortliche, die ihr Konto vergessen haben, und Schreiber erhalten keine E-Mail.

### Spieler

- **Ein Doppelpaar kann auch mit einem Schrägstrich, einem Pluszeichen oder dem englischen Wort "and" geschrieben werden, nicht nur mit einem Et-Zeichen.** "Sam Someone / Alex Another" ist dasselbe Paar wie "Sam Someone & Alex Another". Das Wort "and" zählt nur, wenn es allein steht, ein Name wie "Sam Anderson" wird also nicht für ein Paar gehalten. Wo ein Paar im Schweizer System oder in einem Block gespielt wird, wird es im Ergebnis des Schweizer Systems als "T. Murphy & A. Sharpe" genannt und über einer Blocktabellenspalte als "TM&AS".

## Veröffentlicht am 2026-11-11

### Das Turnier

- **Der Name eines Turniers schlägt die Namen vor, die die Website schon hat.** Ein Turnier gehört oft zu einer Reihe, die jedes Jahr unter fast demselben Namen gespielt wird. Wenn Sie auf der Seite, die ein Turnier anlegt oder ändert, in **Name** tippen, werden deshalb die Namen der Turniere der Website vorgeschlagen. Ein Name wird vorgeschlagen, wenn er jedes eingegebene Wort enthält, in beliebiger Reihenfolge und Schreibweise; „CNSW Bronze“ findet also „CNSW AC Bronze Medal“. Wählen Sie einen per Klick oder mit den Pfeiltasten und der Eingabetaste (Enter) und ändern Sie ihn beliebig. Mit Escape verschwinden die Vorschläge. Ein Name wird nur einmal vorgeschlagen, egal wie viele Turniere ihn haben, und einem Turnier, das Sie ändern, wird sein eigener Name nicht angeboten.

### Wettbewerbe

- **Ein Wettbewerb öffnet sich auf dem Reiter Ergebnisse, sobald ein Spiel eingetragen wurde.** Wer zu einem Wettbewerb zurückkehrt, um weitere Ergebnisse einzutragen, muss nicht mehr jedes Mal auf **Ergebnisse** drücken. Ein Wettbewerb ohne Spiel in Verwendung, auch einer, dessen einziges Spiel archiviert wurde, öffnet sich weiterhin auf **Spieler**. Ein Ergebniserfasser sieht wie bisher nur **Ergebnisse**.

- **Wird ein Wettbewerb oder ein Test archiviert, erhält er hinter seinem Namen eine Nummer, damit sein Name wieder verwendet werden kann.** Ein Wettbewerb, der als falsche Art angelegt wurde, muss archiviert und neu hinzugefügt werden, und der neue darf jetzt den Namen des alten tragen. Wird "Block A" archiviert, heißt er danach "Block A (1)", mit der ersten Nummer, auf die kein anderer Wettbewerbsname endet. Seine Adresse bleibt, wie sie war, und ein wiederhergestellter Wettbewerb behält den neuen Namen. Ein archivierter Test wird auf dieselbe Weise nummeriert und bleibt unverändert, wenn der Kurzname einer Mannschaft geändert wird. Siehe [Wettbewerbe](../tournament-managers/standard-tournament/competitions.md).

## Veröffentlicht am 2026-11-10

Das sind die wichtigsten Änderungen für alle, die Turniere leiten. Die [Hilfe für Verantwortliche](../tournament-managers/index.md) hat alle Einzelheiten.

### Spieler

- **Spieler werden einmal eingetragen, im Turnier.** Bisher wurden Spieler in jedem Wettbewerb hinzugefügt. Jetzt ist der Reiter **Spieler** des Turniers der Ort, an dem Sie sie hinzufügen, korrigieren, ordnen und archivieren, und ein Spieler, der dort korrigiert wird, ist in jedem Wettbewerb, in dem er spielt, und auf jeder öffentlichen Seite korrigiert. Siehe [Spieler](../tournament-managers/standard-tournament/players.md).

- **Viele Spieler lassen sich auf einmal hinzufügen.** Drücken Sie auf dem Reiter **Spieler** neben **Spieler hinzufügen** auf **Mehrere Spieler hinzufügen** und fügen Sie eine Liste mit einer Zeile je Spieler ein. Jeder Spieler der Liste wird hinzugefügt. Die erste Zeile der Liste benennt die Felder.

- **Ein Doppelpaar lässt sich aus zwei bereits eingetragenen Spielern bilden.** Drücken Sie auf dem Reiter **Spieler** auf **Paar hinzufügen**, wählen Sie den ersten und den zweiten Spieler und drücken Sie erneut auf **Paar hinzufügen**. Das Paar heißt "Sam Someone & Alex Another", oder "Peter & Rosie Landrebe", wenn beide denselben Nachnamen haben. Der Dialog bleibt offen, damit das nächste Paar gebildet werden kann. Siehe [Spieler](../tournament-managers/standard-tournament/players.md#adding-a-pair).

- **Ein Spieler kann eine Vorgabe haben**, etwa 4, +4 oder -1.5. Sie steht hinter dem Namen des Spielers, zusammen mit dem, was er vertritt, falls es etwas gibt, wie in Tim Murphy (4, Australia).

- **Was ein Spieler vertritt, wird vorgeschlagen.** Während Sie es eingeben, werden die Vereine und Länder vorgeschlagen, die Spieler in irgendeinem Turnier und in jeder Sportart vertreten haben. Tippen Sie zwei Buchstaben, um zu beginnen.

### Wettbewerbe

- **Eine Schaltfläche fügt einen Wettbewerb hinzu.** Statt der getrennten Schaltflächen für einen neuen Block, ein neues Schweizer System und ein neues K.-o.-Turnier drücken Sie auf **Wettbewerb hinzufügen**. Der Dialog fragt nach dem Namen und der Art (Block, K.-o.-Turnier oder Schweizer System) und dann danach, was diese Art braucht: auf wie viele Gewinnspiele jedes Match gespielt wird (Best of) und bei einem K.-o.-Turnier die Plätze im Tableau. Er bleibt offen, damit Sie mehrere auf einmal hinzufügen können. Die Art eines Wettbewerbs lässt sich danach nicht mehr ändern: Archivieren Sie ihn und fügen Sie ihn neu hinzu. Siehe [Wettbewerbe](../tournament-managers/standard-tournament/competitions.md).

- **Ein K.-o.-Turnier kann die Verlierer einer Runde eines anderen K.-o.-Turniers aufnehmen.** Drücken Sie im Dialog eines K.-o.-Turniers auf **K.-o.-Turnier der Verlierer hinzufügen**, geben Sie ihm einen Namen und wählen Sie die Runde, deren Verlierer darin weiterspielen. Seine Spieler werden dort eingetragen, sobald jedes Match entschieden ist, Sie tragen sie also nicht von Hand ein.

- **Bei einem Block lässt sich festlegen, wie Spieler mit gleich vielen gewonnenen Matches unterschieden werden.** Wählen Sie im Dialog eines Blocks seine Einstellung **Bei Gleichstand**: Spieldifferenz, dann Tordifferenz, dann wer wen geschlagen hat; wer wen geschlagen hat allein; oder andere, also kein bekanntes Verfahren, sodass die Spieler gleichauf bleiben und sich einen Platz teilen. Ein neuer Block beginnt mit Spieldifferenz, dann Tordifferenz, dann wer wen geschlagen hat.

- **Ein Wettbewerb kann angeben, bis zu wie vielen Toren seine Spiele höchstens gespielt werden.** Im Dialog eines Wettbewerbs nimmt **Höchstzahl der Tore** eine ganze Zahl ab 1 an. Lassen Sie das Feld leer, wenn es keine Höchstzahl geben soll, dann gilt für den Wettbewerb der übliche Wert seiner Sportart: 26, oder 13 im Golf Croquet.

### Spieler in einem Wettbewerb

- **Spieler kommen aus einer Liste in einen Wettbewerb.** Wählen Sie auf der Seite eines Wettbewerbs einen Spieler des Turniers aus der Auswahlliste und drücken Sie auf **Spieler hinzufügen**. Die Auswahlliste bietet nur Spieler an, die noch nicht im Wettbewerb sind. In einem K.-o.-Turnier bietet sie für die übrigen Plätze auch **Freilos** an. Siehe [Spieler in einen Wettbewerb eintragen](../tournament-managers/standard-tournament/entering-players-in-a-competition.md).

- **Mehrere Spieler lassen sich auf einmal in einen Wettbewerb eintragen.** Drücken Sie auf dem Reiter **Spieler** eines Wettbewerbs neben **Spieler hinzufügen** auf **Mehrere hinzufügen**, haken Sie die gewünschten Spieler an, oder das Kästchen über der Liste für alle, und drücken Sie auf **Auswahl hinzufügen**. Sie werden in der Reihenfolge des Turniers eingetragen. Wenn sich einige nicht hinzufügen lassen, sagt ein zweiter Dialog, welche und warum, und fragt, ob die übrigen hinzugefügt werden sollen. Siehe [Spieler in einen Wettbewerb eintragen](../tournament-managers/standard-tournament/entering-players-in-a-competition.md#adding-several).

### Das Turnier

- **Ein neues Turnier beginnt im aktuellen Monat.** Sein Beginn ist der Erste dieses Monats und sein Ende derselbe Tag, und das Ende folgt dem Beginn, bis Sie ein eigenes wählen.

- **Land, Region und Sportart wählen Sie aus Listen.** Ein Turnier braucht ein Land und eine Sportart. Wenn Sie ein anderes Land wählen, wird die Region gelöscht. Die Flagge eines Spielers oder einer Mannschaft wählen Sie aus einer Liste, in der die Länder mit den meisten Einträgen zuerst stehen.

- **Die Leiste der Bereiche hält mit den Wettbewerben Schritt.** Nachdem Sie einen Wettbewerb oder einen Test hinzugefügt, geändert, verschoben, archiviert oder wiederhergestellt haben, bietet die Leiste auf der Seite des Turniers an, was das Turnier jetzt hat, ohne dass Sie die Seite neu öffnen müssen.

- **Ein Hilfesymbol auf mehr Verwaltungsseiten.** Das runde Fragezeichen steht auf den Seiten, die ein Turnier anlegen und ändern, auf der Reiterleiste eines Turniers und eines Wettbewerbs und neben der Liste der Turniere. Jedes führt zur Hilfe für das, was Sie gerade ansehen, in einem neuen Tab, damit die Seite erhalten bleibt.

### Notizen

- **Notizen der Verantwortlichen: Nutzen Sie sie statt eines Kommentars, um Spielern zu sagen, was sie wissen müssen.** Das Format, eine Änderung der Spielreihenfolge, die Uhrzeit des Mittagessens. Eine Notiz wird auf dem Reiter **Notizen** des Turniers geschrieben, mit einem Titel und einer Beschreibung in Markdown, und Sie können sie vor dem Hinzufügen in der Vorschau ansehen. Spieler finden Notizen auf der öffentlichen Seite Notizen des Turniers. Eine Notiz, die sie nicht gelesen haben, ist mit einem Sternchen markiert, und der Bereich Notizen auf jeder Seite des Turniers ebenfalls, bis sie sie öffnen. Eine Notiz, die Sie bearbeiten, wird für alle, die sie gelesen hatten, erneut markiert. Siehe [Notizen](../tournament-managers/standard-tournament/notes.md).

- **Was bisher die Notizen eines Turniers waren, ist jetzt sein Untertitel.** Was Sie dort geschrieben haben, bleibt als Untertitel des Turniers erhalten und steht weiterhin unter dem Namen des Turniers auf jeder öffentlichen Seite. Er wird in Markdown geschrieben und darf bis zu 2000 Zeichen lang sein. Er ist für das, was Leser wissen sollten, auf welcher Seite sie auch sind. Nutzen Sie eine Notiz für Neuigkeiten, die sich im Lauf des Turniers ändern.

### Was die Öffentlichkeit sieht

- **Ein Block zeigt, auf welchem Platz jeder Spieler steht**, in einer letzten Spalte mit der Überschrift #, mit einer Zeile darunter, die sagt, wie Spieler mit gleich vielen gewonnenen Matches unterschieden wurden.

- **Der Interstate Shield wird nach Netto-Matches gereiht.** Die Mannschaften werden nach Tests gereiht: den gewonnenen Matches abzüglich der verlorenen Matches.
