-- The accounts somebody has shown are theirs, and whether each has a password,
-- so that every page asks the read model what it needs to know of the reader
-- signed in and not the account's events (confirmed_accounts.feature). An
-- account's events include every time its owner signed in, so replaying them on
-- every request cost more the longer a reader had been coming back.
--
-- Only that there is a password is kept, and never its hash.
--
-- It is filled here from the events, which are only read, since left empty it
-- would take every administrator's pages from them until the read models were
-- next made again. Nothing it needs is sealed: a password's hash is there to be
-- seen, though what it is of is not. The rows are what making the read models
-- again gives.
--
-- An account confirmed, given its first password or forgotten by the code
-- before this one, in the seconds between migrating and restarting or after
-- going back to it (deploying.md), is not as its events say here until the read
-- models are made again.
create table confirmed_accounts (
    account_id   text        primary key,
    has_password boolean     not null,
    changed_at   timestamptz not null
);

-- The row changed when the account was confirmed, or when it was given its first
-- password where that was after.
insert into confirmed_accounts (account_id, has_password, changed_at)
select confirmed.stream_id,
       password.at is not null,
       least(coalesce(password.at, confirmed.at), now())
  from (select distinct on (stream_id) stream_id,
               (data ->> 'occurredAt')::timestamptz as at
          from events
         where name in ('account-brought-over', 'account-email-address-confirmed')
         order by stream_id, version) confirmed
  left join (select distinct on (stream_id) stream_id,
                    (data ->> 'occurredAt')::timestamptz as at
               from events
              where name in ('account-brought-over', 'account-email-address-confirmed',
                             'account-password-set')
                and data ->> 'passwordHash' is not null
              order by stream_id, version) password
    on password.stream_id = confirmed.stream_id
 where not exists (select 1 from events forgotten
                    where forgotten.stream_id = confirmed.stream_id
                      and forgotten.name = 'account-forgotten');
