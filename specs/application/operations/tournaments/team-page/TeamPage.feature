@postgres
Feature: A tournament's team, as its page in the admin shows it

  A manager opens a team's page to change it and its players, and a world
  ranking officer opens it to change its players' world ranking names
  (`ChangeTeamPlayerWorldRankingName.feature`). The page is found by the
  address in the browser: the tournament's address and the team's slug after
  it. So the application answers with the team found at that slug in the
  tournament found at that address, with what the page shows of it: its id,
  its tournament's id, its name, its short name, its flag, where its
  tournament is found now, and its slug.

  The tournament is found at any address it has been found at, now or
  before, since an old address still leads to its tournament. An address no
  tournament has been found at is refused as changing one that is not there
  is, with `UpdateTournament.NoSuchTournament`, since the pages a manager is
  shown refuse as changing the tournament would.

  It answers the account the reader is signed in to, and never one the reader
  chose. A team's players are its managers' to say, so only they see it, with
  an administrator, who may manage any tournament, and a world ranking
  officer of its sport, who may change its players' world ranking names and
  nothing else: anybody else, a scorer among them, is refused with
  `Tournament.NotAManager`. That is asked as soon as the tournament is found,
  so that somebody with no part in it is told nothing else about it. The page
  says whether the reader manages the tournament, since an officer who does
  not may change the world ranking names alone.

  An archived tournament is refused with `Tournament.Archived` and an
  archived team with `Tournament.TeamArchived`, since either can only be
  restored. A slug the tournament has no team at is refused with
  `Tournament.NoSuchTeam`.

  The page asks for a player's world ranking name only where the sport has
  world rankings that know its players by one (`Sport.feature`), so it is
  answered with the sport where it does, and with none where it does not.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And the tournament is to be played in the format "Teams"

  Rule: The team is answered with what its page shows

    Background:
      Given the team is to be known for short as "OZ"
      And the team is to fly the flag "au"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"

    Scenario: The team is answered with its id
      When the reader signed in to the account for "organiser@example.com" asks for the page of the team "Australia" of "Spring Tests"
      Then the team page is of the team "Australia" of "Spring Tests"

    Scenario: The team is answered with its tournament's id
      When the reader signed in to the account for "organiser@example.com" asks for the page of the team "Australia" of "Spring Tests"
      Then the team page is of a team in "Spring Tests"

    Scenario: The team is answered with its name
      When the reader signed in to the account for "organiser@example.com" asks for the page of the team "Australia" of "Spring Tests"
      Then the team page is of the team called "Australia"

    Scenario: The team is answered with its short name
      When the reader signed in to the account for "organiser@example.com" asks for the page of the team "Australia" of "Spring Tests"
      Then the team page is of a team known for short as "OZ"

    Scenario: The team is answered with its flag
      When the reader signed in to the account for "organiser@example.com" asks for the page of the team "Australia" of "Spring Tests"
      Then the team page is of a team flying the flag "au"

    Scenario: A team with no flag is answered with none
      Given "organiser@example.com" has added the team "England" to "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" asks for the page of the team "England" of "Spring Tests"
      Then the team page is of a team flying no flag

    Scenario: The team is answered with its slug
      When the reader signed in to the account for "organiser@example.com" asks for the page of the team "Australia" of "Spring Tests"
      Then the team page is of the team found at "oz"

    Scenario: The team is answered with where its tournament is found now
      When the reader signed in to the account for "organiser@example.com" asks for the page of the team "Australia" of "Spring Tests"
      Then the team page is of a team whose tournament is found at "2026/ac/spring-tests"

  Rule: The tournament is found at any address it has been found at

    Background:
      Given "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"

    Scenario: The tournament is found at the address it had before it was moved
      Given "organiser@example.com" has moved the tournament "Spring Tests" to the sport "gc"
      When the reader signed in to the account for "organiser@example.com" asks for the page of the team "Australia" at "2026/ac/spring-tests"
      Then the team page is of the team called "Australia"

    Scenario: A tournament found at an old address is answered with where it is found now
      Given "organiser@example.com" has moved the tournament "Spring Tests" to the sport "gc"
      When the reader signed in to the account for "organiser@example.com" asks for the page of the team "Australia" at "2026/ac/spring-tests"
      Then the team page is of a team whose tournament is found at "2026/gc/spring-tests"

    Scenario: An address no tournament has been found at is refused
      When the reader signed in to the account for "organiser@example.com" asks for the page of the team "Australia" at "2026/ac/there-is-not"
      Then it is refused with "UpdateTournament.NoSuchTournament"

  Rule: The sport is answered where its players are asked for a world ranking name

    Scenario Outline: A sport with world rankings that know its players by a name of their own is answered
      Given the tournament is to be for the sport "<sport>"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" asks for the page of the team "Australia" of "Spring Tests"
      Then the team page asks for world ranking names in the sport "<sport>"

      Examples:
        | sport |
        | ac    |
        | gc    |

    Scenario Outline: A sport whose players are not asked for a world ranking name is answered with none
      Given the tournament is to be for the sport "<sport>"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" asks for the page of the team "Australia" of "Spring Tests"
      Then the team page asks for no world ranking names

      Examples:
        | sport |
        | a6w   |
        | rc    |

  Rule: Only who may change its players' world ranking names sees the page

    Background:
      Given "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"

    Scenario: A manager sees it
      When the reader signed in to the account for "organiser@example.com" asks for the page of the team "Australia" of "Spring Tests"
      Then the team page says the reader manages the tournament

    Scenario: An administrator sees it, and manages the tournament
      Given "admin@example.com" has an account, confirmed, called "Ada Administrator"
      And "admin@example.com" has been given the role "Administrator"
      When the reader signed in to the account for "admin@example.com" asks for the page of the team "Australia" of "Spring Tests"
      Then the team page says the reader manages the tournament

    Scenario: A world ranking officer of its sport sees it, and does not manage the tournament
      Given "ranker@example.com" has an account, confirmed, called "Rae Ranker"
      And "ranker@example.com" has been given the role "AC World Ranking Officer"
      When the reader signed in to the account for "ranker@example.com" asks for the page of the team "Australia" of "Spring Tests"
      Then the team page says the reader does not manage the tournament

    Scenario: A world ranking officer of another sport is refused
      Given "ranker@example.com" has an account, confirmed, called "Rae Ranker"
      And "ranker@example.com" has been given the role "GC World Ranking Officer"
      When the reader signed in to the account for "ranker@example.com" asks for the page of the team "Australia" of "Spring Tests"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament is refused
      Given "someone@example.com" has an account, confirmed, called "Pat Person"
      When the reader signed in to the account for "someone@example.com" asks for the page of the team "Australia" of "Spring Tests"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed, called "Sasha Scorer"
      And "organiser@example.com" has made "scorer@example.com" a scorer of "Spring Tests"
      When the reader signed in to the account for "scorer@example.com" asks for the page of the team "Australia" of "Spring Tests"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A reader with no part in an archived tournament is told only that
      Given "someone@example.com" has an account, confirmed, called "Pat Person"
      And "organiser@example.com" has archived the tournament "Spring Tests"
      When the reader signed in to the account for "someone@example.com" asks for the page of the team "Australia" of "Spring Tests"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament is told only that of a team it has not
      Given "someone@example.com" has an account, confirmed, called "Pat Person"
      When the reader signed in to the account for "someone@example.com" asks for the page of a team "Spring Tests" does not have
      Then it is refused with "Tournament.NotAManager"

  Rule: Only a team in use of a tournament in use has a page

    Background:
      Given "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" asks for the page of the team "Australia" of "Spring Tests"
      Then it is refused with "Tournament.Archived"

    Scenario: An archived team is refused
      Given "organiser@example.com" has archived the team "Australia" in "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" asks for the page of the team "Australia" of "Spring Tests"
      Then it is refused with "Tournament.TeamArchived"

    Scenario: A slug the tournament has no team at is refused
      When the reader signed in to the account for "organiser@example.com" asks for the page of a team "Spring Tests" does not have
      Then it is refused with "Tournament.NoSuchTeam"

  Rule: What is asked must be text

    Scenario: Asking by something that is not text is refused
      When the page of a team is asked for by something that is not text
      Then it is refused with "TeamPage.NotText"
