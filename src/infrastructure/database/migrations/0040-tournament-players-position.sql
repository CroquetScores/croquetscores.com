-- A tournament's players are kept in the tournament's order (tournament_contents.feature), so that
-- an app is told them in the order a manager has put them in, which is the tournament's seeding.
-- `position` is the order as the tournament keeps it, whole numbers that start 10,000 apart, lowest
-- first, as a team's is; the place an app is told is counted from it when they are read.
--
-- A read model, made again from the events, and filled in here from them, so that nothing waits on
-- the read models being made again. Each player has the order the last of their events that put
-- them somewhere says: added, moved and archived each say it, and players spaced out are put
-- 10,000 apart in the order the event lists them. A player restored keeps the order they were
-- archived with, so that event says nothing of it. The events are only read.
--
-- Every player was added by an event that said their order, so none is left without one here,
-- and yet the column may be empty: the build that is running goes on running against it until the
-- site is restarted (deploying.md), and it adds a player with no order, which a column that may not
-- be empty would refuse. A player with none is listed after those with one. That build does not
-- follow a player moved, archived or spaced out either, so what is done in those seconds is put
-- right by making the read models again once the new build is running (deploying.md §4).
--
-- A whole number as large as an order can be, which is more than a team's `integer` holds: every
-- player archived, or moved past the last, raises the highest order by 10,000.
alter table tournament_players add column position bigint;

update tournament_players p
   set position = last.position
  from (select distinct on (stream_id, player_id) stream_id, player_id, position
          from (select stream_id, version, data ->> 'playerId' as player_id,
                       (data ->> 'order')::numeric as position
                  from events
                 where name in ('tournament-player-added', 'tournament-player-moved',
                                'tournament-player-archived')
                union all
                select e.stream_id, e.version, spaced.player_id, spaced.place * 10000
                  from events e
                 cross join lateral jsonb_array_elements_text(e.data -> 'playerIds')
                       with ordinality as spaced (player_id, place)
                 where e.name = 'tournament-players-spaced-out') put
         order by stream_id, player_id, version desc) last
 where last.stream_id = p.tournament_id
   and last.player_id = p.player_id;
