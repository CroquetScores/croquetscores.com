-- Finding the tournaments with a player tied to a world ranking player (0041), which a rename the
-- rankings make is followed into (import_world_ranking_players.feature). It is asked for each
-- player a list renames, while the list is being kept and its transaction is held open, and
-- without an index every such question read every player of every tournament and team.
--
-- Partial, to the players tied to somebody, since most are not: nobody added before players were
-- tied is, nor is anybody whose world ranking name was typed rather than chosen. So it holds a row
-- for each player that can be asked for and none for the rest, and a player added or changed tied
-- to nobody costs it nothing. The query need not repeat the condition, as 0030's does: it asks
-- for a tie equal to the one renamed, which nothing that is null ever is, and the planner knows
-- as much from the equality alone.
--
-- A team's players are found through their team, which is its table's primary key, so the team
-- players' index is the only one that join needs.
--
-- A read model, and nothing else: no event is changed, and no table the import keeps is touched.
-- An index is made again with its table's rows when the read models are made again, so a rebuild
-- comes out as it did. Both tables are small beside the events, so the moment either is locked
-- against writes while its index is built is short, and it is made here rather than concurrently
-- by hand. Should either grow so that it is not, make the index first by hand, outside a
-- transaction, with the same name, and this finds it there, as 0030 does.
create index if not exists tournament_players_by_world_ranking_player
    on tournament_players (world_ranking_player_id)
 where world_ranking_player_id is not null;

create index if not exists tournament_team_players_by_world_ranking_player
    on tournament_team_players (world_ranking_player_id)
 where world_ranking_player_id is not null;
