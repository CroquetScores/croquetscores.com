# Ergebnisse

Die Seite eines Tests wird über seinen Namen auf dem Reiter Tests oder über die dunkelgrüne Leiste geöffnet. Ihre Überschrift sind die vollen Namen seiner Mannschaften, etwa „Australia v New Zealand“, mit der Zahl der erwarteten Begegnungen und dem Best of jeder darunter. Seine Ergebnisse sind die Seite, ohne Reiter. Ein Verantwortlicher und ein Ergebniserfasser sehen dieselbe Seite, weil ein Ergebniserfasser mit einem Ergebnis alles tun kann, was ein Verantwortlicher kann.

![Die Seite eines Tests, mit seinen Ergebnissen](images/test-page-panel.png)

## Wie die Ergebnisse angeordnet sind

Die Ergebnisse sind nach Mannschaft angeordnet und nicht danach, wer gewonnen hat, in einer Tabelle, deren Überschrift der Kurzname der ersten Mannschaft, „v“ und der der zweiten ist. Jedes Ergebnis ist eine Zeile: der Spieler der ersten Mannschaft, dann beide Punktzahlen mit der der ersten Mannschaft zuerst, etwa „26tp - 14“, dann der Spieler der zweiten Mannschaft, wer von ihnen auch gewonnen hat. Die archivierten Ergebnisse sind darunter genauso angeordnet.

## Ein Ergebnis eingeben {#entering-a-score}

Drücken Sie **Ergebnis hinzufügen** über der Liste. Der Dialog liest sich, wie ein Ergebnis gesagt wird: der Sieger und seine Punkte, dann „schlug“, dann der Verlierer und seine Punkte.

![Der Dialog Ergebnis hinzufügen auf der Seite eines Tests](images/add-test-score-dialog.png)

Der Sieger wird aus den Spielern beider Mannschaften in Gebrauch gewählt, unter dem Namen jeder Mannschaft, die Spieler der ersten Mannschaft zuerst und die jeder Mannschaft in ihrer Reihenfolge. Zu Beginn ist niemand gewählt. Sobald der Sieger gewählt ist, wird der Verlierer nur aus der anderen Mannschaft angeboten, weil ein Spiel zwischen zwei Spielern derselben Mannschaft kein Spiel zwischen den Mannschaften ist. Ein archivierter Spieler wird nicht angeboten.

Punkte werden so eingegeben, wie der Erfasser sie aufgeschrieben hat: ihre Zahl und was darauf folgt, was so gespeichert und gezeigt wird, wie es eingegeben wurde, etwa „26tp“ für 26 Tore und einen Triple Peel. Die Zahl sind die Ziffern, mit denen die Punkte beginnen; Punkte, die nicht mit einer Ziffer beginnen, werden abgelehnt.

Ein Spiel, das bei gleichen Punkten gewonnen wurde, etwa weil es durch die Zeit beendet und anders entschieden wurde, sagt durch eine Markierung hinter den Punkten des Siegers, wer gewonnen hat: „6w“ schlug „6“. Die Markierungen sind „w“, „won“ und „winner“. Die Punkte des Siegers müssen höher sein als die des Verlierers oder markiert, es sei denn, das Turnier erlaubt Unentschieden; dann werden gleiche Punkte ohne Markierung als Unentschieden gespeichert.

Können die Spieler nicht gelesen werden, sagt der Dialog das über den Feldern, mit „The players could not be read. Close this dialog and open it again.“, statt niemanden anzubieten. Tun Sie, was er sagt.

Drücken Sie **Spiel hinzufügen**. Das Spiel wird hinzugefügt, der Dialog sagt welches, und die Felder werden für das nächste geleert, weil Ergebnisse am Ende einer Sitzung im Schwung von einer Tafel abgelesen werden. Drücken Sie **Abbrechen**, wenn alle drin sind.

## Ein Ergebnis in einem Advantage-Test eingeben {#entering-an-advantage-score}

Ein Test wird als Advantage gespielt, wenn **Advantage Golf Croquet** in dem Dialog angehakt ist, der ihn auf dem Reiter **Tests** hinzufügt oder ändert. Jeder Spieler spielt dann bis zu einem eigenen Ziel, daher fragt **Ergebnis hinzufügen** statt nach Punkten nach den Toren, die jeder Spieler erzielt hat, und nach dem Ziel, bis zu dem er gespielt hat. Die Spieler wählen, das Spiel hinzufügen und den Dialog schließen Sie wie oben beschrieben.

Jeder Spieler hat eine eigene Zeile: **Sieger**, **Tore** und **Ziel**, dann „schlug“, dann **Verlierer**, **Tore** und **Ziel**. Alle vier Zahlen sind nötig, und es sind ganze Zahlen: nicht mehr Tore als das Ziel und ein Ziel von mindestens 1. Ein durch die Zeit beendetes Spiel wird genauso eingegeben, mit den Toren, die bis zum Abbruch erzielt waren.

Einen Prozentsatz geben Sie nie ein. Die Seite errechnet den SF% jedes Spielers, seine Tore als Prozentsatz seines Ziels, auf die nächste ganze Zahl gerundet, und zeigt ihn mit den Toren und dem Ziel daneben. 5 Tore bei einem Ziel von 6 schlagen 5 bei 8, angezeigt als „83% (5/6)“ und „63% (5/8)“. Sieger ist der Spieler mit dem höheren SF%, und das ist nicht immer der mit mehr Toren.

Haben beide Spieler denselben SF%, wie 3 von 6 und 4 von 8 beide 50% sind, geben Sie hinter den Toren oder dem Ziel des Siegers ein kleines „w“ ein, etwa „3w“, um zu sagen, wer gewonnen hat. Es ist die einzige Markierung, die hier angenommen wird, und sie wird abgelehnt, wenn der Sieger ohnehin vorn liegt. Ohne „w“ wird das Spiel abgelehnt, außer in einem Test, der Unentschieden zulässt; dort wird es als Unentschieden gespeichert.

**Bearbeiten** öffnet den Dialog mit den Toren und Zielen, wie sie eingegeben wurden.

## Begegnungen

Zwei Spieler, die aufeinandertreffen, spielen eine Begegnung über das Best of des Tests. Die Spiele zwischen ihnen sind die Spiele dieser Begegnung, und ein Spiel zwischen zwei Spielern, deren Begegnung schon entschieden ist, wird abgelehnt: Einer von ihnen hat mehr Spiele gewonnen, als der andere noch gewinnen könnte, oder jedes Spiel der Begegnung ist gespielt.

Eine Begegnung hat begonnen, wenn ihre beiden Spieler ein Spiel in Gebrauch haben. Ein Test beginnt nicht mehr Begegnungen, als er erwartet: Sobald so viele begonnen haben, wird ein Spiel zwischen zwei Spielern, die sich noch nicht getroffen haben, abgelehnt, während ein weiteres Spiel einer schon begonnenen Begegnung angenommen wird. Soll der Test mehr Begegnungen haben, ändern Sie ihn auf dem Reiter Tests, sodass er sie erwartet.

## Ein Ergebnis korrigieren {#correcting-a-score}

**Bearbeiten** öffnet denselben Dialog für dieses Ergebnis, mit dem Titel Ergebnis bearbeiten, mit seinen Spielern gewählt und seinen Punkten, wie sie eingegeben wurden. Neben seinen Punkten lassen sich auch seine Spieler ändern, gewählt wie beim Hinzufügen. Drücken Sie **Speichern**, um die Korrektur zu speichern und den Dialog zu schließen. Eine Korrektur behält das Ergebnis bei: Ein gewonnenes Spiel bleibt gewonnen, und ein unentschiedenes bleibt unentschieden. Ein Spiel, dessen Ergebnis falsch war, wird archiviert und neu eingegeben.

## Die Ergebnisse ordnen

Ergebnisse kommen in der Reihenfolge, in der sie eingegeben werden, deshalb bietet jedes Ergebnis in Gebrauch **Nach oben** und **Nach unten** an, was es mit dem Ergebnis daneben tauscht, damit die Liste in die Reihenfolge gebracht werden kann, in der die Spiele gespielt wurden.

## Ein Ergebnis archivieren

**Archivieren** legt ein Ergebnis beiseite, sodass es für nichts zählt. Es steht unter **Archivierte Ergebnisse**, durchgestrichen, und bietet nur **Wiederherstellen** an. Keines von beiden fragt zuerst, weil jedes das andere rückgängig macht. Jedes Ergebnis eines Tests kann archiviert werden, weil ein Test keine Runden hat, die voneinander abhängen.

Ein Ergebnis, dessen Spieler seither archiviert wurde, wird nicht wiederhergestellt, bevor der Spieler es ist, und die Seite sagt das.

Weiter: [Notizen](notes.md).
