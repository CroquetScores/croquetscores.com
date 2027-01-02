-- The people of each website, each once, with the name they are shown by and
-- that name as a search looks in it (`people_by_website.feature`), so that a
-- search for players reads a row to a person. It was worked out as each search
-- was made, from every tournament everybody the words might find had played in.
--
-- The name is the world ranking name as the tournament of the website that
-- started most recently wrote it, of those that have the person in use: not
-- archived, nor a player archived, nor a player of an archived team.
--
-- It is filled here from the read models it is made of, which is what making
-- the read models again gives, since left empty it would have every search
-- find nobody until they were.
--
-- The code before this one does not keep it, so a change that code makes, in
-- the seconds between migrating and restarting or after going back to it, is
-- not here. A later change to the same person puts it right,
-- but a name that code changed or anonymised has nobody left to change, and
-- goes on being found. So the read models are made again once this code is
-- running, and again whenever it has been gone back from and put up once more,
-- or the site is stopped while this is put up (deploying.md, sections 4 and 5).
--
-- It keeps no moment of when a row last changed, as the other read models do:
-- nothing of it is its own, and each row it is made from keeps one.
--
-- A read model, and nothing else: no event is read or changed, and no table the
-- import keeps is touched.

create table people_by_website (
    website     text not null,
    person      text not null,
    name        text not null,
    folded_name text not null,
    primary key (website, person)
);

insert into people_by_website (website, person, name, folded_name)
select distinct on (t.website, p.person)
       t.website, p.person, e.world_ranking_name, p.folded_name
  from search_by_website_players p
  join every_player e on e.player_id = p.player_id
  join tournaments t on t.tournament_id = e.tournament_id
  left join tournament_teams team on team.team_id = e.team_id
 where not t.archived and not e.archived and not coalesce(team.archived, false)
 order by t.website, p.person, t.starts desc, t.tournament_id desc, p.player_id desc;

-- Told how big it is, so that the first searches are not planned for as if it
-- were empty.
analyze people_by_website;
