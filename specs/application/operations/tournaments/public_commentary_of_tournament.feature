@postgres
Feature: A commentary on a tournament, for anybody to read

  A commentary's page shows its title, its writer and its comments
  (`commentary.feature` of the TypeScript site). The application answers
  them: the commentary's title; the name its writer is called now, since a
  commentary is one writer's account of the play (`start.feature`); and
  every comment in it that has not been deleted, in the order it was written,
  the first written first, so that it reads from the start as the play did
  (`add_comment.feature`).

  Each comment is answered with what a reader is shown of it: its id, which
  editing or deleting it names; what it says, in Markdown, as it was typed;
  when it was written; and, where it has been edited, when it last was
  (`edit_comment.feature`). The commentary says too whether the reader asking
  is its writer, since only its writer may add, edit or delete a comment, and
  the page offers those only to them. Nobody signed in is nobody's writer.

  A commentary whose writer's account has since been forgotten is not
  answered, as it is not listed (`public_commentaries_of_tournament.feature`):
  every word of it is that account's, under that account's name. It is
  refused as a commentary there is not.

  The page is a section of the tournament's, so the tournament is answered
  with it as its players are (`public_players_of_tournament.feature`): its
  name, where it is found now, and its competitions in use with where each
  is found, which is what the page's section bar leads to. The commentary is
  answered with its id and the tournament's, which a comment added to it
  names, and with where it is found, which is where a comment added, edited
  or deleted on its page leads back to.

  An address no tournament of the website has been found at, or whose
  tournament is archived, is refused as
  `PublicCommentaryOfTournament.NoSuchTournament`, and a slug no commentary
  on the tournament has as `PublicCommentaryOfTournament.NoSuchCommentary`.
  An address the tournament has moved on from still finds it, and it is
  answered with where it is found now.

  A commentary is for anybody to read, so nobody need be signed in to ask. It
  is asked for by the tournament's address on the website being read, as a
  reader's browser names it, and the commentary's slug.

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

  The commentary and its comments are read from the read models alone: the
  read model of a tournament's commentaries keeps its comments
  (`commentaries_by_tournament.feature`), and the read models keep what each
  account is called (`account_names.feature`). The application is given no
  event store to answer it with, so no scenario here takes the events away to
  show it.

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
    And "writer@example.com" has started the commentary "Day one" on "Spring Open"

  Rule: The commentary is answered with its title and its writer

    Scenario: The commentary's title is answered
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the commentary answered is titled "Day one"

    Scenario: The commentary is answered with its writer's name
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the commentary answered is written by "Wren Writer"

    Scenario: The commentary is answered with the name its writer is called now
      Given the new name is given as "Wren Wright"
      And the reader signed in to the account for "writer@example.com" has changed its name
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the commentary answered is written by "Wren Wright"

    Scenario: The commentary is answered with where it is found
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the commentary answered is found at "2026/ac/spring-open/commentaries/day-one"

    Scenario: The commentary is answered with the id it was started with
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the commentary answered has the id "Day one" was started with

    Scenario: The commentary is answered with the id of its tournament
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the commentary answered is of the tournament "Spring Open"

    Scenario: The commentary at the slug asked for is answered, and not another
      Given "writer@example.com" has started the commentary "Day two" on "Spring Open"
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the commentary answered is titled "Day one"

  Rule: Every comment not deleted is answered, the first written first

    Scenario: A commentary with no comments answers none
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then 0 comments are answered

    Scenario: A comment is answered
      Given "writer@example.com" has added the comment "Sam is two hoops up" to "Day one" of "Spring Open"
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the first comment answered is "Sam is two hoops up"

    Scenario: The comments are answered the first written first
      Given "writer@example.com" has added the comment "Sam is two hoops up" to "Day one" of "Spring Open"
      And the moment "2026-09-26T11:00:00Z"
      And "writer@example.com" has added the comment "Alex has pegged out" to "Day one" of "Spring Open"
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the first comment answered is "Sam is two hoops up"
      And the second comment answered is "Alex has pegged out"

    Scenario: An edited comment is answered where it was written
      Given "writer@example.com" has added the comment "Sam is two hoops up" to "Day one" of "Spring Open"
      And the moment "2026-09-26T11:00:00Z"
      And "writer@example.com" has added the comment "Alex has pegged out" to "Day one" of "Spring Open"
      And the moment "2026-09-26T12:00:00Z"
      And "writer@example.com" has edited the comment "Sam is two hoops up" in "Day one" of "Spring Open" to "Sam is three hoops up"
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the first comment answered is "Sam is three hoops up"
      And the second comment answered is "Alex has pegged out"

    Scenario: A deleted comment is not answered
      Given "writer@example.com" has added the comment "Sam is two hoops up" to "Day one" of "Spring Open"
      And "writer@example.com" has deleted the comment "Sam is two hoops up" in "Day one" of "Spring Open"
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then 0 comments are answered

  Rule: Each comment is answered with what a reader is shown of it

    Scenario: A comment is answered with the id it was added with
      Given "writer@example.com" has added the comment "Sam is two hoops up" to "Day one" of "Spring Open"
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the comment "Sam is two hoops up" is answered with the id it was added with

    Scenario: A comment is answered with when it was written
      Given "writer@example.com" has added the comment "Sam is two hoops up" to "Day one" of "Spring Open"
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the comment "Sam is two hoops up" is answered as written at "2026-09-26T10:00:00Z"

    Scenario: A comment never edited is answered as not edited
      Given "writer@example.com" has added the comment "Sam is two hoops up" to "Day one" of "Spring Open"
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the comment "Sam is two hoops up" is answered as not edited

    Scenario: An edited comment is answered with when it was last edited
      Given "writer@example.com" has added the comment "Sam is two hoops up" to "Day one" of "Spring Open"
      And the moment "2026-09-26T11:30:00Z"
      And "writer@example.com" has edited the comment "Sam is two hoops up" in "Day one" of "Spring Open" to "Sam is three hoops up"
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the comment "Sam is three hoops up" is answered as last edited at "2026-09-26T11:30:00Z"

  Rule: The commentary says whether the reader asking is its writer

    Scenario: The commentary's writer asking is told they are its writer
      When the reader signed in to the account for "writer@example.com" asks for the public commentary "day-one" of the tournament at "2026/ac/spring-open"
      Then the commentary answered is written by the reader asking

    Scenario: Somebody else asking is told they are not its writer
      When the reader signed in to the account for "organiser@example.com" asks for the public commentary "day-one" of the tournament at "2026/ac/spring-open"
      Then the commentary answered is not written by the reader asking

    Scenario: Nobody signed in is told they are not its writer
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the commentary answered is not written by the reader asking

  Rule: A commentary whose writer has been forgotten is not answered

    Scenario: A commentary started by an account since forgotten is refused
      Given the account for "writer@example.com" has been forgotten
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicCommentaryOfTournament.NoSuchCommentary"

    Scenario: Another writer's commentary is answered beside a forgotten account's
      Given "someone@example.com" has an account, confirmed, called "Sam Someone"
      And "someone@example.com" has started the commentary "Day two" on "Spring Open"
      And the account for "someone@example.com" has been forgotten
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the commentary answered is written by "Wren Writer"

  Rule: The tournament is answered as its page's section bar shows it

    Scenario: The tournament's name is answered
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the tournament answered is called "Spring Open"

    Scenario: The tournament's subtitle is answered
      Given the tournament has been given the subtitle "Lunch is at **noon**"
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the tournament answered has the subtitle "Lunch is at **noon**"

    Scenario: A tournament with no subtitle is answered with none
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the tournament answered has no subtitle

    Scenario: The tournament's manager notes are answered with when each last changed
      Given "organiser@example.com" has added the manager note "Lunch is at noon" to "Spring Open"
      And the moment "2026-09-26T11:00:00Z"
      And "organiser@example.com" has edited the manager note "Lunch is at noon" of "Spring Open" to "Lunch is at one"
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the first manager note of the tournament answered last changed at "2026-09-26T11:00:00Z"

    Scenario: The tournament's commentaries are answered with when each last changed
      Given the moment "2026-09-26T11:00:00Z"
      And "writer@example.com" has added the comment "Sam is two hoops up" to "Day one" of "Spring Open"
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the first commentary of the tournament answered last changed at "2026-09-26T11:00:00Z"

    Scenario: A competition is answered with where it is found
      Given "organiser@example.com" has added the block "Block A"
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the competition "Block A" is answered as found at "2026/ac/spring-open/competitions/block-a"

    Scenario: A tournament found at its old address is answered with where it is found now
      Given the tournament has been moved to the sport "gc"
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the tournament answered is found at "2026/gc/spring-open"

    Scenario: A commentary of a tournament found at its old address is found at its address now
      Given the tournament has been moved to the sport "gc"
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the commentary answered is found at "2026/gc/spring-open/commentaries/day-one"

    Scenario: A tournament played by players is answered as not played by teams
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then the tournament of the commentary answered is not played by teams

    Scenario: A tournament played by teams is answered as played by teams
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "writer@example.com" has started the commentary "Day one" on "Spring Tests"
      When the public commentary "day-one" of the tournament at "2026/ac/spring-tests" is asked for
      Then the tournament of the commentary answered is played by teams

  Rule: An address with no commentary a reader is sent to is refused

    Scenario: A slug no commentary on the tournament has is refused
      When the public commentary "day-two" of the tournament at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicCommentaryOfTournament.NoSuchCommentary"

    Scenario: Another tournament's commentary is refused at its slug
      Given "organiser@example.com" has created the tournament "Autumn Open"
      When the public commentary "day-one" of the tournament at "2026/ac/autumn-open" is asked for
      Then it is refused with "PublicCommentaryOfTournament.NoSuchCommentary"

    Scenario: An address no tournament has been found at is refused
      When the public commentary "day-one" of the tournament at "2026/ac/autumn-open" is asked for
      Then it is refused with "PublicCommentaryOfTournament.NoSuchTournament"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the public commentary "day-one" of the tournament at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicCommentaryOfTournament.NoSuchTournament"

    Scenario: A tournament on another website is refused
      When the public commentary "day-one" of the tournament on "gateballscores.com" at "2026/ac/spring-open" is asked for
      Then it is refused with "PublicCommentaryOfTournament.NoSuchTournament"
