-- What a player carries forward gains their net SF%, the percentage points they made less those
-- made against them, which an Advantage block or Swiss counts in place of hoops
-- (carry_forward.feature, competition_games.feature). Unlike the other counts it can be below 0.
--
-- A read model, made again from the events. Nothing is filled in here: a carry forward kept before
-- net SF% could be carried says nothing of it, which an empty column says. No rebuild is needed
-- after it: nothing of the site gives a net SF% yet, so no event kept holds one.
alter table competition_entries
  add column carry_net_sf integer;
