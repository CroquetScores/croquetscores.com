@postgres
Feature: A tournament's page, as those who run it read it

  A tournament's page in the admin is where its managers and its scorers do
  what they do to it, so the application answers the tournament as the page
  shows it: its id, where it is found now, its name, its sport, whether it is
  played by teams, the most hoops a game of its sport is played to unless a
  competition says otherwise, whether it counts towards the world rankings,
  and which of its competitions are left out of its rankings file, and why.
  Where its players are asked the name the world rankings know them
  by, which only a sport with world rankings does, it is answered with that
  sport, and otherwise with none.

  It is answered with the reader's part in it, since that is what decides what
  the page offers them: a manager is offered all its tabs, a scorer its
  competitions alone, and a world ranking officer of its sport with no other
  part in it its players alone. An administrator may do whatever a manager
  may, so is answered as one. It is answered too with what the reader may do
  that their part does not say: change its players' world ranking names, as a
  manager and a world ranking officer of its sport may; write to its managers,
  as an administrator and a world ranking officer of its sport may; and
  delete it, as only an administrator may.

  It answers the account the reader is signed in to, and never one the reader
  chose. Anybody with no part in the tournament is refused with
  `Tournament.NotAManager`. An archived tournament can only be restored, so it
  is refused with `Tournament.Archived`, to a scorer as to a manager; whether
  the reader has a part in it is asked first, so that somebody with none is
  not told whether it is archived. It is asked for by an address the
  tournament is found at, now or before, and an address no tournament has been
  found at is refused as changing a tournament that is not there would be,
  with `UpdateTournament.NoSuchTournament`.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "someone@example.com" has an account, confirmed, called "Sam Someone"
    And the tournament is to start at "2026-10-03T00:00:00Z"
    And the sport "ac"
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: The reader's part in the tournament is answered

    Scenario: A manager is answered as a manager
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the reader is answered as a manager of the tournament

    Scenario: A manager made is answered as a manager
      Given "someone@example.com" has been made a manager of the tournament
      When the reader signed in to the account for "someone@example.com" asks for the page of "Spring Open"
      Then the reader is answered as a manager of the tournament

    Scenario: An administrator is answered as a manager
      Given "admin@example.com" has an account, confirmed, called "Ada Administrator"
      And "admin@example.com" has been given the role "Administrator"
      When the reader signed in to the account for "admin@example.com" asks for the page of "Spring Open"
      Then the reader is answered as a manager of the tournament

    Scenario: A scorer is answered as a scorer
      Given "someone@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "someone@example.com" asks for the page of "Spring Open"
      Then the reader is answered as a scorer of the tournament

    Scenario: A world ranking officer of its sport is answered as a world ranking officer
      Given "ranker@example.com" has an account, confirmed, called "Rae Ranker"
      And "ranker@example.com" has been given the role "AC World Ranking Officer"
      When the reader signed in to the account for "ranker@example.com" asks for the page of "Spring Open"
      Then the reader is answered as a world ranking officer of the tournament

    Scenario: A world ranking officer who manages it is answered as a manager
      Given "someone@example.com" has been made a manager of the tournament
      And "someone@example.com" has been given the role "AC World Ranking Officer"
      When the reader signed in to the account for "someone@example.com" asks for the page of "Spring Open"
      Then the reader is answered as a manager of the tournament

  Rule: Only a reader with a part in the tournament is answered

    Scenario: A reader with no part in it is refused
      When the reader signed in to the account for "someone@example.com" asks for the page of "Spring Open"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A manager taken off is refused
      Given "someone@example.com" has been made a manager of the tournament
      And "someone@example.com" has been taken off the managers of the tournament
      When the reader signed in to the account for "someone@example.com" asks for the page of "Spring Open"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A world ranking officer of another sport is refused
      Given "ranker@example.com" has an account, confirmed, called "Rae Ranker"
      And "ranker@example.com" has been given the role "GC World Ranking Officer"
      When the reader signed in to the account for "ranker@example.com" asks for the page of "Spring Open"
      Then it is refused with "Tournament.NotAManager"

  Rule: An archived tournament is refused to those with a part in it

    Scenario: A manager is refused an archived tournament
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then it is refused with "Tournament.Archived"

    Scenario: A scorer is refused an archived tournament
      Given "someone@example.com" has been made a scorer of the tournament
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "someone@example.com" asks for the page of "Spring Open"
      Then it is refused with "Tournament.Archived"

    Scenario: A reader with no part in an archived tournament is refused as having none
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "someone@example.com" asks for the page of "Spring Open"
      Then it is refused with "Tournament.NotAManager"

  Rule: The tournament is found by any address it has been found at

    Scenario: An address no tournament has been found at is refused
      When the reader signed in to the account for "organiser@example.com" asks for the page of the tournament at "2026/ac/there-is-not"
      Then it is refused with "UpdateTournament.NoSuchTournament"

    Scenario: The address the tournament is found at now finds it
      When the reader signed in to the account for "organiser@example.com" asks for the page of the tournament at "2026/ac/spring-open"
      Then the tournament answered is "Spring Open"

    Scenario: An address the tournament has moved on from still finds it
      Given the tournament has been moved to the sport "gc"
      When the reader signed in to the account for "organiser@example.com" asks for the page of the tournament at "2026/ac/spring-open"
      Then the tournament answered is "Spring Open"

    Scenario: A tournament found at an address it has moved on from is answered with where it is found now
      Given the tournament has been moved to the sport "gc"
      When the reader signed in to the account for "organiser@example.com" asks for the page of the tournament at "2026/ac/spring-open"
      Then the tournament page answered is found at "2026/gc/spring-open"

  Rule: The tournament is answered as its page shows it

    Scenario: The tournament is answered with where it is found
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the tournament page answered is found at "2026/ac/spring-open"

    Scenario: The tournament is answered with its name
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the tournament page answered is called "Spring Open"

    Scenario: The tournament is answered with its sport
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the tournament answered is for the sport "ac"

    Scenario: A tournament of a sport with world rankings is answered with that sport for its players' world ranking names
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the tournament answered asks its players' world ranking names in the sport "ac"

    Scenario: A tournament of a sport with no world rankings is answered with no sport for its players' world ranking names
      Given the tournament has been moved to the sport "a6w"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the tournament answered does not ask its players' world ranking names

    Scenario: A tournament of a sport that counts towards the world rankings is answered as counting
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the tournament answered counts towards the world rankings

    Scenario: A tournament of a sport that does not count towards the world rankings is answered as not counting
      Given the tournament has been moved to the sport "rc"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the tournament answered does not count towards the world rankings

    Scenario: A tournament of association croquet is answered as played to 26 hoops
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the tournament answered is usually played to 26 hoops

    Scenario: A tournament of golf croquet is answered as played to 13 hoops
      Given the tournament has been moved to the sport "gc"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the tournament answered is usually played to 13 hoops

    Scenario: A Standard tournament is answered as not played by teams
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the tournament answered is not played by teams

    Scenario: A tournament played by teams is answered as played by teams
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Autumn Teams"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Autumn Teams"
      Then the tournament answered is played by teams

  Rule: What the reader may do is answered with it

    Scenario: A manager may change its players' world ranking names
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the reader is answered as able to change its players' world ranking names

    Scenario: A scorer may not change its players' world ranking names
      Given "someone@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "someone@example.com" asks for the page of "Spring Open"
      Then the reader is answered as unable to change its players' world ranking names

    Scenario: A world ranking officer of its sport may change its players' world ranking names
      Given "ranker@example.com" has an account, confirmed, called "Rae Ranker"
      And "ranker@example.com" has been given the role "AC World Ranking Officer"
      When the reader signed in to the account for "ranker@example.com" asks for the page of "Spring Open"
      Then the reader is answered as able to change its players' world ranking names

    Scenario: A manager may not write to its managers
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the reader is answered as unable to write to its managers

    Scenario: An administrator may write to its managers
      Given "admin@example.com" has an account, confirmed, called "Ada Administrator"
      And "admin@example.com" has been given the role "Administrator"
      When the reader signed in to the account for "admin@example.com" asks for the page of "Spring Open"
      Then the reader is answered as able to write to its managers

    Scenario: A world ranking officer of its sport may write to its managers
      Given "ranker@example.com" has an account, confirmed, called "Rae Ranker"
      And "ranker@example.com" has been given the role "AC World Ranking Officer"
      When the reader signed in to the account for "ranker@example.com" asks for the page of "Spring Open"
      Then the reader is answered as able to write to its managers

    Scenario: A manager may not delete it
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the reader is answered as unable to delete it

    Scenario: An administrator may delete it
      Given "admin@example.com" has an account, confirmed, called "Ada Administrator"
      And "admin@example.com" has been given the role "Administrator"
      When the reader signed in to the account for "admin@example.com" asks for the page of "Spring Open"
      Then the reader is answered as able to delete it

  Rule: The competitions left out of the rankings file are answered, each with why

    A world ranking officer takes a tournament's games from its rankings file,
    which holds only the competitions that count towards the world rankings
    (`public_rankings_of_tournament.feature`). One its manager said was not to
    count is left out of it without a word, so an officer, who is not shown
    the Competitions tab, could not tell a mistake from a choice. The page is
    therefore answered with each competition in use that does not count, in
    the tournament's order, and why it does not, for the Rankings tab to say.

    A competition is left out because it is played under handicap, because it
    allows drawn results, because it is played as Advantage, or because it was
    said not to count, and it is given the first of those that is true of it.
    One that cannot count is given the reason it cannot, rather than that it
    was said not to, since a manager is not asked whether it counts at all.
    Whether it has a game yet makes no difference to whether it is left out;
    one that counts and has no game is not left out, since it is in the file as
    soon as it has one. An archived competition is not in use, so it is not
    answered. A tournament of a sport with no world rankings has no file to
    leave anything out of, so it is answered leaving out none.

    Scenario: A tournament whose competitions all count leaves out none
      Given "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the tournament answered leaves out no competition

    Scenario: A tournament with no competition leaves out none
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the tournament answered leaves out no competition

    Scenario: A competition said not to count is left out
      Given the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block B"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the tournament answered leaves out the competition "Block B"

    Scenario: A competition said not to count is left out for that reason
      Given the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block B"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the reason the competition "Block B" is left out is "said not to count"

    Scenario: A competition played under handicap is left out for that reason
      Given the competition is to be played under handicap
      And "organiser@example.com" has added the block "Block B"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the reason the competition "Block B" is left out is "played under handicap"

    Scenario: A competition that allows drawn results is left out for that reason
      Given the competition is to allow drawn results
      And "organiser@example.com" has added the block "Block B"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the reason the competition "Block B" is left out is "allows drawn results"

    Scenario: A competition played as Advantage is left out for that reason
      Given the tournament has been moved to the sport "gc"
      And the competition is to be Advantage
      And "organiser@example.com" has added the block "Block B"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the reason the competition "Block B" is left out is "played as Advantage"

    Scenario: A competition played under handicap that allows drawn results is left out for the handicap
      Given the competition is to be played under handicap
      And the competition is to allow drawn results
      And "organiser@example.com" has added the block "Block B"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the reason the competition "Block B" is left out is "played under handicap"

    Scenario: A competition that counts is not left out beside one that does not
      Given "organiser@example.com" has added the block "Block A"
      And the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block B"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the tournament answered does not leave out the competition "Block A"

    Scenario: A competition that counts and has a game is not left out
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has added the block "Block A"
      And the competition looked at is "Block A"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the tournament answered leaves out no competition

    Scenario: A competition left out is answered whether or not it has a game
      Given "organiser@example.com" has added the player "Sam Someone"
      And "organiser@example.com" has added the player "Alex Another"
      And the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block B"
      And the competition looked at is "Block B"
      And "Sam Someone" is entered in the competition
      And "Alex Another" is entered in the competition
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in the competition
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the tournament answered leaves out the competition "Block B"

    Scenario: An archived competition is not answered as left out
      Given the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block B"
      And "organiser@example.com" has archived the competition "Block B"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the tournament answered leaves out no competition

    Scenario: The competitions left out are in the tournament's order
      Given the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block B"
      And the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block C"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the first competition the tournament answered leaves out is "Block B"
      And the second competition the tournament answered leaves out is "Block C"

    Scenario: A world ranking officer of its sport is answered with the competitions left out
      Given the competition is said not to count towards the world rankings
      And "organiser@example.com" has added the block "Block B"
      And "ranker@example.com" has an account, confirmed, called "Rae Ranker"
      And "ranker@example.com" has been given the role "AC World Ranking Officer"
      When the reader signed in to the account for "ranker@example.com" asks for the page of "Spring Open"
      Then the tournament answered leaves out the competition "Block B"

    Scenario: A tournament of a sport with no world rankings leaves out none
      Given the tournament has been moved to the sport "rc"
      And "organiser@example.com" has added the block "Block A"
      When the reader signed in to the account for "organiser@example.com" asks for the page of "Spring Open"
      Then the tournament answered leaves out no competition
