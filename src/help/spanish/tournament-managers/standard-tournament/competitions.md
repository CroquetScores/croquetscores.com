# Competiciones

La pestaña **Competiciones** de la página de un torneo es donde sus competiciones se añaden, se ponen en orden y se apartan. Una competición es un grupo, una eliminatoria o un suizo. Cada una tiene página propia, donde se inscriben sus jugadores y se introducen sus resultados.

![La pestaña Competiciones, con competiciones de cada tipo y una archivada](images/competitions-tab.png)

## Añadir una competición {#adding-a-competition}

Pulsa **Añadir competición**, encima de la lista. Se abre un diálogo sobre la página, que pide el nombre de la competición, su tipo y la forma que tiene ese tipo.

**Nombre** es lo que buscan los jugadores en la página del torneo para encontrar sus partidas. Tiene entre 1 y 254 caracteres, y basta con una sola letra, porque un grupo suele llamarse por una. Dos competiciones de un mismo torneo no pueden tener el mismo nombre.

**Tipo** es grupo, eliminatoria o suizo. El diálogo empieza en grupo, que es lo que son la mayoría de las competiciones.

### Un grupo

Un grupo pregunta al mejor de cuántas partidas es cada partido, **Al mejor de**, en cuántas rondas se juega, **Rondas**, y cómo se desempata a sus jugadores con la misma proporción de partidos ganados, **Desempates**.

**Al mejor de** empieza en 1. Al mejor de 3 lo gana quien gane dos partidas. Puede ser un número par, porque en un grupo un jugador se clasifica por las partidas que gana, y un partido de dos partidas repartidas una a cada uno es un resultado como cualquier otro.

**Rondas** es cuántas veces se enfrenta cada pareja de jugadores del grupo, con un partido en cada ronda. Empieza en **Liguilla simple**, que es casi siempre lo que un grupo necesita: cada jugador juega una vez contra cada otro. Elige **Liguilla doble** o **Liguilla triple** solo para un grupo en el que se vuelven a enfrentar, dos o tres veces en total.

**Desempates** es cómo se desempata a los jugadores que han ganado la misma proporción de sus partidos. Hay tres maneras, y los grupos de un mismo torneo pueden usar maneras distintas, porque los reglamentos difieren. **Partidas netas, luego aros netos, luego quién ganó a quién** es como siempre se han clasificado los grupos y con la que empieza un grupo nuevo: los jugadores igualados en partidos ganados se desempatan por sus partidas netas, los que siguen igualados por sus aros netos, y los que aún siguen igualados por quién ganó a quién entre ellos. Cuando cada partido es una sola partida, las partidas netas se dejan fuera. En una competición marcada como **Advantage Golf Croquet** esta opción dice **Partidas netas, luego SF% neto, luego quién ganó a quién**, porque el SF% neto, los puntos porcentuales que ha hecho un jugador menos los que le han hecho, ocupa el lugar de los aros netos. **Quién ganó a quién** mira solo los partidos que los jugadores igualados jugaron entre sí. **Otro** es para reglamentos que el sitio no conoce, y no desempata a nadie. Los jugadores que no se pueden desempatar comparten un puesto, que se muestra como =2, y la página dice bajo el cuadro cómo se desempata a los jugadores igualados.

![El diálogo Añadir competición para un grupo](images/add-competition-block.png)

### Un suizo

Un suizo pregunta solo **Al mejor de** cuántas partidas es cada partido, que empieza en 1, igual que un grupo. Al mejor de 3 lo gana quien gane dos partidas. Puede ser un número par, porque en un suizo un jugador se clasifica por las partidas que gana, y un partido de dos partidas repartidas una a cada uno es un resultado como cualquier otro.

![El diálogo Añadir competición para un suizo](images/add-competition-swiss.png)

### Una eliminatoria

Una eliminatoria pregunta cuántas **Plazas** tiene su cuadro, y al mejor de cuántas partidas es cada ronda. Las plazas que se ofrecen son 2, 4, 8, 16, 32, 64 y 128, porque ningún otro número podría dividirse por la mitad ronda a ronda hasta una final, y el diálogo empieza en 8. Las plazas que quedan libres una vez inscritos los jugadores se rellenan con byes, que se añaden donde se añaden los jugadores.

Un cuadro tiene tantas rondas como hacen falta para reducir sus plazas a una, así que un cuadro de 8 plazas tiene tres rondas. El diálogo pregunta al mejor de cuántas es cada una, juntas bajo **Al mejor de (por ronda)**, en el orden en que se juegan. Las tres últimas se nombran como se habla de las rondas de un cuadro, **Cuartos**, **Semifinales** y **Final**, y las anteriores por su número, Ronda 1 la primera. Elegir más plazas añade rondas al principio del cuadro, y elegir menos las quita del principio, de modo que lo escrito para la final sigue siendo de la final. Cada ronda es al mejor de un número impar de partidas, porque un partido de eliminatoria tiene que tener ganador.

![El diálogo Añadir competición para una eliminatoria de 4 plazas](images/add-competition-knockout.png)

### Una eliminatoria de perdedores {#losers-knockout}

Una eliminatoria puede enviar a quienes pierden una ronda a una eliminatoria propia, una eliminatoria de perdedores. Debajo de **Al mejor de (por ronda)** de una eliminatoria, pulsa **Añadir eliminatoria de perdedores**. Un cuadro de diálogo pide **Perdedores de**, la ronda cuyos perdedores siguen jugando, entre todas las rondas menos la final, y **Nombre de la eliminatoria de perdedores**. Pulsa **Añadir** para ponerla en la lista bajo el botón, donde **Quitar** la quita. Se añade junto con la eliminatoria cuando esta se añade, y si una de las dos se rechaza, no se añade ninguna.

Una eliminatoria de perdedores tiene una plaza para cada partido de esa ronda, y cada una de sus rondas es al mejor de 1, algo que **Editar** puede cambiar. Sus jugadores se colocan a medida que se deciden los partidos de esa ronda, en el orden del sorteo, así que su pestaña **Jugadores** solo los muestra. Si se corrige o se aparta una partida, el perdedor se mueve o se quita de nuevo, salvo que ya haya jugado.

La página de una eliminatoria tiene una tercera pestaña, **Perdedores**, después de Jugadores y Resultados, que lista las eliminatorias que toman a sus perdedores, cada una con enlace a su página. **Añadir eliminatoria de perdedores** también está ahí, y pide las mismas dos cosas; aquí la eliminatoria de perdedores se añade al instante. Solo una eliminatoria tiene la pestaña, y a un anotador no se le ofrece.

En una eliminatoria ya añadida, **Editar** muestra el mismo botón y la eliminatoria de perdedores se añade al instante, como desde la pestaña Perdedores. Una eliminatoria cuyos perdedores toma otra en uso no se puede archivar ni cambiar sus plazas: archiva primero la eliminatoria de perdedores.

### Cómo se juega y se cuenta

Bajo su forma, todos los tipos preguntan cómo se juega y cómo se cuenta la competición.

**Advantage Golf Croquet.** Se pregunta solo en Croquet golf, cuando el sitio lo ofrece. Márcalo para una competición en la que cada jugador juega hasta un objetivo propio, de modo que cada resultado se introduce como aros y un objetivo y se cuenta como porcentaje: consulta [Introducir un resultado en una competición Advantage](scores.md#entering-an-advantage-score). Una competición Advantage no se juega además con hándicap ni cuenta para el ranking internacional, así que al marcar esto desaparecen esas dos preguntas, y al marcar **Se juega con hándicap** desaparece esta. En cuanto se guarda una partida en la competición, incluidas las archivadas y las de retirada, ya no se puede cambiar a Advantage ni desde él.

**Se juega con hándicap.** Márcalo para una competición que se juega con hándicap.

**Permite resultados con empate.** Márcalo cuando una partida pueda acabar sin que ninguno de los dos jugadores gane. La mayoría de las competiciones no lo permiten. Si está marcado, un resultado introducido con los puntos igualados y sin marca se guarda como empate; si no, una partida con los puntos igualados tiene que decir quién la ganó con una marca detrás de la puntuación del ganador, como "6w". El partido de una eliminatoria siempre tiene ganador, así que una partida empatada no lo decide.

**Cuenta para el ranking internacional.** Se pregunta solo cuando puede contar: una competición de Croquet de asociación o de Croquet golf que no se juega como Advantage ni con hándicap y no permite empates. Empieza marcado, así que desmárcalo para una competición que no deba contar.

**Máximo de aros.** Los aros máximos a los que se juega una partida de la competición, un número entero de al menos 1. Empieza en lo habitual para el deporte, 26, o 13 en Croquet golf, así que cámbialo para una competición que se juega más corta, como un grupo de partidas a 14 aros. Vacíalo para una competición cuyas partidas no se juegan a un número de aros. Una competición que se juega a un número distinto del habitual lo dice en su página pública, como «Se juega a 14 aros». Una competición Advantage no lo dice, porque cada jugador tiene un objetivo propio.

### Añadir varias de una vez

Pulsa **Añadir**. La competición se añade, el diálogo lo dice y el nombre se vacía para la siguiente, dejando el tipo y su forma como estaban: las competiciones que se añaden juntas suelen parecerse, así que "Block B" después de "Block A" es solo su nombre. Pulsa **Cancelar** para cerrar el diálogo cuando estén todas.

## Cambiar una competición {#changing-a-competition}

**Editar** abre el mismo diálogo sobre la competición, titulado Editar competición, con su nombre, su forma y cómo se juega y se cuenta tal como están. También se pregunta su tipo, empezando por el suyo: un grupo, una eliminatoria o un suizo se puede convertir en cualquiera de los otros eligiéndolo y dando la nueva forma, como al añadirla, hasta que se guarde una partida en ella, incluidas las archivadas y las de retirada. Después, el cambio se rechaza. Una eliminatoria de perdedores toma sus jugadores y sus puestos de otra eliminatoria, así que no se pregunta su tipo, y una eliminatoria cuyos perdedores toma otra conserva su tipo, aunque la eliminatoria de perdedores se archive, porque podría restaurarse. Pulsa **Guardar** para guardar el cambio y cerrar el diálogo.

Una eliminatoria que tiene una partida tiene a sus jugadores colocados en su cuadro, y un cambio de sus plazas los movería, así que se rechaza una vez introducida una partida. El al mejor de cada ronda sí puede cambiarse.

## Orden

Las competiciones se listan en el orden del torneo, que es el orden en que aparecen en las páginas públicas y en la barra verde oscuro. **Subir** y **Bajar** mueven una competición un puesto. Para mover una competición varios puestos a la vez, arrástrala por el asa al principio de su fila, ⠿, con el ratón o con el dedo, y suéltala donde debe ir. Soltarla donde empezó, o pulsar Escape, no mueve nada. Una competición archivada no se puede arrastrar, y una competición soltada entre las archivadas queda última de las que están en uso.

## Ir a una competición

El nombre de una competición, o **Ver**, abre su página, donde se inscriben sus jugadores y se introducen sus resultados. La barra verde oscuro bajo la cabecera también lleva allí, desde cualquier página del torneo.

## Archivar una competición

**Archivar** aparta una competición, tenga partidas o no, que se guardan con ella y vuelven cuando se restaura. Una competición archivada se lista bajo **Competiciones archivadas**, tachada, ofrece solo **Restaurar** y no está en las páginas públicas. Archivar no pregunta antes, porque restaurar lo deshace.

Siguiente: [Inscribir jugadores en una competición](entering-players-in-a-competition.md).
