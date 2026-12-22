-- When a player withdrew, as the number in its competition's stream of the
-- event that withdrew them, and nothing for a player who has not withdrawn.
-- A player who withdraws from a knockout keeps their place in its order, so
-- where they are in it says nothing of when they withdrew, and of two drawn
-- together who have both withdrawn the one who withdrew later goes through
-- (KnockoutPlay.ts). The knockout's page asked the order, and sent through
-- whoever was drawn second.
--
-- The number of the event rather than a count of the withdrawals, since it is
-- the same however many times the stream is projected.
--
-- A read model, made again from the events, and filled in here from them, so
-- that nothing waits on the read models being made again. A player withdrawn
-- now was withdrawn by the last withdrawal of theirs in the stream, since a
-- withdrawal reversed is followed by another before they are withdrawn again.
-- The events are only read.
alter table competition_entries add column withdrawal integer;

update competition_entries e
   set withdrawal = last.version
  from (select stream_id, data ->> 'playerId' as entry_id,
               max(version) as version
          from events
         where name = 'competition-player-withdrawn'
         group by stream_id, data ->> 'playerId') last
 where e.withdrawn
   and last.stream_id = e.competition_id
   and last.entry_id = e.entry_id;
