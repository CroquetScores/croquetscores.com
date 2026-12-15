-- Spain's regions were its provinces, and are its autonomous communities now (issue 1511,
-- countries.feature). Every province is wholly in one community, and a province's code is
-- kept as a code once given that finds its community, so the events that recorded a province
-- are left as they were and are read as its community. The projection holds each tournament
-- in the region it is part of now; this does the same for the tournaments held already, so
-- that a list narrowed to a community finds them as soon as the site is deployed, rather than
-- once somebody remembers to rebuild the read models.
--
-- A read model, and nothing else: no event is changed, and no table the import keeps is
-- touched. Only Spain's tournaments are moved, since other countries have regions whose codes
-- are codes Spain's provinces had, as Argentina's Salta is "sal" where Salamanca was. The
-- provinces whose community kept their code are not listed, since there is nothing to move.
-- The pairs are those of REGION_CODES_ONCE_GIVEN in the domain's country_regions.rs.
update tournaments t
   set region = moved.community
  from (values
       ('ac', 'gal'),
       ('ála', 'bc'),
       ('alb', 'clm'),
       ('ali', 'val'),
       ('alm', 'and'),
       ('ávi', 'cal'),
       ('bad', 'ext'),
       ('bar', 'cat'),
       ('bis', 'bc'),
       ('bur', 'cal'),
       ('các', 'ext'),
       ('cád', 'and'),
       ('cas', 'val'),
       ('cr', 'clm'),
       ('cór', 'and'),
       ('cue', 'clm'),
       ('gip', 'bc'),
       ('gir', 'cat'),
       ('gra', 'and'),
       ('gua', 'clm'),
       ('hue', 'and'),
       ('hue01', 'ara'),
       ('jaé', 'and'),
       ('lp', 'ci'),
       ('leó', 'cal'),
       ('lle', 'cat'),
       ('lug', 'gal'),
       ('mál', 'and'),
       ('our', 'gal'),
       ('pal', 'cal'),
       ('pon', 'gal'),
       ('sal', 'cal'),
       ('scdt', 'ci'),
       ('seg', 'cal'),
       ('sev', 'and'),
       ('sor', 'cal'),
       ('tar', 'cat'),
       ('ter', 'ara'),
       ('tol', 'clm'),
       ('val01', 'cal'),
       ('zam', 'cal'),
       ('zar', 'ara')
       ) as moved (province, community)
 where t.country = 'es'
   and t.region = moved.province;
