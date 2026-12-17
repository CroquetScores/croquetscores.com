# Spieler

Auf dem Reiter **Spieler** der Turnierseite werden die Spieler des Turniers eingegeben, korrigiert, geordnet und beiseitegelegt. Es ist der Reiter, auf dem sich die Seite öffnet, weil die Spieler das Erste sind, was zu einem Turnier eingegeben wird.

Spieler werden hier einmal eingegeben, in das Turnier. In welchen Wettbewerben jeder spielt, wird danach entschieden, auf der Seite jedes Wettbewerbs, aus den hier eingegebenen Spielern. Siehe [Spieler in einen Wettbewerb aufnehmen](entering-players-in-a-competition.md).

![Der Reiter Spieler, mit eingegebenen Spielern und einem archivierten](images/players-tab.png)

## Spieler hinzufügen {#add-a-player}

Drücken Sie **Spieler hinzufügen** über der Liste. Ein Dialog öffnet sich über der Seite.

![Der Dialog Spieler hinzufügen, ausgefüllt](images/add-player-dialog.png)

**Name** ist Pflicht. Es ist der Name des Spielers, wie er auf jeder Seite gezeigt wird, zwischen 3 und 254 Zeichen lang. Zwei Spieler eines Turniers können nicht denselben Namen haben, wie auch immer er groß- und kleingeschrieben ist; teilen zwei Spieler wirklich einen Namen, unterscheiden Sie sie im Namen selbst, etwa „Andrew Hobbs (2)“.

**Vertritt** ist das, wofür der Spieler spielt, so geschrieben, wie ein Leser es sagen würde: ein Verein, eine Region oder ein Land, etwa „Canterbury Croquet Club“. Es steht in Klammern hinter dem Namen. Es kann leer bleiben. Während Sie tippen, wird angeboten, was für Spieler irgendeines Turniers der Website als Vertretung hinzugefügt wurde, wo ein Wort davon mit dem beginnt, was Sie getippt haben, damit ein Verein so geschrieben wird, wie er schon einmal geschrieben wurde; die Tabulatortaste übernimmt den Vorschlag, der hinter dem Cursor steht.

**Flagge** ist die Flagge, die neben dem Namen des Spielers gezeigt wird. Sie ist eine Auswahlliste der Orte nach Namen, „keine“ zuerst, dann die Orte, an denen die meisten Turniere gespielt werden; tippen Sie den Anfang eines Namens, um dorthin zu springen. Sie kann auf „keine“ bleiben, was bei den meisten Spielern so ist. Was ein Spieler vertritt und welche Flagge er führt, wird getrennt gehalten, weil ein Spieler für einen Verein in einem Land spielen und die Flagge eines anderen führen kann.

**Vorgabe** ist die Vorgabe des Spielers, wenn er eine hat: ein Vorzeichen, bis zu zwei Ziffern und ein Bruch aus einer Ziffer, etwa 4, +4 oder -1.5. Sie wird so gespeichert, wie Sie sie schreiben, und steht in Klammern zusammen mit dem, was der Spieler vertritt, vor diesem. Sie kann leer bleiben.

**Name des Weltranglistenspielers** ist der Name, unter dem die Weltrangliste den Spieler kennt. Danach wird nur bei einem Turnier im Association Croquet oder Golf Croquet gefragt, den beiden Sportarten, deren Spieler die Weltrangliste in einer Liste führt. Die Spieler im American 6 Wicket sind der Rangliste unter ihrem eigenen Namen bekannt; danach wird dort also nicht gefragt, und der Name in der Weltrangliste ist bei jedem Spieler immer sein Name. Während Sie einen Spieler hinzufügen, folgt er dem Namen, während Sie ihn tippen, weil die meisten Spieler der Rangliste unter ihrem eigenen Namen bekannt sind, und hört auf zu folgen, sobald Sie in ihm selbst tippen. Bleibt er leer, wird der Name des Spielers gespeichert.

Während Sie einen Namen tippen, werden die Spieler angeboten, die die Weltrangliste kennt und deren Namen so beginnen, damit Sie einen Namen so übernehmen können, wie die Rangliste ihn schreibt, statt ihn auszutippen. Neben dem Namen in der Weltrangliste sagt ein Haken, dass die Rangliste den Namen kennt, und ein Fragezeichen, dass sie ihn nicht kennt: Vielleicht ist er falsch geschrieben, oder der Spieler ist neu in der Rangliste. Das ist nur ein Hinweis. Ein Name, den die Rangliste nicht kennt, wird genauso bereitwillig gespeichert wie einer, den sie kennt.

Drücken Sie **Hinzufügen**. Der Spieler wird hinzugefügt, der Dialog sagt es, und seine Felder werden für den nächsten Spieler geleert, mit dem Cursor wieder im Namen. Geben Sie so die ganze Liste ein und drücken Sie dann **Abbrechen**, um den Dialog zu schließen. Abbrechen speichert nichts, was nicht schon hinzugefügt war.

![Der Dialog, nachdem ein Spieler hinzugefügt wurde](images/add-player-dialog-added.png)

Ein Spieler heißt nie „Bye“, das englische Wort für Freilos. Die Freilose eines K.-o.-Turniers werden im K.-o.-Turnier selbst hinzugefügt, dort, wo ihre Spieler aufgenommen werden; ein Name, der „Bye“ lautet oder „Bye“ mit einer Nummer, wie „Bye 2“, „Bye-2“ oder „Bye (2)“, wird deshalb abgelehnt, und der Dialog erklärt, warum.

## Mehrere Spieler hinzufügen {#adding-multiple-players}

Um eine ganze Liste auf einmal hinzuzufügen, drücken Sie **Mehrere Spieler hinzufügen** neben **Spieler hinzufügen**. Ein Dialog öffnet sich über der Seite mit einem einzigen Feld, das mehrere Textzeilen aufnimmt. Sie können die Liste aus einer Tabellenkalkulation kopieren und in das Feld einfügen.

**Die erste Zeile nennt die Felder** (eine Liste, deren erste Zeile keine nennt, wird mit „First row must be field names“ abgelehnt), getrennt durch Kommas oder Tabulatoren: **Name** und beliebige von **Representing**, **Flag**, **Handicap** und **WorldRankingPlayerName**, in beliebiger Reihenfolge. Diese Namen werden auf Englisch getippt, in welcher Sprache die Website auch ist. **Name** muss dabei sein. **Jede weitere Zeile ist ein Spieler**, mit einem Wert für jedes Feld in derselben Reihenfolge, auf dieselbe Weise getrennt. Hat ein Spieler für ein Feld nichts, bleibt es leer, aber das Komma oder der Tabulator bleibt stehen. Zum Beispiel mit Kommas:

```
Name,Representing,Flag
Sam Someone,Canterbury Croquet Club,New Zealand
Alex Another,,England
```

- **Name, Vertritt und Name des Weltranglistenspielers** unterliegen denselben Regeln wie beim Hinzufügen eines einzelnen Spielers (siehe [Spieler hinzufügen](players.md#add-a-player)). Ein Name ist zwischen 3 und 254 Zeichen lang, ist nicht schon im Turnier, wie auch immer er groß- und kleingeschrieben ist, und ist nicht „Bye“.
- **Flagge** ist der Name des Landes oder Ortes, in Ihrer Sprache, so wie ihn die Liste im Dialog Spieler hinzufügen anbietet, etwa Neuseeland.
- **Vorgabe** ist ein Vorzeichen, bis zu zwei Ziffern und ein Bruch aus einer Ziffer, etwa 4, +4 oder -1.5.
- Ein Spieler ohne **WorldRankingPlayerName** ist unter seinem Namen bekannt, wie beim einzelnen Hinzufügen.
- **Kommas oder Tabulatoren.** Aus einer Tabellenkalkulation kopierte Zellen sind durch Tabulatoren getrennt, eine von Hand getippte Liste meist durch Kommas. Beides geht. Enthält die erste Zeile einen Tabulator, wird die ganze Liste mit Tabulatoren gelesen, sonst mit Kommas.
- Ein Wert, der das Trennzeichen enthält, steht in doppelten Anführungszeichen, wie eine Tabellenkalkulation ihn schreibt: "Smith, John" in einer durch Kommas getrennten Liste. Ein Anführungszeichen innerhalb eines Werts wird doppelt geschrieben.
- Bei jedem Wert werden die Leerzeichen an den Enden entfernt, und eine Zeile ohne Inhalt wird übergangen.
- Eine Liste enthält höchstens 500 Spieler. Fügen Sie den Rest in einer weiteren Liste hinzu.

Drücken Sie **Hinzufügen**. Die ganze Liste wird geprüft, bevor etwas davon gespeichert wird; eine Liste mit einem Fehler fügt also niemanden hinzu. Was nicht stimmt, steht unter dem Feld, in der Zeile, in der es steht, wobei die erste Zeile als Zeile 1 zählt. Jeder Fehler wird aufgeführt, nicht nur der erste, und was Sie getippt haben, bleibt stehen, damit Sie es berichtigen können. Sobald die Liste gespeichert ist, schließt sich der Dialog, und der Reiter Spieler führt die neuen Spieler auf, in der Reihenfolge, in der Sie sie geschrieben haben. Anders als bei **Spieler hinzufügen**, das für den nächsten Spieler offen bleibt, gibt es hier keinen nächsten: Die Liste war der nächste.

Das **?** in der Titelleiste des Dialogs führt hierher. Dieser Dialog und Spieler hinzufügen bleiben im Fenster, wohin die Seite auch gescrollt wurde.

## Ein Paar hinzufügen {#adding-a-pair}

In einem Doppelturnier ist ein Paar ein eigener Spieler. Es gibt zwei Wege, eines hinzuzufügen.

- **Mit Spieler hinzufügen.** Fügen Sie das Paar hinzu, als wäre es ein einzelner Spieler, und tippen Sie seinen Namen mit einem Und-Zeichen zwischen den beiden, etwa „Joe Blow & Jane Doe“. In einem Turnier nur für Doppel ist das der schnellere Weg, da niemand doppelt aufgenommen wird.
- **Mit Paar hinzufügen.** Bilden Sie das Paar aus zwei schon aufgenommenen Spielern, wie unten beschrieben. Wenn die meisten Ihrer Einzelspieler auch Doppel spielen, ist das der schnellere Weg, da die Spieler schon zur Auswahl stehen.

Besser ist es, Einzel und Doppel in je einem eigenen Turnier auszutragen.

Drücken Sie **Paar hinzufügen** neben **Spieler hinzufügen**. Die Schaltfläche wird angeboten, wenn zwei Spieler zur Auswahl stehen. Es öffnet sich ein Dialog mit **Erster Spieler** und **Zweiter Spieler**, die jeweils aus den Spielern in Verwendung gewählt werden. Die zweite Liste lässt den zuerst gewählten Spieler aus, da ein Spieler nicht mit sich selbst gepaart werden kann. Drücken Sie **Paar hinzufügen**, um das Paar zu bilden. Der Dialog bleibt offen, sagt, welches Paar hinzugefügt wurde, und leert beide Auswahlen, damit das nächste Paar gebildet werden kann, wie es **Spieler hinzufügen** tut. Das Paar erscheint sofort in der Liste hinter dem Dialog. Drücken Sie **Abbrechen**, wenn Sie alle Paare gebildet haben, die Sie brauchen.

![Der Dialog Paar hinzufügen mit zwei gewählten Spielern](images/add-pair-dialog.png)

Das Paar wird nach den beiden Spielern benannt, in der Reihenfolge, in der Sie sie gewählt haben: „Sam Someone & Alex Another“. Haben beide denselben Nachnamen, heißt es nach den beiden Vornamen und dem einen Nachnamen: „Peter & Rosie Landrebe“. Der Nachname ist das letzte Wort eines Namens, mit den kleinen Wörtern davor (wie in „van der Berg“) und einer Generation danach (wie in „Smith Jr“). Eine Generation allein ist kein Nachname.

Das Paar vertritt, was seine Spieler vertreten. Vertritt nur einer von ihnen etwas, vertritt das Paar das. Vertreten beide dasselbe, vertritt das Paar es einmal. Vertreten sie Verschiedenes, vertritt das Paar beides, erst den ersten, dann den zweiten, wie „Canterbury Croquet Club / Melbourne“.

Die beiden Spieler bleiben, wie sie sind, und können weiter in eigene Wettbewerbe aufgenommen werden. Nichts verbindet das Paar danach mit ihnen: Korrigieren oder archivieren Sie einen von ihnen, behält das Paar den Namen und die Vertretung, mit denen es gebildet wurde, und wird für sich korrigiert. Das Paar wird mit den anderen Spielern aufgelistet, wie jeder von ihnen in Wettbewerbe aufgenommen und wie jeder von ihnen korrigiert oder archiviert. Ein Paar, dessen Namen das Turnier schon hat, wird abgelehnt: Dieselben zwei Spieler in derselben Reihenfolge lassen sich nicht zweimal zu einem Paar machen. Dieselben zwei in umgekehrter Reihenfolge sind ein anderer Name und ein anderes Paar.

## Einen Spieler korrigieren {#correcting-a-player}

Drücken Sie den Namen eines Spielers oder sein **Bearbeiten**, um denselben Dialog für diesen Spieler zu öffnen, mit dem Titel Spieler bearbeiten. Ändern Sie, was falsch ist, und drücken Sie **Speichern**, was die Änderung speichert und den Dialog schließt. Ein Spieler, dessen Name korrigiert wird, behält den Namen in der Weltrangliste, den er hatte, weil die Rangliste ihn weiterhin unter ihm kennt. Im American 6 Wicket ist der Name eines Spielers in der Weltrangliste immer sein Name, daher wird er mit dem Namen auch korrigiert.

![Der Dialog Spieler bearbeiten](images/edit-player-dialog.png)

Ein hier korrigierter Spieler ist überall korrigiert: in jedem Wettbewerb, in dem er ist, und auf jeder öffentlichen Seite.

## Spieler ordnen

Die Spieler sind in der Reihenfolge des Turniers aufgeführt; das ist die Reihenfolge, in der sie angeboten werden, wenn sie in Wettbewerbe aufgenommen werden, und die Reihenfolge, in der ein K.-o.-Turnier ausgelost wird. **Nach oben** und **Nach unten**, die Pfeile am Ende jeder Zeile, verschieben einen Spieler um einen Platz. Dem ersten Spieler wird Nach oben nicht angeboten und dem letzten nicht Nach unten. Um einen Spieler um mehrere Plätze auf einmal zu verschieben, ziehen Sie ihn mit der Maus oder dem Finger am Griff am Anfang seiner Zeile, ⠿, und lassen Sie ihn dort los, wo er hin soll. Wer dort loslässt, wo er begonnen hat, oder Escape drückt, verschiebt niemanden. Ein archivierter Spieler kann nicht gezogen werden, und ein Spieler, der zwischen den archivierten losgelassen wird, kommt als letzter der verwendeten.

## Einen Spieler archivieren {#archiving-a-player}

**Archivieren** legt einen Spieler beiseite: versehentlich eingegeben oder vom ganzen Turnier zurückgetreten. Ein archivierter Spieler steht unter **Archivierte Spieler**, durchgestrichen, hinter den Spielern in Gebrauch, und bietet nur **Wiederherstellen** an. Ein archivierter Spieler ist in keinem Wettbewerb und erscheint auf keiner öffentlichen Seite.

Ein Spieler, der irgendein Spiel gespielt hat, kann nicht archiviert werden, weil die Spiele dann gegen jemanden wären, den es nicht mehr gibt; einem solchen Spieler wird Archivieren deshalb nicht angeboten. Ein Spieler, dessen Spiele alle archiviert sind, kann archiviert werden.

Einen Spieler zu archivieren, der in keinem Wettbewerb ist, fragt nicht zuerst, weil das Wiederherstellen alles zurückbringt. Einen Spieler zu archivieren, der in einem Wettbewerb ist, fragt zuerst, weil das Archivieren ihn aus jedem Wettbewerb nimmt, in dem er ist, und das Wiederherstellen ihn nicht zurückbringt.

![Die Frage vor dem Archivieren eines Spielers, der in Wettbewerben ist](images/archive-player-asks.png)

Weiter: [Wettbewerbe](competitions.md).
