Feature: Adding a block to a tournament

  A tournament is played as competitions, and a block is one kind: a group of
  players who each play the others, ranked by what they win. A block is added
  with an id of its own, given by whatever adds it, a competition name, and
  how many games each match in it is the best of. A block's best-of may be
  even, as a best-of may (`BestOf.feature`). It may also say how many rounds
  it is played in (`Rounds.feature`), each pair of its players meeting in as
  many matches as there are rounds, and a block always says.

  What the tournament holds of each competition is a reference to it
  (`CompetitionReference.feature`), and this says what the tournament gives
  the reference of a competition it adds. What is said here is said of every
  kind of competition, and adding a knockout (`addKnockout.feature`) or a
  Swiss (`addSwiss.feature`) says again only enough of it to show that it
  holds for them too.

  No two competitions in a tournament have the same id. No two have the same
  name either, since a player looking for their games could not tell them
  apart; a name is the same however it is capitalised, and an archived
  competition keeps the name it was renamed to when it was archived
  (`archiveCompetition.feature`), as an archived player keeps theirs, so the
  name it had is free to use again.

  A competition is found within its tournament by a slug made from its name,
  as "2026/ac/spring-open/competitions/block-a". Two names that are not the
  same can still make the same slug, as "Böck" and "Bock" do, and a slug
  another competition has is followed by "-01", then "-02", up to "-99", the
  first of those nobody has being the new competition's. Should all of them be
  taken, the slug is followed by the competition id's own characters. An
  archived competition keeps its slug, so that its address still finds it.

  A competition is given an order, and the tournament lists its competitions
  lowest first. The first competition added is given 10,000, and each after it
  10,000 more than the highest order there is, so that a competition can later
  be put between two others without either of them moving. An archived
  competition is listed after them all (`archiveCompetition.feature`), but
  keeps its order and still counts, so no order is given twice.

  An archived tournament can only be restored (`restore.feature`), so adding a
  competition to one is refused.

  This is the old site's behaviour, held to the same scenarios in the same words (a moment is said in milliseconds), and the port
  has to keep the same and refuse the same, since what it keeps is read by the old site after a
  rollback. A character that cannot be seen is written \u and four hexadecimal digits, and a line
  break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970

  Rule: Adding a block is recorded, and the block is one of the tournament's competitions

    Scenario: Adding a block records it
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      When the block "Block A" is added
      Then it has recorded 1 event
      And the first thing it recorded is a block being added

    Scenario: A block added is one of the tournament's competitions
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      When the block "Block A" is added
      Then the tournament has the competition "Block A"

    Scenario: A block added is known by the id it was added with
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      And the competition id "competition/123e4567-e89b-42d3-a456-426614174000"
      When the block "Block A" is added
      Then the tournament's competition "Block A" is known by "competition/123e4567-e89b-42d3-a456-426614174000"

    Scenario: A block added is a block
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      When the block "Block A" is added
      Then the tournament's competition "Block A" is a block

    Scenario Outline: A block added is the best of what it was added as
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      And the block is to be the best of <games>
      When the block "Block A" is added
      Then the tournament's competition "Block A" is the best of <games>

      Examples:
        | games |
        | 1     |
        | 2     |

    Scenario Outline: A block added is played in the rounds it was added with
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      And the block is to be played in <rounds> rounds
      When the block "Block A" is added
      Then the tournament's competition "Block A" is played in <rounds> rounds

      Examples:
        | rounds |
        | 1      |
        | 2      |
        | 3      |

    Scenario: A block added is not archived
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      When the block "Block A" is added
      Then the tournament's competition "Block A" is not archived

    Scenario: A tournament rebuilt after a block was added has the block
      Given a stream where a tournament was created as "Spring Open"
      And the block "Block A" was added to it
      When the tournament is rebuilt from the stream
      Then the tournament has the competition "Block A"

    Scenario: A tournament rebuilt after a block was added in rounds has them
      Given a stream where a tournament was created as "Spring Open"
      And the block is to be played in 3 rounds
      And the block "Block A" was added to it
      When the tournament is rebuilt from the stream
      Then the tournament's competition "Block A" is played in 3 rounds

  Rule: A block goes by the tie break it is added with

    A block's players who are level on matches won are told apart by its tie
    break (`TieBreak.feature`). A block added with none goes by net games then
    net hoops then who beat who (`TieBreak.feature`).

    Scenario: A block added with no tie break goes by net games then net hoops then who beat who
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      When the block "Block A" is added
      Then the tournament's competition "Block A" goes by the tie break "net-games-net-hoops-who-beat-who"

    Scenario Outline: A block added goes by the tie break it was added with
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      And the block is to go by the tie break "<code>"
      When the block "Block A" is added
      Then the tournament's competition "Block A" goes by the tie break "<code>"

      Examples:
        | code                             |
        | net-games-net-hoops-who-beat-who |
        | who-beat-who                     |
        | other                            |

    Scenario: A tie break that is none of them is refused
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      And the block is to go by the tie break "net-hoops"
      When the block "Block A" is added
      Then it is refused for breaking "TieBreak.Unknown"

    Scenario: A block added with a tie break is rebuilt going by it
      Given a stream where a tournament was created as "Spring Open"
      And the block is to go by the tie break "who-beat-who"
      And the block "Block A" was added to it
      When the tournament is rebuilt from the stream
      Then the tournament's competition "Block A" goes by the tie break "who-beat-who"

  Rule: No two competitions in a tournament have the same id

    Scenario: A competition with an id another competition has is refused
      Given a stream where a tournament was created as "Spring Open"
      And the competition id "competition/123e4567-e89b-42d3-a456-426614174000"
      And the block "Block A" was added to it
      And the tournament is rebuilt from the stream
      And the competition id "competition/123e4567-e89b-42d3-a456-426614174000"
      When the block "Block B" is added
      Then it is refused for breaking "Tournament.CompetitionAlreadyAdded"

  Rule: No two competitions in a tournament have the same name

    Scenario: A competition with a name another competition has is refused
      Given a stream where a tournament was created as "Spring Open"
      And the block "Block A" was added to it
      And the tournament is rebuilt from the stream
      When the block "Block A" is added
      Then it is refused for breaking "Tournament.CompetitionNameTaken"

    Scenario: A competition's name is the same however it is capitalised
      Given a stream where a tournament was created as "Spring Open"
      And the block "Block A" was added to it
      And the tournament is rebuilt from the stream
      When the block "block a" is added
      Then it is refused for breaking "Tournament.CompetitionNameTaken"

    Scenario: A name an archived competition was renamed to is refused
      Given a stream where a tournament was created as "Spring Open"
      And the block "Block A" was added to it
      And the competition "Block A" was archived
      And the tournament is rebuilt from the stream
      When the block "Block A (1)" is added
      Then it is refused for breaking "Tournament.CompetitionNameTaken"

    Scenario: A name another kind of competition has is refused
      Given a stream where a tournament was created as "Spring Open"
      And the knockout "Main Event" was added to it
      And the tournament is rebuilt from the stream
      When the block "Main Event" is added
      Then it is refused for breaking "Tournament.CompetitionNameTaken"

  Rule: A competition is found by a slug of its name that no other competition in the tournament has

    Scenario: A competition's slug is made from its name
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      When the block "Block A" is added
      Then the tournament's competition "Block A" has the slug "block-a"

    Scenario: A slug another competition has is followed by "-01"
      Given a stream where a tournament was created as "Spring Open"
      And the block "Böck" was added to it
      And the tournament is rebuilt from the stream
      When the block "Bock" is added
      Then the tournament's competition "Bock" has the slug "bock-01"

    Scenario: A slug followed by "-01" that is taken too is followed by "-02"
      Given a stream where a tournament was created as "Spring Open"
      And the block "Böck" was added to it
      And the block "Bock!" was added to it
      And the tournament is rebuilt from the stream
      When the block "Bock" is added
      Then the tournament's competition "Bock" has the slug "bock-02"

    Scenario: A slug an archived competition has is taken
      Given a stream where a tournament was created as "Spring Open"
      And the block "Böck" was added to it
      And the competition "Böck" was archived
      And the tournament is rebuilt from the stream
      When the block "Bock" is added
      Then the tournament's competition "Bock" has the slug "bock-01"

    Scenario: With every numbered slug taken the slug is followed by the competition's id
      Given a stream where a tournament was created as "Spring Open"
      And a competition was added to it with every slug from "bock" to "bock-99"
      And the tournament is rebuilt from the stream
      And the competition id "competition/123e4567-e89b-42d3-a456-426614174000"
      When the block "Bock" is added
      Then the tournament's competition "Bock" has the slug "bock-123e4567-e89b-42d3-a456-426614174000"

  Rule: Each competition added is given 10,000 more than the highest order there is

    Scenario: The first competition added is given 10,000
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      When the block "Block A" is added
      Then the tournament's competition "Block A" has the order 10000

    Scenario: The next competition is given 10,000 more than the highest order
      Given a stream where a tournament was created as "Spring Open"
      And the block "Block A" was added to it
      And the block "Block B" was added to it
      And the tournament is rebuilt from the stream
      When the block "Block C" is added
      Then the tournament's competition "Block C" has the order 30000

    Scenario: An archived competition's order still counts
      Given a stream where a tournament was created as "Spring Open"
      And the block "Block A" was added to it
      And the block "Block B" was added to it
      And the competition "Block B" was archived
      And the tournament is rebuilt from the stream
      When the block "Block C" is added
      Then the tournament's competition "Block C" has the order 40000

    Scenario: Competitions are listed lowest order first
      Given a stream where a tournament was created as "Spring Open"
      And the block "Block A" was added to it
      And the block "Block B" was added to it
      When the tournament is rebuilt from the stream
      Then the tournament's first competition is "Block A"
      And the tournament's second competition is "Block B"

  Rule: A competition cannot be added to an archived tournament

    Scenario: Adding a block to an archived tournament is refused
      Given a stream where a tournament was created as "Spring Open"
      And it was archived
      And the tournament is rebuilt from the stream
      When the block "Block A" is added
      Then it is refused for breaking "Tournament.Archived"

  Rule: A block cannot be added to a tournament played by teams

    A tournament played by teams is played as tests (`addTest.feature`), whose
    games are between teams' players, and a block's players are the
    tournament's own, which it has none of (`add_player.feature`). The same is
    said of a knockout (`addKnockout.feature`) and a Swiss
    (`addSwiss.feature`).

    Scenario: Adding a block to a tournament played by teams is refused
      Given a stream where a tournament was created in the format "Teams"
      And the tournament is rebuilt from the stream
      When the block "Block A" is added
      Then it is refused for breaking "Tournament.PlayedByTeams"

  Rule: A stream with a block added that cannot be read is refused

    The old site refuses to read what was kept when a block added in it has an id, a name, a
    slug, an order, a best-of, a number of rounds, a tie break or a moment that is not what
    adding one would have made, and so does this, whole, rather than making half of a
    tournament from what could be read.

    Scenario Outline: A block added that cannot be read is refused
      Given a stream where a tournament was created as "Spring Open"
      And the block "Block A" was added to it
      And the last thing kept has the competition's <thing> "<kept>"
      When the tournament is rebuilt from the stream
      Then it is refused for breaking "Tournament.Unreadable"

      Examples:
        | thing     | kept       |
        | id        | nonsense   |
        | name      |            |
        | slug      | Not A Slug |
        | order     | 0          |
        | order     | 1.5        |
        | best of   | 0          |
        | rounds    | 0          |
        | tie break | nonsense   |
        | moment    | yesterday  |

  Rule: A stream where a competition is added under an id the tournament has keeps one competition under it

    Nothing asked of a tournament adds a competition under an id it has
    (`Tournament.CompetitionAlreadyAdded`), but a stream kept by something else could say it,
    and the old site reads it as the later competition in place of the earlier.

    Scenario: A block added again under the same id is the one competition under it
      Given a stream where a tournament was created as "Spring Open"
      And the competition id "competition/123e4567-e89b-42d3-a456-426614174000"
      And the block "Block A" was added to it
      And the block "Block B" was kept as added as "competition/123e4567-e89b-42d3-a456-426614174000"
      When the tournament is rebuilt from the stream
      Then the tournament has the competition "Block B"
      And the tournament does not have the competition "Block A"
