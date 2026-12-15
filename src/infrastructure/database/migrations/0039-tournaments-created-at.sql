-- When each tournament was created, kept by the tournaments read model, so that
-- the morning email of the tournaments added in the last day
-- (`tournaments_added_cli.feature`) asks the read model and not the events.
-- When it last changed cannot stand in for it, since that moves with every
-- change (issue 1349).
--
-- The value is the `occurredAt` of the tournament's creation, the first event of
-- its stream, and never later than the moment it is written, as no moment a read
-- model keeps is (0032-moments-not-after-now.sql): an imported creation says it
-- happened on the day its tournament starts. The rows kept before this are given
-- the same, so that making the read model again gives what this gives, but for
-- an imported creation still to come, which a rebuild gives the moment of the
-- rebuild.
--
-- A read model, and nothing else: no event is changed, and no table the import
-- keeps is touched.

alter table tournaments add column created_at timestamptz;

update tournaments t
   set created_at = least((e.data ->> 'occurredAt')::timestamptz, now())
  from events e
 where e.stream_id = t.tournament_id
   and e.name = 'tournament-created';

-- A row with no creation among the events is one a rebuild would be rid of, and
-- is given the moment it last changed meanwhile, which is never earlier than it.
update tournaments set created_at = changed_at where created_at is null;

alter table tournaments alter column created_at set not null;

-- The projection always says the moment. The default is for the site still
-- running the code before this one, which creates a tournament without it in
-- the seconds between migrating and restarting, and after going back to it
-- (deploying.md §2 and §5): it is then given the moment it is written, which is
-- when it was created, near enough.
alter table tournaments alter column created_at set default now();

create index tournaments_by_created_at on tournaments (created_at);
