-- How many events have been kept of each tournament and of each competition,
-- which is the version its stream is at, kept by the tournaments read model, so
-- that the fingerprints the export compares (`tournament_fingerprints.feature`)
-- are read from the tournaments and their competitions alone. They were read
-- from the events, which a query does not read (SETUP.md §7.4).
--
-- A version and not when each last changed, which is already held, since that
-- moves only forwards: an event that says it happened before the last, kept by
-- a slow transaction or at the same moment as another, would leave it as it
-- was, and the export would not copy the tournament again.
--
-- The rows kept before this are given it from the events already kept, which is
-- what making the read models again gives, and is what the fingerprints were
-- made of before, so that no tournament's fingerprint changes for this having
-- been deployed and the export copies nothing again for it.
--
-- An event kept by the code before this one, in the seconds between migrating and
-- restarting, or after going back to it (deploying.md §5), is not counted, and
-- until it is the export would not copy its tournament again. So this is put up
-- as a release that changes how a read model is made, with the read models made
-- again once the site has restarted (deploying.md §4), and again after going
-- forward from going back. Without that, such an event is counted by the next
-- event of its stream, since what is held is the version of the last event and
-- not a count added to, which for a tournament that is over may be never.
--
-- Everything here can be run again, which is how its scenarios run it
-- (`tournaments_by_website.feature`).
--
-- A read model, and nothing else: the events are read and none is changed, and
-- no table the import keeps is touched.

alter table tournaments add column if not exists version integer not null default 0;

alter table competitions add column if not exists version integer not null default 0;

-- Each stream's last version is read by its key, one stream at a time, rather
-- than by going through every event there is.
update tournaments t
   set version = coalesce((select max(e.version) from events e
                            where e.stream_id = t.tournament_id), 0);

update competitions c
   set version = coalesce((select max(e.version) from events e
                            where e.stream_id = c.competition_id), 0);
