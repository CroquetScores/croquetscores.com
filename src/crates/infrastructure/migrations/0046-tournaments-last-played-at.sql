-- When each tournament was last played, kept by the tournaments read model, so
-- that the home page's recent results (`recent_results.feature`) are found from
-- the tournaments alone. They were found by joining every tournament to its
-- competitions and their games, each time a home page was opened.
--
-- It is when a game in use, in a competition in use, last changed, and nothing
-- where there is no such game. When the tournament last changed cannot stand in
-- for it, since that moves with every change and never moves back, and archiving
-- the last game moves this back to the one before it.
--
-- The rows kept before this are given it from the games already held, which is
-- what making the read models again gives. A game kept by the code before this
-- one, in the seconds between migrating and restarting or after going back to it
-- (deploying.md), is not counted until the next game of its tournament is, or
-- until the read models are made again.
--
-- Everything here can be run again, which is how its scenarios run it
-- (`tournaments_by_website.feature`).
--
-- A read model, and nothing else: no event is changed, and no table the import
-- keeps is touched.

alter table tournaments add column if not exists last_played_at timestamptz;

update tournaments t
   set last_played_at = (select max(g.changed_at)
                           from competitions c
                           join competition_games g
                             on g.competition_id = c.competition_id and not g.archived
                          where c.tournament_id = t.tournament_id and not c.archived);

create index if not exists tournaments_by_last_played_at
    on tournaments (website, last_played_at)
 where not archived;

-- Made by 0045 for the query this replaces, and of no use to any other.
drop index if exists competition_games_by_changed_at;
