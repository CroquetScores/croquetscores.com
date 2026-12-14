# The world rankings' lists of events

The events the world rankings have ranked, each with the country it was played
in, as they were given on 24 October 2026. The site reads which countries each
names for the administrator's page of the tournaments played in countries the
lists do not name (`rust/crates/infrastructure/src/file_world_ranking_countries.rs`,
`file_world_ranking_countries.feature`, `countries.feature`). It reads them
here, where they were kept for the TypeScript site, and the path is written in
`rust/crates/web/src/server.rs`.

- `ac-world-ranking-events.csv`: Association Croquet. Column 4 the name, column
  5 the days it was played as text, column 10 the country, as a number into
  `ac-world-ranking-countries.csv`.
- `ac-world-ranking-countries.csv`: the number, the name, then the codes the
  world rankings use.
- `gc-world-ranking-events.csv`: Golf Croquet. Column 3 the name, column 4 the
  country's three letters, column 5 the day it started as Excel counts days
  from 1 January 1900.

To refresh them, replace the files with newer ones in the same columns. A row
that cannot be read stops the site starting and names its file and line.
