# Inscribir jugadores en una competición

La página de una competición se abre desde su nombre en la pestaña Competiciones, o desde la barra verde oscuro. La encabeza el nombre de la competición, con dos pestañas debajo: **Jugadores** y **Resultados**. Una eliminatoria tiene una tercera, **Perdedores**, que se describe en [Una eliminatoria de perdedores](competitions.md#losers-knockout). Se abre en Jugadores, porque los jugadores se inscriben antes de que se juegue nada.

Un jugador de una competición es uno de los jugadores del torneo, así que se inscribe eligiéndolo en vez de escribiéndolo. Todo lo suyo salvo su puesto en la competición, y lo que traslada a ella, se cambia en la pestaña Jugadores del torneo.

![La pestaña Jugadores de un grupo, con cuatro jugadores inscritos](images/competition-players-tab.png)

## Añadir un jugador

Encima de la lista, una lista desplegable ofrece a todos los jugadores del torneo que aún no están en la competición, en el orden del torneo. Elige uno y pulsa **Añadir jugador**. El jugador se coloca, en el orden del torneo, entre los ya inscritos; el desplegable deja de ofrecerlo y el cursor vuelve al desplegable para que el siguiente pueda elegirse desde el teclado. Cuando todos los jugadores del torneo están en la competición, el desplegable no se muestra y la pestaña lo dice.

Los jugadores archivados del torneo no se ofrecen.

## Añadir varios jugadores {#adding-several}

Para preparar una competición con rapidez, pulsa **Añadir varios**, junto a **Añadir jugador**. Se ofrece cuando hay dos o más jugadores entre los que elegir. Abre un cuadro de diálogo que enumera a todos los jugadores del torneo que no están en la competición, en el orden del torneo, cada uno con una casilla para marcar. La casilla de encima de la lista los marca a todos.

![El cuadro de diálogo Añadir jugadores, con dos jugadores marcados](images/add-players-dialog.png)

Marca los jugadores que quieras y pulsa **Añadir seleccionados**. Se inscriben todos a la vez y se colocan en el orden del torneo, sea cual sea el orden en que los marcaste. Pulsa **Cancelar** para cerrar el cuadro sin añadir a nadie. Pulsar **Añadir seleccionados** sin nadie marcado no hace nada.

A veces un jugador marcado no puede inscribirse: otra persona puede haberlo puesto en la competición mientras el cuadro estaba abierto, o una eliminatoria puede tener menos plazas libres que jugadores marcados. En ese caso no se inscribe a nadie. Un segundo cuadro enumera los jugadores que no pueden añadirse, cada uno con su motivo, y pregunta si se añade al resto de los marcados. Pulsa **Añadir al resto** para inscribir a los que pueden, o **Cancelar** para volver a las marcas, que están como las dejaste, y cambiarlas. Si ninguno de los jugadores marcados puede inscribirse, no hay nada que decidir y los motivos se muestran encima de la lista.

Los byes de una eliminatoria no forman parte de esto. Se añaden de uno en uno desde la lista desplegable, como describe [Byes en una eliminatoria](#byes-in-a-knockout).

## Byes en una eliminatoria {#byes-in-a-knockout}

Una eliminatoria se juega solo cuando todas las plazas de su cuadro están ocupadas, y las plazas que dejan libres sus jugadores se rellenan con byes. Por eso en una eliminatoria el desplegable ofrece **Bye** primero, antes que los jugadores, y sigue ofreciéndolo por muchos byes que se añadan, porque un cuadro puede necesitar varios.

![Una eliminatoria de cuatro plazas con tres jugadores y un bye](images/knockout-players.png)

Un bye se coloca en el cuadro como un jugador: se puede subir, bajar y quitar, pero no se puede retirar, porque no juega nada. Un jugador inscrito en una eliminatoria con todas las plazas ocupadas se rechaza, y la pestaña lo dice bajo el desplegable.

El orden de los jugadores de una eliminatoria es su cuadro. Las dos primeras plazas se enfrentan en el primer partido, las dos siguientes en el siguiente, y así sucesivamente. Pon a los jugadores en el orden en que se va a jugar el cuadro antes de introducir ningún resultado, porque en cuanto la eliminatoria tiene una partida en uso sus jugadores quedan fijos: nadie puede añadirse, quitarse ni moverse. Un jugador sí puede retirarse.

![Una eliminatoria una vez introducida una partida: nadie puede añadirse, moverse ni quitarse](images/knockout-players-fixed.png)

## Los jugadores de una eliminatoria de perdedores

Los jugadores de una eliminatoria de perdedores no se inscriben a mano. Se colocan a medida que se deciden los partidos cuyos perdedores toma, así que su pestaña **Jugadores** solo los lista, y dice por qué.

## Orden

Los jugadores se listan en el orden de la competición, que es el orden en que se sortea una eliminatoria y en que se lista un grupo en su página pública. **Subir** y **Bajar** mueven a un jugador un puesto. Para mover a un jugador varios puestos a la vez, arrástralo por el asa al principio de su fila, ⠿, con el ratón o con el dedo, y suéltalo donde debe ir. Soltarlo donde empezó, o pulsar Escape, no mueve a nadie. Un bye se arrastra como un jugador; un jugador retirado no.

## Traslado {#carry-forward}

**Trasladar** dice lo que un jugador trae a una competición de partidas que no se anotaron aquí: los resultados de una fase anterior, o de partidas jugadas antes de que la competición se anotara en este sitio. Se ofrece en un grupo y en un suizo, que tienen clasificación en la que contarlo, y no en una eliminatoria.

![El diálogo Trasladar](images/carry-forward-dialog.png)

El diálogo pide seis cuentas: partidos ganados y perdidos, partidas ganadas y perdidas, y aros a favor y en contra. En una competición jugada como Advantage pide el SF% neto en lugar de los aros, que no cuentan en sus puntos porcentuales, y el SF% neto puede ser menor que 0. Todas son opcionales. Una cuenta dejada vacía no traslada nada, que no es lo mismo que trasladar 0, de modo que quien la cambie después la vea tal como se dejó. Pulsa **Guardar** para guardarlas.

En la cuadrícula del grupo, siempre que alguien del grupo traslade algo, lo que traslada cada jugador se muestra en un grupo de columnas propio con el título **Trasladado**, junto a los totales en los que se cuenta, para que lo jugado en el grupo pueda leerse aparte. Un recuento trasladado como 0 se muestra como 0, y uno dejado vacío queda en blanco. Lo que traslada un jugador retirado aparece tachado, como sus partidas, ya que no cuenta.

## Quitar a un jugador {#removing-a-player}

**Quitar** saca a un jugador inscrito por error. Sigue siendo uno de los jugadores del torneo, y vuelve a ofrecerse en el desplegable, pero no se guarda nada de su puesto en la competición, así que Quitar pregunta antes.

![La pregunta que se hace antes de quitar a un jugador](images/remove-player-asks.png)

Un jugador que tiene alguna partida en uso en la competición no puede quitarse, porque las partidas quedarían contra alguien que ya no está, y no se le ofrece Quitar. Un jugador cuyas únicas partidas están archivadas sí puede, y sus resultados archivados se van con él.

## Retirar a un jugador {#withdrawing-a-player}

**Retirar** es para un jugador que no va a jugar más en la competición. Sigue en ella, con las partidas que ha jugado, y se lista bajo **Jugadores retirados** después de los que siguen jugando. En una eliminatoria, su rival en un partido aún no decidido pasa a la siguiente ronda.

Retirar pregunta antes, porque cambia el desenlace de la competición: las partidas que el jugador no ha jugado se deciden sin él.

![La pregunta que se hace antes de retirar a un jugador](images/withdraw-player-asks.png)

Un jugador retirado ofrece solo **Anular retirada**, que lo devuelve entre los que juegan, después de los que se quedaron, sin preguntar.

![Un grupo con un jugador retirado](images/competition-players-withdrawn.png)

Siguiente: [Resultados](scores.md).
