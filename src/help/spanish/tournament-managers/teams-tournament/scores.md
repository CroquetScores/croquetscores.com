# Resultados

La página de un test se abre desde su nombre en la pestaña Tests, o desde la barra verde oscuro. La encabezan los nombres completos de sus equipos, como "Australia v New Zealand", con cuántos partidos se prevé que tenga y al mejor de cuántas partidas es cada uno debajo. Sus resultados son la página, sin pestañas. Un gestor y un anotador ven la misma página, porque un anotador puede hacer con un resultado todo lo que hace un gestor.

![La página de un test, con sus resultados](images/test-page-panel.png)

## Cómo se disponen los resultados

Los resultados se disponen por equipo y no por quién ganó, en una tabla encabezada por el nombre corto del primer equipo, "v" y el del segundo. Cada resultado es una fila: el jugador del primer equipo, después ambos puntos con los del primer equipo primero, como "26tp - 14", después el jugador del segundo equipo, sea cual sea de los dos el que ganó. Los resultados archivados se disponen igual debajo.

## Introducir un resultado {#entering-a-score}

Pulsa **Añadir resultado**, encima de la lista. El diálogo se lee como se dice un resultado en voz alta: el ganador y sus puntos, después "ganó a", después el perdedor y sus puntos.

![El diálogo Añadir resultado en la página de un test](images/add-test-score-dialog.png)

El ganador se elige de entre los jugadores en uso de ambos equipos, bajo el nombre de cada equipo, los jugadores del primer equipo primero y los de cada equipo en el orden del equipo. Al principio no hay nadie elegido. Una vez elegido el ganador, el perdedor se ofrece solo del otro equipo, porque una partida entre dos jugadores del mismo equipo no es una partida entre los equipos. Un jugador archivado no se ofrece.

Un resultado se escribe tal como lo apuntó el anotador: su número de puntos y lo que venga después, que se guarda y se muestra tal como se escribió, como "26tp" para 26 aros y un triple peel. El número son los dígitos con que empieza el resultado; un resultado que no empieza por un dígito se rechaza.

Una partida ganada con los puntos igualados, como cuando la detiene el tiempo y se decide de otra manera, dice quién la ganó mediante una marca tras los puntos del ganador: "6w" ganó a "6". Las marcas son "w", "won" y "winner". Los puntos del ganador tienen que ser más que los del perdedor, o llevar marca, a menos que el torneo permita empates, en cuyo caso unos puntos igualados sin marca se guardan como empate.

Si no se pueden leer los jugadores, el diálogo lo dice sobre los campos, con «No se han podido leer los jugadores. Cierra esta ventana y ábrela de nuevo.», en vez de ofrecer a nadie. Haz lo que dice.

Pulsa **Añadir partida**. La partida se añade, el diálogo dice cuál y los campos se vacían para la siguiente, porque los resultados llegan en tanda, leídos de un tablón al final de una sesión. Pulsa **Cancelar** cuando estén todos.

## Introducir un resultado en un test Advantage {#entering-an-advantage-score}

Un test se juega como Advantage cuando **Advantage Golf Croquet** está marcado en el diálogo que lo añade o lo cambia, en la pestaña **Tests**. Entonces cada jugador juega hasta un objetivo propio, así que **Añadir resultado** pide los aros que hizo cada jugador y el objetivo hasta el que jugaba, en lugar de unos puntos. Elegir a los jugadores, añadir la partida y cerrar el diálogo se hace como se explica arriba.

Cada jugador tiene su propia línea: **Ganador**, **Aros** y **Objetivo**, después "ganó a", después **Perdedor**, **Aros** y **Objetivo**. Hacen falta los cuatro números, y son enteros: no más aros que el objetivo, y un objetivo de al menos 1. Una partida detenida por el tiempo se introduce igual, con los aros hechos cuando se paró el juego.

Nunca escribes un porcentaje. El sitio calcula el SF% de cada jugador, sus aros como porcentaje de su objetivo, redondeado al entero más cercano, y lo muestra con los aros y el objetivo al lado. 5 aros de un objetivo de 6 ganan a 5 de 8, y se muestran como "83% (5/6)" y "63% (5/8)". El ganador es el jugador con el SF% más alto, que no siempre es el que hizo más aros.

Cuando los dos jugadores tienen el mismo SF%, como 3 de 6 y 4 de 8, que son ambos el 50%, escribe una "w" minúscula detrás de los aros o del objetivo del ganador, como "3w", para decir quién ganó. Es la única marca que se admite aquí, y se rechaza cuando el ganador ya va por delante. Sin "w" la partida se rechaza, salvo en un test que permita empates, donde se guarda como empate.

**Editar** abre el diálogo con los aros y los objetivos tal como se escribieron.

## Partidos

Dos jugadores que se enfrentan juegan un partido al mejor de lo que diga el test. Las partidas entre ellos son las partidas de ese partido, y una partida entre dos jugadores cuyo partido ya está decidido se rechaza: uno de ellos ha ganado más partidas de las que el otro podría ganar todavía, o se han jugado todas las partidas del partido.

Un partido empieza cuando sus dos jugadores tienen una partida en uso. Un test no empieza más partidos de los que tiene previstos: una vez que han empezado tantos, una partida entre dos jugadores que no se han enfrentado se rechaza, mientras que otra partida de un partido ya empezado se acepta. Si el test va a tener más partidos, cámbialo en la pestaña Tests para que los prevea.

## Corregir un resultado {#correcting-a-score}

**Editar** abre el mismo diálogo sobre ese resultado, titulado Editar resultado, con sus jugadores elegidos y sus puntos tal como se escribieron. Sus jugadores pueden cambiarse igual que sus puntos, elegidos como al añadir. Pulsa **Guardar** para guardar la corrección y cerrar el diálogo. Una corrección mantiene el desenlace: una partida ganada sigue ganada, y una empatada sigue empatada. Una partida cuyo desenlace estaba mal se archiva y se introduce de nuevo.

## Poner en orden los resultados

Los resultados llegan en el orden en que se introducen, así que cada resultado en uso ofrece **Subir** y **Bajar**, que lo intercambian con el resultado contiguo, para que la lista pueda ponerse en el orden en que se jugaron las partidas.

## Archivar un resultado

**Archivar** aparta un resultado para que no cuente para nada. Se lista bajo **Resultados archivados**, tachado, y ofrece solo **Restaurar**. Ninguno de los dos pregunta antes, porque cada uno deshace el otro. Todos los resultados de un test pueden archivarse, porque un test no tiene rondas que dependan unas de otras.

Un resultado cuyo jugador se ha archivado después no se restaura hasta que lo esté el jugador, y la página lo dice.

Siguiente: [Notas](notes.md).
