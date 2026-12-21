-- Finding the games changed in the last seven days, which the home page's recent results are made
-- from (recent_results.feature). It is asked each time a home page is opened, and without an index
-- on when a game changed it read every game there had been on the website to find the few of the
-- week, which on the live site took more than a second.
--
-- Partial, to the games in use, since an archived one counts for nothing there. The query says the
-- same condition, which is what lets the planner use it.
--
-- A read model, and nothing else: no event is changed, and no table the import keeps is touched.
-- An index is made again with its table's rows when the read models are made again, so a rebuild
-- comes out as it did. The table is locked against writes while the index is built, which is short
-- at the size it is, so it is made here. Should it grow so that it is not, make the index first by
-- hand, concurrently and outside a transaction, with the same name, and this finds it there, as
-- 0030 does.
create index if not exists competition_games_by_changed_at
    on competition_games (changed_at)
 where not archived;
