@postgres
Feature: The commentaries on a tournament, for anybody to read

  A tournament's commentaries page lists its commentaries, each leading to
  its own page (`commentaries.feature` of the TypeScript site). The
  application answers them: every commentary on the tournament, the most
  recently started first, so that the one being written today is at the top
  of the list rather than under every day before it. Each is answered with
  its title, the name its writer is called now, since a commentary is one
  writer's account and a reader chooses whose to read, and where its page is
  found, which is the tournament's address followed by "commentaries" and the
  commentary's slug (`start.feature`).

  A commentary whose writer's account has since been forgotten is not
  answered. Every word of it is that account's, under that account's name,
  and a forgotten account is not one a reader is shown anything of. It is
  set aside rather than done away with, and keeps its title and its slug,
  as an archived team keeps its own (`add_team.feature`), so that a link
  kept to it never leads to somebody else's words
  (`start_commentary.feature`).

  The page is a section of the tournament's, so the tournament is answered
  with it as its players are (`public_players_of_tournament.feature`): its
  name, where it is found now, and its competitions in use with where each
  is found, which is what the page's section bar leads to.

  An address no tournament of the website has been found at, or whose
  tournament is archived, is refused as
  `PublicCommentariesOfTournament.NoSuchTournament`. An address the
  tournament has moved on from still finds it, and it is answered with where
  it is found now.

  A tournament's commentaries are for anybody, so nobody need be signed in to
  ask, and every scenario here asks with nobody signed in. They are asked for
  by the tournament's address on the website being read, as a reader's
  browser names it.

  The tournament's subtitle is answered with it, in Markdown as it is kept
  (`tournament_subtitle.feature`), since every page of a tournament shows it
  beneath its name in the header (`layout.feature` of the TypeScript site).
  A tournament with no subtitle is answered with none.

  So are its manager's notes, each by its id with when it last changed
  (`PublicManagerNotesOfTournament.feature` of the TypeScript site), since
  every page of a tournament marks its Notes section while a reader has a
  note there they have not read as it is now (`notes.feature` of the
  TypeScript site).

  So are its commentaries, each by its id with when it last changed
  (`commentaries_by_tournament.feature`), since every page of a tournament
  marks its Commentary section the same way.

  A tournament's commentaries page says whether the tournament is played by
  teams, since its sections are a team tournament's or another's, so that is
  answered too.

  The writers are named from the read models alone: the read models keep
  what each account is called (`account_names.feature`), so naming a
  commentary's writer reads none of the account's events. The application is
  given no event store to answer it with, so no scenario here takes the
  account events away to show it.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the application's changing of names
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And the tournament is to start at "2026-10-03T00:00:00Z"
    And "organiser@example.com" has created the tournament "Spring Open"
    And "writer@example.com" has an account, confirmed, called "Wren Writer"

  Rule: Every commentary is answered, the most recently started first

    Scenario: A commentary is answered
      Given "writer@example.com" has started the commentary "Day one" on "Spring Open"
      When the public commentaries of the tournament at "2026/ac/spring-open" are asked for
      Then the first commentary answered is "Day one"

    Scenario: The commentaries are answered the most recently started first
      Given "writer@example.com" has started the commentary "Day one" on "Spring Open"
      And the moment "2026-09-27T10:00:00Z"
      And "writer@example.com" has started the commentary "Day two" on "Spring Open"
      When the public commentaries of the tournament at "2026/ac/spring-open" are asked for
      Then the first commentary answered is "Day two"
      And the second commentary answered is "Day one"

    Scenario: A tournament with no commentaries answers none
      When the public commentaries of the tournament at "2026/ac/spring-open" are asked for
      Then 0 commentaries are answered

    Scenario: A commentary is answered with its id
      Given "writer@example.com" has started the commentary "Day one" on "Spring Open"
      When the public commentaries of the tournament at "2026/ac/spring-open" are asked for
      Then the commentary "Day one" is answered with the id it was started with

  Rule: A commentary whose writer has been forgotten is not answered

    Scenario: A commentary started by an account since forgotten is not answered
      Given "writer@example.com" has started the commentary "Day one" on "Spring Open"
      And the account for "writer@example.com" has been forgotten
      When the public commentaries of the tournament at "2026/ac/spring-open" are asked for
      Then 0 commentaries are answered

    Scenario: Another writer's commentary is answered beside a forgotten account's
      Given "writer@example.com" has started the commentary "Day one" on "Spring Open"
      And "someone@example.com" has an account, confirmed, called "Sam Someone"
      And "someone@example.com" has started the commentary "Day two" on "Spring Open"
      And the account for "someone@example.com" has been forgotten
      When the public commentaries of the tournament at "2026/ac/spring-open" are asked for
      Then the first commentary answered is "Day one"

  Rule: Each commentary is answered with its writer and where its page is found

    Scenario: A commentary is answered with its writer's name
      Given "writer@example.com" has started the commentary "Day one" on "Spring Open"
      When the public commentaries of the tournament at "2026/ac/spring-open" are asked for
      Then the commentary "Day one" is answered as written by "Wren Writer"

    Scenario: A commentary is answered with the name its writer is called now
      Given "writer@example.com" has started the commentary "Day one" on "Spring Open"
      And the new name is given as "Wren Wright"
      And the reader signed in to the account for "writer@example.com" has changed its name
      When the public commentaries of the tournament at "2026/ac/spring-open" are asked for
      Then the commentary "Day one" is answered as written by "Wren Wright"

    Scenario: Each commentary is answered with its own writer's name
      Given "writer@example.com" has started the commentary "Day one" on "Spring Open"
      And "someone@example.com" has an account, confirmed, called "Sam Someone"
      And "someone@example.com" has started the commentary "Day two" on "Spring Open"
      When the public commentaries of the tournament at "2026/ac/spring-open" are asked for
      Then the commentary "Day two" is answered as written by "Sam Someone"

    Scenario: A commentary is answered with where its page is found
      Given "writer@example.com" has started the commentary "Day one" on "Spring Open"
      When the public commentaries of the tournament at "2026/ac/spring-open" are asked for
      Then the commentary "Day one" is answered as found at "2026/ac/spring-open/commentaries/day-one"

    Scenario: A commentary of a tournament found at its old address is found at its address now
      Given "writer@example.com" has started the commentary "Day one" on "Spring Open"
      And the tournament has been moved to the sport "gc"
      When the public commentaries of the tournament at "2026/ac/spring-open" are asked for
      Then the commentary "Day one" is answered as found at "2026/gc/spring-open/commentaries/day-one"

  Rule: Each commentary is answered with when it last changed

    A reader is shown which commentaries they have not read since they last
    changed, and the time is what that is told by: when it was started, or
    when a comment was last added to it or edited in it. It is answered from
    the read model of a tournament's commentaries
    (`commentaries_by_tournament.feature`), which reads no comment.

    Background:
      Given "writer@example.com" has started the commentary "Day one" on "Spring Open"

    Scenario: A commentary never written in last changed when it was started
      When the public commentaries of the tournament at "2026/ac/spring-open" are asked for
      Then the commentary "Day one" is answered as last changed at "2026-09-26T10:00:00Z"

    Scenario: A comment added changes when the commentary last changed
      Given the moment "2026-09-26T11:00:00Z"
      And "writer@example.com" has added the comment "Sam is two hoops up" to "Day one" of "Spring Open"
      When the public commentaries of the tournament at "2026/ac/spring-open" are asked for
      Then the commentary "Day one" is answered as last changed at "2026-09-26T11:00:00Z"

  Rule: The tournament is answered as its page's section bar shows it

    Scenario: The tournament's name is answered
      When the public commentaries of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament answered is called "Spring Open"

    Scenario: The tournament's subtitle is answered
      Given the tournament has been given the subtitle "Lunch is at **noon**"
      When the public commentaries of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament answered has the subtitle "Lunch is at **noon**"

    Scenario: A tournament with no subtitle is answered with none
      When the public commentaries of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament answered has no subtitle

    Scenario: The tournament's manager notes are answered with when each last changed
      Given "organiser@example.com" has added the manager note "Lunch is at noon" to "Spring Open"
      And the moment "2026-09-26T11:00:00Z"
      And "organiser@example.com" has edited the manager note "Lunch is at noon" of "Spring Open" to "Lunch is at one"
      When the public commentaries of the tournament at "2026/ac/spring-open" are asked for
      Then the first manager note of the tournament answered last changed at "2026-09-26T11:00:00Z"

    Scenario: The tournament's commentaries are answered with when each last changed
      Given "organiser@example.com" has started the commentary "Day one" on "Spring Open"
      And the moment "2026-09-26T11:00:00Z"
      And "organiser@example.com" has added the comment "Sam is two hoops up" to "Day one" of "Spring Open"
      When the public commentaries of the tournament at "2026/ac/spring-open" are asked for
      Then the first commentary of the tournament answered last changed at "2026-09-26T11:00:00Z"

    Scenario: A competition is answered with where it is found
      Given "organiser@example.com" has added the block "Block A"
      When the public commentaries of the tournament at "2026/ac/spring-open" are asked for
      Then the competition "Block A" is answered as found at "2026/ac/spring-open/competitions/block-a"

    Scenario: A tournament found at its old address is answered with where it is found now
      Given the tournament has been moved to the sport "gc"
      When the public commentaries of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament answered is found at "2026/gc/spring-open"

    Scenario: A tournament played by players is answered as not played by teams
      When the public commentaries of the tournament at "2026/ac/spring-open" are asked for
      Then the tournament of the commentaries answered is not played by teams

    Scenario: A tournament played by teams is answered as played by teams
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      When the public commentaries of the tournament at "2026/ac/spring-tests" are asked for
      Then the tournament of the commentaries answered is played by teams

  Rule: An address with no tournament a reader is sent to is refused

    Scenario: An address no tournament has been found at is refused
      When the public commentaries of the tournament at "2026/ac/autumn-open" are asked for
      Then it is refused with "PublicCommentariesOfTournament.NoSuchTournament"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the public commentaries of the tournament at "2026/ac/spring-open" are asked for
      Then it is refused with "PublicCommentariesOfTournament.NoSuchTournament"

    Scenario: A tournament on another website is refused
      When the public commentaries of the tournament on "gateballscores.com" at "2026/ac/spring-open" are asked for
      Then it is refused with "PublicCommentariesOfTournament.NoSuchTournament"
