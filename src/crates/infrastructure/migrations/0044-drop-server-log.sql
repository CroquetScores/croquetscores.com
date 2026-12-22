-- The copy of the server's log kept for an administrator to read is no longer kept. The log is read
-- from the journal that keeps the site's standard output, in a namespace of the site's own
-- (journal_server_log.feature), which holds every line the copy held and those below Warn besides,
-- for as long as the journal keeps them. Nothing was only here: every line was written to the
-- standard output first.
--
-- Not an event and not a read model, so nothing is made again after it.
drop table server_log;
