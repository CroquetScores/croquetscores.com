@postgres
Feature: A competition's page in the admin, as its managers and scorers see it

  The page in the admin where a competition's players are set and its scores
  entered asks for the competition by where its tournament is found and where
  the competition is found beneath it, as the address in the reader's browser
  says: the tournament as "2026/ac/spring-open", now or before, since an old
  address still leads to its tournament, and the competition by its slug.

  The competition is answered with its id and its tournament's, which the rest
  of the API names them by, its name, its kind, where its tournament is found
  now and its slug, so that the page can link to them where they are now
  rather than where they were asked for. It is answered with whether its
  players are set by hand, which a losers knockout's are not, since they are
  the losers of a round of another knockout, and whether it has a game in use,
  since its page opens on its scores once it has one and on its players until
  then (`view.feature`). A match is started once two players have a game in
  use between them, so an archived game counts for nothing.

  It is answered with the tournament's sport, by its code, where the sport has
  world rankings, which a competition of it may count towards, and with
  nothing where it has none; with the most hoops a game of the sport is played
  to unless a competition says otherwise; and with whether it is played as
  Advantage Golf Croquet.

  It answers the account the reader is signed in to, and never one the reader
  chose, with the reader's part in the tournament, which is what the page
  offers them: a manager is answered as a manager, and so is an administrator,
  who may do whatever a manager may; a scorer is answered as a scorer.

  The tournament is looked for first, and an address no tournament has been
  found at is refused as changing one that is not there is, with
  `UpdateTournament.NoSuchTournament`. Only its managers and scorers see the
  page: anybody else is refused with `Tournament.NotAManagerOrScorer`, and
  asked that before anything else about the tournament, so that somebody with
  no part in it is told nothing more. An archived tournament is refused with
  `Tournament.Archived`, a slug the tournament has no competition at with
  `Tournament.NoSuchCompetition`, and an archived competition with
  `Tournament.CompetitionArchived`, since it can only be restored.

  A page refuses by what the tournament says of whoever reads it, so an
  account is not refused for being forgotten, as a change is: it is asked
  about as its id alone.

  The address, the slug and the account are each text, and a request with
  something else in their place is refused with `CompetitionPage.NotText`.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the block "Block A" to "Spring Open"

  Rule: The competition is answered with what its page names it by

    Scenario: The competition is answered with its id
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Block A" of "Spring Open"
      Then the competition's page is of the competition "Block A" of "Spring Open"

    Scenario: The competition is answered with its tournament's id
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Block A" of "Spring Open"
      Then the competition's page is of a competition of the tournament "Spring Open"

    Scenario: The competition is answered with its name
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Block A" of "Spring Open"
      Then the competition's page is of a competition called "Block A"

    Scenario: The competition is answered with its slug
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Block A" of "Spring Open"
      Then the competition's page is of a competition found at the slug "block-a"

    Scenario: The competition is answered with where its tournament is found
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Block A" of "Spring Open"
      Then the competition's page is of a competition of the tournament found at "2026/ac/spring-open"

    Scenario: A tournament asked for at an old address is answered where it is found now
      Given "organiser@example.com" has moved the tournament "Spring Open" to the sport "gc"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Block A" of "Spring Open" at "2026/ac/spring-open"
      Then the competition's page is of a competition of the tournament found at "2026/gc/spring-open"

  Rule: The competition is answered with its kind

    Scenario Outline: A competition is answered with its kind
      Given "organiser@example.com" has added the <kind> "Final Stage" to "Spring Open"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Final Stage" of "Spring Open"
      Then the competition's page is of a <kind>

      Examples:
        | kind     |
        | block    |
        | knockout |
        | Swiss    |

    Scenario: A test is answered as a test
      Given the tournament is to be played in the format "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "AUS v ENG" of "Spring Tests"
      Then the competition's page is of a test

  Rule: The competition is answered with whether its players are set by hand

    Scenario: A block's players are set by hand
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Block A" of "Spring Open"
      Then the competition's page offers to set the competition's players

    Scenario: A knockout's players are set by hand
      Given "organiser@example.com" has added the knockout "Main Event" to "Spring Open"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Main Event" of "Spring Open"
      Then the competition's page offers to set the competition's players

    Scenario: A losers knockout's players are not set by hand
      Given "organiser@example.com" has added the knockout "Main Event" to "Spring Open"
      And "organiser@example.com" has added the losers knockout "Plate" to "Spring Open" for the losers of the first round of "Main Event"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Plate" of "Spring Open"
      Then the competition's page does not offer to set the competition's players

  Rule: The reader is answered with their part in the tournament

    Scenario: A manager is answered as a manager
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Block A" of "Spring Open"
      Then the competition's page is shown to a manager

    Scenario: An administrator is answered as a manager
      Given "admin@example.com" has an account, confirmed, called "Ada Admin"
      And "admin@example.com" has been given the role "Administrator"
      When the reader signed in to the account for "admin@example.com" asks for the page of "Block A" of "Spring Open"
      Then the competition's page is shown to a manager

    Scenario: A scorer is answered as a scorer
      Given "scorer@example.com" has an account, confirmed, called "Sasha Scorer"
      And "organiser@example.com" has made "scorer@example.com" a scorer of "Spring Open"
      When the reader signed in to the account for "scorer@example.com" asks for the page of "Block A" of "Spring Open"
      Then the competition's page is shown to a scorer

  Rule: The competition is answered with whether it has a game in use

    Background:
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"

    Scenario: A competition with no games is answered as having none
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Block A" of "Spring Open"
      Then the competition's page is of a competition with no games

    Scenario: A competition with a game is answered as having games
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Block A" of "Spring Open"
      Then the competition's page is of a competition with games

    Scenario: A competition whose only game is archived is answered as having none
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "organiser@example.com" has archived the score of "Sam Someone" beating "Alex Another" in "Block A" of "Spring Open"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Block A" of "Spring Open"
      Then the competition's page is of a competition with no games

  Rule: The competition is answered with how its sport is played

    Scenario: A sport with world rankings is answered by its code
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Block A" of "Spring Open"
      Then the competition's page is of a competition of the world ranking sport "ac"

    Scenario: A sport with no world rankings is answered as none
      Given the tournament is to be for the sport "rc"
      And "organiser@example.com" has created the tournament "Spring Ricochet"
      And "organiser@example.com" has added the block "Block A" to "Spring Ricochet"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Block A" of "Spring Ricochet"
      Then the competition's page is of a competition of no world ranking sport

    Scenario: Association Croquet is answered as played to 26 hoops
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Block A" of "Spring Open"
      Then the competition's page is of a competition usually played to 26 hoops

    Scenario: Golf Croquet is answered as played to 13 hoops
      Given the tournament is to be for the sport "gc"
      And "organiser@example.com" has created the tournament "Spring Golf"
      And "organiser@example.com" has added the block "Block A" to "Spring Golf"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Block A" of "Spring Golf"
      Then the competition's page is of a competition usually played to 13 hoops

    Scenario: A competition added without saying is answered as not Advantage
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Block A" of "Spring Open"
      Then the competition's page is of a competition not played as Advantage

    Scenario: A competition played as Advantage is answered as such
      Given the tournament is to be for the sport "gc"
      And "organiser@example.com" has created the tournament "Spring Golf"
      And the competition is said to be Advantage
      And "organiser@example.com" has added the block "Block A" to "Spring Golf"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Block A" of "Spring Golf"
      Then the competition's page is of a competition played as Advantage

  Rule: Only a manager or a scorer of a tournament there is sees the page

    Scenario: An address no tournament has been found at is refused
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Block A" of "Spring Open" at "2026/ac/there-is-not"
      Then it is refused with "UpdateTournament.NoSuchTournament"

    Scenario: A reader with no part in the tournament is refused
      Given "someone@example.com" has an account, confirmed, called "Sam Someone"
      When the reader signed in to the account for "someone@example.com" asks for the page of "Block A" of "Spring Open"
      Then it is refused with "Tournament.NotAManagerOrScorer"

    Scenario: A reader with no part in an archived tournament is refused as having none
      Given "someone@example.com" has an account, confirmed, called "Sam Someone"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "someone@example.com" asks for the page of "Block A" of "Spring Open"
      Then it is refused with "Tournament.NotAManagerOrScorer"

    Scenario: A reader with no part in the tournament is refused at a slug it has no competition at
      Given "someone@example.com" has an account, confirmed, called "Sam Someone"
      When the reader signed in to the account for "someone@example.com" asks for the page at the slug "there-is-not" of "Spring Open"
      Then it is refused with "Tournament.NotAManagerOrScorer"

  Rule: Only a competition in use of a tournament in use has a page

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Block A" of "Spring Open"
      Then it is refused with "Tournament.Archived"

    Scenario: A slug the tournament has no competition at is refused
      When the reader signed in to the account for "organiser@example.com" asks for the page at the slug "there-is-not" of "Spring Open"
      Then it is refused with "Tournament.NoSuchCompetition"

    Scenario: An archived competition is refused
      Given "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Block A (1)" of "Spring Open"
      Then it is refused with "Tournament.CompetitionArchived"

  Rule: A forgotten account is asked about as its id alone

    Scenario: A forgotten account that managed the tournament is answered as a manager
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account asks for the page of "Block A" of "Spring Open"
      Then the competition's page is shown to a manager

  Rule: What is asked is text

    Scenario: A request with something other than text is refused
      When the competition's page is asked for with something that is not text
      Then it is refused with "CompetitionPage.NotText"
