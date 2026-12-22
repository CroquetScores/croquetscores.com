-- A tournament's players, and its teams' players, are kept with the world ranking player they are
-- tied to (tournament_contents.feature): the site's id for the one their world ranking name was
-- chosen as, as the events of the tournament say it. It is the player the rankings know them as
-- whatever the rankings later call them, which a name alone cannot say, since two golf croquet
-- players may share one. `ac_world_ranking_id` and `gc_world_ranking_id` (0036) are kept beside
-- it as they are, looked for by the name.
--
-- A read model, made again from the events. Nothing is filled in here: every event kept before
-- players were tied ties them to nobody, which an empty column says. The build that is running
-- goes on running against it until the site is restarted (deploying.md), and ties nobody, which an
-- empty column holds too.
alter table tournament_players
  add column world_ranking_player_id text;

alter table tournament_team_players
  add column world_ranking_player_id text;
