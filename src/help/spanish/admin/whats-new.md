# Novedades para los gestores de torneo

## Publicado el 2026-12-31

### El torneo

- **Un botón pulsado dos veces hace la acción una sola vez.** Un doble clic en un botón como **Archivar** o **Subir** podía enviar el cambio dos veces, y el sitio decía entonces que no podía guardarse cuando ya se había guardado, o movía a un jugador dos puestos. Una segunda pulsación ahora se pasa por alto hasta que la primera termina y la lista se vuelve a leer. Si parece que un botón no hace nada, espera un momento y vuelve a pulsarlo. Si sigue sin hacer nada, como puede pasar si tu conexión se cortó a medias, vuelve a cargar la página.

- **No se te pregunta nada mientras se está haciendo otra cosa.** **Eliminar** y **Retirar**, en la pestaña **Jugadores** de una competición, y **Archivar**, en la del torneo, esperan a que termine el último cambio antes de preguntar si estás seguro, para que la respuesta sea sobre el jugador en el que pulsaste.

### Competiciones

- **Las rondas de un bloque se eligen por su nombre.** **Rondas** es ahora una elección entre **Liguilla simple**, **Liguilla doble** y **Liguilla triple**, donde antes había que escribir un número. Un bloque que ya tiene más de tres rondas las conserva, a menos que elijas una de estas.

- **Un jugador que no se puede añadir sigue elegido,** con el motivo debajo, para que veas de quién se trata. El siguiente jugador puede elegirse mientras el anterior todavía se está añadiendo, y ya no se pierde cuando vuelve la lista.

### Resultados

- **Aros y Objetivo se leen mejor** en el diálogo **Añadir resultado** de una competición Advantage, donde las dos palabras aparecían cortadas. Los campos son más anchos, aunque «Objetivo» todavía puede quedar algo corto. En un teléfono estrecho, el jugador tiene una línea propia encima.

- **La ayuda dice cómo se juega una competición como Advantage Golf Croquet,** en [Competiciones](../tournament-managers/standard-tournament/competitions.md), y [cómo se introducen sus resultados](../tournament-managers/standard-tournament/scores.md#entering-an-advantage-score).

### Tu cuenta

- **Pedir un modo de volver a entrar en tu cuenta necesita los scripts activados,** como el registro, ya que la página usa ahora Google reCAPTCHA para distinguir a una persona de un programa.

### Aplicaciones

- **Una aplicación puede hacer más de lo que haces aquí.** Con tu clave puede leer, editar y borrar notas de gestor, listar los anotadores, los equipos y sus jugadores, corregir jugadores, equipos y tests, cambiar una competición o convertirla en otro tipo, y decir lo que arrastra un jugador. La clave de un anotador sigue pudiendo hacer solo lo que se hace con los resultados. [Los puntos finales GET](../api/get-endpoints.md#managers-only) y [los puntos finales POST](../api/post-endpoints.md) dicen cómo.

- **Una aplicación puede listar [los torneos de los que te ocupas](../api/get-endpoints.md#my-tournaments),** para que elijas uno en lugar de escribir su dirección.

## Publicado el 2026-12-20

### Tu cuenta

- **Una contraseña nueva hace que tus claves de API dejen de funcionar.** Si fijas una desde el enlace que envía una contraseña olvidada, o la cambias en tu perfil, se revocan todas las claves de API de tu cuenta, así que una aplicación a la que diste una clave necesita una nueva. La página o el correo que sigue lo dice, y las claves siguen en tu lista, marcadas como revocadas.

- **La [declaración de privacidad](../privacy.md) dice quién ve tu nombre:** los demás gestores de tus torneos, los responsables del ranking mundial de su deporte y los administradores del sitio, y todos, en una crónica que escribas.

### Lo que ve el público

- **Los torneos de este año están a un toque de cualquier página,** con **Torneos** entre los enlaces, y en un teléfono en la barra fijada junto al icono de casa.

- **Una nota o una crónica con una línea que empieza con dos números de turno se muestra.** Una línea como "1. 1. Sam roquets Alex" impedía que se mostrara la nota entera. Ahora se muestra tal como se escribió.

- **La [declaración de privacidad](../privacy.md) se dirige también a los jugadores,** y dice qué se guarda de ellos y quién lo ve, y cómo un jugador puede pedir que se quite su nombre.

### Aplicaciones

- **Una aplicación puede encontrar un torneo por su dirección y cambiar sus datos.** `GET .../tournaments/at/{year}/{sport}/{slug}` responde con el torneo de esa dirección, y [`PATCH .../tournaments/{id}`](../api/post-endpoints.md#change-tournament) cambia solo los campos enviados, así que un torneo creado con un nombre puede cambiar de nombre y conservar su dirección.

- **Una aplicación que trabaja con tu propia sesión puede preguntar qué puedes hacer** en un torneo, y sus lecturas cuentan en tu cuenta en lugar de repartirse con todos los de su dirección.

- **Las partidas de una competición dicen a un gestor o anotador si sus jugadores pueden cambiarse,** como `playersChangeable`, para que una aplicación sepa de antemano si se rechazará una corrección.

## Publicado el 2026-12-18

### El torneo

- **Los jugadores y las competiciones se pueden arrastrar para ponerlos en orden.** En las pestañas **Jugadores** y **Competiciones** del torneo, y en la pestaña **Jugadores** de una competición, un asa al inicio de cada fila la arrastra con el ratón o con el dedo a otro puesto, en un solo movimiento, en lugar de pulsar **Subir** o **Bajar** por cada puesto. Soltarla donde empezó, o pulsar Escape, no mueve nada. El asa aparece donde están **Subir** y **Bajar**, y estos siguen ahí para el teclado.

### Jugadores

- **Cada jugador del ranking mundial que se ofrece dice de qué país es,** para que dos jugadores con el mismo nombre se distingan, y dos jugadores de croquet golf con el mismo nombre se ofrecen como dos.

- **Un nombre del ranking mundial sigue a un nombre cambiado por el de otro jugador.** Cuando cambias el nombre de un jugador por uno que no comparte ninguna palabra con el que tenía, sin importar mayúsculas ni acentos, el nombre del ranking mundial lo sigue, como ya seguía la corrección de un nombre que los rankings no conocen. Vuelve atrás una vez que el nombre vuelve a ser una corrección, y un nombre del ranking mundial que hayas escrito tú nunca se cambia.

- **Un nombre del ranking mundial elegido de las ofertas queda ligado a ese jugador del ranking mundial,** de modo que cuando los rankings mundiales lo renombran, todos los jugadores ligados a él se renombran con él. La pestaña **Rankings** enumera cada cambio de nombre que hizo el sitio, con los nombres antes y después y el día, para que un gestor que encuentre un nombre del ranking mundial cambiado vea por qué.

### Competiciones

- **La pestaña Rankings empieza diciendo qué competiciones deja fuera el archivo de rankings, y por qué:** las que se juegan con hándicap, las que permiten resultados empatados, las Advantage Golf Croquet, o las que no están marcadas para contar en el ranking mundial. Cuando no se deja ninguna fuera, dice "Se incluyen todas las competiciones." Un responsable del ranking mundial, al que no se le muestra la pestaña **Competiciones**, ahora puede distinguir un error de una decisión.

- **La cuadrícula de un bloque muestra lo que cada jugador trasladó,** en un grupo de columnas con el título **Trasladado** entre las columnas de los jugadores y los totales, siempre que alguien del bloque traslade algo. Un recuento trasladado como 0 se muestra como 0, y uno que nunca se trasladó queda en blanco. En un bloque de partidas sueltas donde un jugador traslada victorias de partido distintas de sus victorias de partida, la cuadrícula muestra **Partidos**, **Victorias** y **Aros netos**.

- **Una competición Advantage traslada el SF% neto, y no los aros.** Un aro trasladado no es un punto porcentual, así que ya no cuenta para el SF% neto de un bloque Advantage ni de un suizo. El cuadro de **Trasladado** de una competición Advantage pide el SF% neto en lugar de los aros, que puede ser inferior a 0, y la cuadrícula de un bloque Advantage lo muestra bajo **SF% neto**. Guardar el cuadro conserva los recuentos que no pide.

### Lo que ve el público

- **El nombre de un torneo se desplaza con la página,** en una franja bajo la barra verde fijada, así que un nombre largo ya no ocupa dos o tres líneas de cada pantalla.

- **En un teléfono, el icono de casa que lleva a la lista de torneos está junto al botón del menú,** en la barra fijada.

- **Los lectores pueden quitar un torneo de Tus torneos recientes,** con la cruz al final de su fila.

- **Las regiones de España son sus comunidades autónomas,** donde antes eran sus provincias. Un torneo celebrado en una provincia está en la comunidad de esa provincia.

### Aplicaciones

- **Se pueden leer los jugadores y los byes de una competición, y colocarlos en un puesto.** `GET .../competitions/{competition}/players` los enumera en el orden de la competición, cada uno con su puesto contado desde 1. Un jugador o un bye puede introducirse en un puesto, y pasarse directamente a otro con `move?place=n`, de modo que una aplicación que hace su propio cuadro de eliminatoria pueda poner los byes donde los tiene el cuadro. Los jugadores y las competiciones de un torneo pueden moverse a un puesto de la misma manera.

- **Los jugadores de un torneo se leen en el orden del torneo,** cada uno con `position`, y la clasificación de un bloque dice en qué fila de su cuadrícula está cada jugador, como `displayOrder`.

## Publicado el 2026-12-14

- **El sitio se ha convertido de TypeScript a Rust, para un mejor rendimiento.**

### Competiciones

- **El tipo de una competición se puede cambiar hasta que se guarde una partida en ella.** **Editar** pregunta ahora el tipo, así que un grupo, una eliminatoria o un suizo se puede convertir en cualquiera de los otros, con su nueva forma, en lugar de archivarlo y añadirlo de nuevo. En cuanto se guarda una partida en ella, el cambio se rechaza. No se ofrece el tipo de una eliminatoria de perdedores.

- **Se pregunta por un walkover se escriba como se escriba.** "wo", "walkover", "walk over" y "walk-over" en un resultado abren ahora el diálogo que pregunta si retirar al rival, como hacía "w/o". Son las palabras inglesas que busca el sitio. Las palabras que solo contienen esas letras, como "two" o "won", no lo hacen.

- **La pestaña Resultados muestra el lápiz de Editar y la papelera de Archivar en un teléfono.** Los botones se dibujaban como cajas vacías.

### Lo que ve el público

- **El nombre de un jugador y lo que se sabe de él se mantienen enteros cada uno.** Su hándicap, lo que representa y su bandera nunca se parten entre líneas. En un teléfono van en una fila bajo el nombre; en cualquier pantalla más ancha van a su lado donde hay sitio. Un jugador que se ha retirado lo tiene todo tachado.

- **Cuando los dos jugadores de un partido de eliminatoria se retiraron, la página pública hace pasar al que se retiró más tarde,** como hace la competición.

- **Los lectores pueden escribir al administrador desde el pie de página,** con el nombre de la línea de derechos de autor, para una pregunta que no sea un error.

## Publicado el 2026-11-25

### El torneo

- **Se pregunta antes de guardar un torneo con nombre de prueba.** Al crear un torneo con la palabra entera "test", "testing", "trial", "fake" o "dummy" en su nombre, se abre primero un cuadro que dice que el torneo se guardará y se mostrará a todos, y que enlaza con el sitio de pruebas, que es donde va una prueba. **Guardar este torneo** lo crea, y **Cancelar** deja el formulario como lo escribió. No se pregunta en un sitio de pruebas ni cuando se cambia un torneo.

### Competiciones

- **Un walkover escrito como resultado pregunta si se retira al rival.** Al pulsar **Añadir partida** en un resultado con "w/o", se abre un cuadro que nombra al perdedor: **Retirar al rival**, **Añadir resultado** o **Cancelar**. Retirar al rival no añade ninguna partida y vacía el cuadro del resultado para el siguiente. Un jugador retirado ya no juega, y las partidas que no ha jugado se deciden sin él, lo que cuenta mejor que una partida que nunca se jugó. Solo se pregunta por un resultado nuevo, y no en una competición de prueba ni Advantage.

### Aplicaciones

- **La API es ahora `v1`.** Las direcciones de una aplicación están en `/api/v1`, donde estaban en `/api/v0`. Una aplicación que aún llame a `/api/v0` es enviada a la nueva dirección por una redirección y sigue funcionando, pero debe cambiarse, ya que la redirección puede retirarse.

## Publicado el 2026-11-24

### Competiciones

- **El resumen de un bloque dice también las partidas netas.** Donde los encuentros de un bloque son al mejor de más de una partida, el resumen dice victorias, derrotas, partidas netas y aros netos, ya que las partidas netas desempatan antes que los aros. El resumen ya no dice cómo se clasifican sus jugadores.

- **La ficha de una competición en la barra de secciones es tan ancha como su nombre.** Un nombre corto ya no tiene una ficha tan ancha como la de uno largo.

### Aplicaciones

- **Una clave ahora puede cambiar cosas.** Una clave hecha para leer y escribir puede hacer en un torneo lo que puede hacer la cuenta para la que se hizo: la clave de un gestor todo, y la de un anotador lo que se hace con los resultados y nada más. Haz una en **Claves de API** de tu cuenta, limítala a un torneo si quieres y revócala cuando quieras. **Los puntos finales POST de la API**, en la ayuda, dicen qué puede enviar una aplicación. Aún se están asentando, y algunos se quitarán. Guarda una clave tan en secreto como una contraseña.

## Publicado el 2026-11-22

### El torneo

- **Se pueden elegir las regiones de croquet de Nueva Zelanda.** Central Districts, Counties Manukau, Marlborough Nelson West Coast, South Canterbury y las demás regiones en que se dividen los torneos nacionales de Nueva Zelanda están listadas como la región de un torneo, junto a las provincias.

- **El correo sobre un estatus nacional o internacional que se ha retirado lo dice.** Cuando el administrador quita el estatus a un torneo, el correo a sus gestores ahora dice que se ha retirado, y te pide que digas por qué no estás de acuerdo, si no lo estás. Pone el Australian Open como ejemplo de un evento nacional y el WCF Association Croquet Singles como uno internacional.

### Jugadores

- **Un nombre del ranking mundial que el ranking mundial no conoce sigue a un nombre corregido.** Corregir un nombre dejaba el **Nombre del jugador en el ranking mundial** como estaba, así que un jugador añadido como "aaa" y corregido a "Tim Murphy" seguía siendo conocido por el ranking como "aaa". Donde el ranking no conoce el nombre con que se abrió al jugador, ahora pasa a ser el nombre corregido mientras lo escribes, hasta que escribas tú mismo en el nombre del ranking mundial. Uno que el ranking conoce, que muestra la marca de verificación a su lado, se conserva.

- **Un hándicap se muestra como el número que es.** La lista de jugadores muestra "4" para un hándicap que escribiste como "4.0" y "4" para "+4". Un hándicap con fracción, como "-1.5", se muestra tal cual. Aún puedes escribirlo con signo o con punto.

### Aplicaciones

- **Una aplicación puede leer tus torneos desde la API del sitio.** El sitio tiene una API pública (consulta **Ayuda para desarrolladores de aplicaciones**), que por ahora solo lee. Puedes crear una clave en **Claves de API** en tu cuenta para dar a una aplicación un límite propio: se puede crear solo para leer, o para leer y escribir, se puede limitar a un torneo y puedes revocarla en cualquier momento. Mantén una clave tan secreta como una contraseña.

### Lo que ve el público

- **Los próximos torneos de la página de inicio incluyen un torneo que empezó en los últimos dos días.** Un torneo se muestra desde sesenta días antes de empezar hasta el día en que termina, pero uno que empezó hace más de dos días se deja fuera. Así, en los días en que se juega se puede encontrar antes de que nadie haya anotado una partida en él, y pasados los dos primeros días aparece en los resultados recientes cuando se añade una partida.

- **Una eliminatoria dice a cuántas partidas son los partidos de cada ronda.** Encima de cada ronda en el cuadro de una eliminatoria, y debajo del nombre de cada ronda en su resumen, ahora aparece "Al mejor de 3", o lo que hayas elegido para esa ronda, para que nadie tenga que contar las casillas de resultado para saberlo. Consulta [Lo que ve el público](../tournament-managers/standard-tournament/what-the-public-sees.md).

## Publicado el 2026-11-15

### El torneo

- **Las dos casillas de evento nacional e internacional van en un recuadro bajo "Opcional".** En la página que crea o cambia un torneo, **Evento de nivel nacional** y **Evento de nivel internacional** eran lo único que se preguntaba bajo el subtítulo, y algunas personas las tomaron por una elección que había que hacer. Un torneo no tiene por qué ser ninguna de las dos, y el recuadro ahora lo dice. La palabra se ha añadido en todos los idiomas del sitio, y las traducciones que no son al inglés necesitan la mirada de un hablante nativo.

- **Un torneo hecho solo como prueba puede archivarlo el administrador, que te avisa.** Quien está aprendiendo el sitio a veces crea en el sitio de verdad un torneo que siempre fue solo una prueba. El administrador ahora puede archivarlo y enviar un correo electrónico a sus gestores, nombrando un sitio de prueba donde practicar. No se borra nada, así que un torneo archivado puede restaurarse. Los gestores que han olvidado su cuenta y los anotadores no reciben correo electrónico.

### Jugadores

- **Una pareja de dobles puede escribirse con una barra, con un signo más o con la palabra inglesa "and", y no solo con "&".** "Sam Someone / Alex Another" es la misma pareja que "Sam Someone & Alex Another". La palabra "and" solo cuenta cuando está sola, así que un nombre como "Sam Anderson" no se toma por una pareja. Donde una pareja juega en un suizo o en un grupo, se dice "T. Murphy & A. Sharpe" en un resultado del suizo y "TM&AS" en lo alto de la tabla de un grupo.

## Publicado el 2026-11-11

### El torneo

- **El nombre de un torneo sugiere los nombres que el sitio ya tiene.** Un torneo suele formar parte de una serie que se juega cada año con casi el mismo nombre. Por eso, mientras escribes en **Nombre** en la página que crea o cambia un torneo, se sugieren los nombres de los torneos del sitio. Se sugiere un nombre cuando tiene todas las palabras que has escrito, en cualquier orden y con mayúsculas o minúsculas, así que «CNSW Bronze» encuentra «CNSW AC Bronze Medal». Elige uno con un clic, o con las flechas y Enter, y cámbialo como quieras. Escape cierra las sugerencias. Un nombre se sugiere una sola vez, por muchos torneos que lo tengan, y a un torneo que estás cambiando no se le ofrece su propio nombre.

### Competiciones

- **Una competición se abre en su pestaña Resultados cuando ya se ha introducido una partida.** Volver a una competición para introducir más resultados ya no obliga a pulsar **Resultados** cada vez. Una competición sin ninguna partida en uso, incluida una cuya única partida está archivada, se sigue abriendo en **Jugadores**. A un anotador se le muestra solo **Resultados**, como antes.

- **Al archivar una competición o un Test, se le añade un número después del nombre, para que ese nombre se pueda volver a usar.** Una competición creada con el tipo equivocado hay que archivarla y añadirla de nuevo, y ahora la nueva puede llevar el nombre que tenía la antigua. Al archivar "Block A", pasa a llamarse "Block A (1)", con el primer número con el que no termina el nombre de ninguna otra competición. Su dirección no cambia, y una competición que se restaura conserva el nuevo nombre. Un Test archivado se numera del mismo modo, y se deja como estaba cuando se cambia el nombre corto de un equipo. Consulta [Competiciones](../tournament-managers/standard-tournament/competitions.md).

## Publicado el 2026-11-10

Estos son los cambios principales para quienes organizan torneos. La [ayuda para los gestores de torneo](../tournament-managers/index.md) tiene todos los detalles.

### Jugadores

- **Los jugadores se introducen una sola vez, en el torneo.** Antes, los jugadores se añadían dentro de cada competición. Ahora la pestaña **Jugadores** del torneo es donde los añades, corriges, ordenas y archivas, y un jugador corregido ahí queda corregido en todas las competiciones en las que está y en todas las páginas públicas. Consulta [Jugadores](../tournament-managers/standard-tournament/players.md).

- **Se pueden añadir muchos jugadores a la vez.** En la pestaña **Jugadores**, pulsa **Añadir jugadores**, junto a **Añadir jugador**, y pega una lista con una línea por jugador. Se añaden todos los jugadores de la lista. La primera fila de la lista nombra los campos.

- **Se puede formar una pareja de dobles con dos jugadores ya introducidos.** En la pestaña **Jugadores**, pulsa **Añadir pareja**, elige el primer y el segundo jugador, y pulsa **Añadir pareja** de nuevo. La pareja se llama "Sam Someone & Alex Another", o "Peter & Rosie Landrebe" cuando los dos tienen el mismo apellido. El cuadro de diálogo se queda abierto para que puedas formar la pareja siguiente. Consulta [Jugadores](../tournament-managers/standard-tournament/players.md#adding-a-pair).

- **Un jugador puede tener hándicap**, como 4, +4 o -1.5. Se muestra después del nombre del jugador, junto con lo que representa si hay algo, como en Tim Murphy (4, Australia).

- **Se sugiere lo que representa un jugador.** Mientras lo escribes, se sugieren los clubes y países a los que han representado los jugadores añadidos, en cualquier torneo y en cualquier deporte. Escribe dos letras para empezar.

### Competiciones

- **Un solo botón añade una competición.** En lugar de los botones separados de nuevo grupo, nuevo suizo y nueva eliminatoria, pulsa **Añadir competición**. El cuadro de diálogo pide el nombre y el tipo (un grupo, una eliminatoria o un suizo), y luego lo que ese tipo necesita: al mejor de cuántas partidas es cada partido y, en una eliminatoria, las plazas de su cuadro. Se queda abierto para que puedas añadir varias a la vez. El tipo de una competición no se puede cambiar después: archívala y añádela de nuevo. Consulta [Competiciones](../tournament-managers/standard-tournament/competitions.md).

- **Una eliminatoria puede recibir a los perdedores de una ronda de otra eliminatoria.** En el cuadro de diálogo de una eliminatoria, pulsa **Añadir eliminatoria de perdedores**, ponle nombre y elige la ronda cuyos perdedores siguen jugando en ella. Sus jugadores se colocan allí a medida que se decide cada partido, así que no tienes que introducirlos a mano.

- **Se puede indicar a un grupo cómo se desempata a los jugadores igualados en partidos ganados.** En el cuadro de diálogo de un grupo, elige sus **Desempates**: partidas netas, luego aros netos, luego quién ganó a quién; quién ganó a quién solamente; u otro, que es ningún método conocido, de modo que los jugadores siguen igualados y comparten puesto. Un grupo nuevo empieza con partidas netas, luego aros netos, luego quién ganó a quién.

- **Una competición puede indicar el máximo de aros al que se juegan sus partidas.** En el cuadro de diálogo de una competición, **Máximo de aros** admite un número entero de al menos 1. Déjalo vacío si no hay máximo, y la competición tendrá el habitual de su deporte: 26, o 13 en croquet golf.

### Jugadores en una competición

- **Los jugadores se incluyen en una competición desde una lista.** En la página de una competición, elige un jugador del torneo en el menú desplegable y pulsa **Añadir jugador**. El menú ofrece solo los jugadores que aún no están en la competición. En una eliminatoria ofrece también **Bye** para las plazas que sobran. Consulta [Inscribir jugadores en una competición](../tournament-managers/standard-tournament/entering-players-in-a-competition.md).

- **Se pueden añadir varios jugadores a una competición a la vez.** En la pestaña **Jugadores** de una competición, pulsa **Añadir varios**, junto a **Añadir jugador**, marca los jugadores que quieras, o la casilla situada sobre la lista para marcarlos todos, y pulsa **Añadir seleccionados**. Se colocan en el orden del torneo. Si alguno no se puede añadir, un segundo cuadro de diálogo dice cuáles y por qué, y pregunta si se añaden los demás. Consulta [Inscribir jugadores en una competición](../tournament-managers/standard-tournament/entering-players-in-a-competition.md#adding-several).

### El torneo

- **Un torneo nuevo empieza en el mes actual.** Su inicio es el primer día de este mes y su fin es el mismo día, y el fin sigue al inicio hasta que elijas uno propio.

- **El país, el estado o la provincia y el deporte se eligen de listas.** Un torneo necesita un país y un deporte. Si eliges otro país, se borra el estado o la provincia. La bandera de un jugador o de un equipo se elige de una lista, con los países más frecuentes primero.

- **La barra de secciones se mantiene al día con las competiciones.** Después de añadir, cambiar, mover, archivar o restaurar una competición o un Test, la barra de la página del torneo ofrece lo que el torneo tiene ahora, sin volver a abrir la página.

- **Un icono de ayuda en más páginas de administración.** El signo de interrogación redondo está en las páginas que crean y cambian un torneo, en la fila de pestañas de un torneo y de una competición, y junto a la lista de torneos. Cada uno lleva a la ayuda de lo que estás viendo, en otra pestaña para que la página se conserve.

### Notas

- **Notas de los gestores: úsalas en lugar de una crónica para decir a los jugadores lo que necesitan saber.** El formato, un cambio en el orden de juego, la hora de la comida. Una nota se escribe en la pestaña **Notas** del torneo, con un título y una descripción en Markdown, y puedes verla en vista previa antes de añadirla. Los jugadores encuentran las notas en la página pública Notas del torneo. Una nota que no han leído se marca con un asterisco, y también la sección Notas en todas las páginas del torneo, hasta que la abran. Una nota que edites se marca de nuevo para todos los que ya la habían leído. Consulta [Notas](../tournament-managers/standard-tournament/notes.md).

- **Lo que antes eran las notas de un torneo ahora es su Subtítulo.** Lo que escribiste ahí se conserva como subtítulo del torneo, y se sigue mostrando bajo el nombre del torneo en todas las páginas públicas. Se escribe en Markdown y puede tener hasta 2000 caracteres. Sirve para lo que los lectores deben saber en cualquier página en la que estén. Usa una nota para las novedades que cambian a medida que avanza el torneo.

### Lo que ve el público

- **Un grupo muestra el puesto de cada jugador**, en una última columna con el encabezado #, con una línea debajo que dice cómo se desempató a los jugadores igualados en partidos ganados.

- **El Interstate Shield se clasifica por partidos netos.** Los equipos se clasifican por Tests, los partidos que ganaron menos los partidos que perdieron.
