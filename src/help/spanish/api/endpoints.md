# Los puntos finales de la API

Cada dirección está bajo `/api/v1` en el sitio, y cada respuesta es JSON. Lo que vale para todas, como las claves, los límites, los errores y cómo preguntar con economía, está en la [ayuda para desarrolladores de aplicaciones](index.md).

Hay dos clases, y una página para cada una:

- Los [puntos finales GET](get-endpoints.md) leen: los torneos de un año, un torneo, una competición, su clasificación, sus partidas y sus jugadores, los deportes, formatos y países que puede tener un torneo, los jugadores del ranking mundial de Association Croquet y Golf Croquet y sus partidas, lo que puede hacer una clave, lo que cambió o se archivó, los torneos de los que se ocupa un solicitante, los nombres que sugiere un formulario, si se ofrece Advantage Golf Croquet y, para sus gestores, las notas, los anotadores y los equipos de un torneo.
- [Los puntos finales POST](post-endpoints.md) cambian algo: crear y corregir un torneo, sus competiciones, tests, jugadores, equipos, partidas y notas, lo que arrastra un jugador, y quién puede gestionarlo y anotar en él.
