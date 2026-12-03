@postgres
Feature: Starting a commentary on a tournament

  Any reader signed in to an account can start a commentary on a tournament,
  and the account they are signed in to is who started it. Commentary is for
  anybody with something to say about the play, so they need not manage the
  tournament, score it, or be known to it at all
  (`domain/tournaments/tournament/write_commentary`). The tournament is named
  by its id; one there is not is refused as
  `StartCommentary.NoSuchTournament`. The commentary is given a new id, and
  the answer is that id. It is kept in a stream of its own, naming the
  tournament it is on and the account as its writer, the only account that may
  write in it (`domain/tournaments/commentary/start`); nothing is recorded of
  the tournament's.

  The commentary's title is asked its own rules on the way in, and kept as it
  was typed (`domain/tournaments/value_objects/commentary_title.feature`); a
  request that breaks one is refused with `Request.Invalid` and the first rule
  it breaks. What the commentary asks of itself, a title no other commentary
  on the tournament has, however capitalised, and a slug unlike every other's,
  is the commentary's to refuse, and it is told the others' titles and slugs
  from the read model of a tournament's commentaries
  (`infrastructure/commentaries_by_tournament.feature`). That the tournament
  is not archived is the tournament's to refuse.

  A commentary whose writer's account has been forgotten is shown to nobody
  (`PublicCommentariesOfTournament.feature` of the TypeScript site, not yet in
  Rust), but it is still the tournament's, and keeps its title and its slug.
  So its title is still refused to a new commentary, and its slug is still
  taken. A new commentary given that slug would be found by every link kept to
  the forgotten one, and a reader following one would read somebody else's
  words under an address they had been given for another's.

  A forgotten account starts nothing, and is refused with `Account.Forgotten`.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And "writer@example.com" has an account, confirmed

  Rule: A sound commentary is started and kept

    Scenario: The commentary is one of the tournament's commentaries
      When the reader signed in to the account for "writer@example.com" starts the commentary "Day one" on "Spring Open"
      Then the tournament "Spring Open" has the commentary "Day one"

    Scenario: The answer is the commentary's id
      When the reader signed in to the account for "writer@example.com" starts the commentary "Day one" on "Spring Open"
      Then it is answered with the id of the tournament's commentary "Day one"

    Scenario: The commentary is given its slug by the tournament
      When the reader signed in to the account for "writer@example.com" starts the commentary "Day one" on "Spring Open"
      Then the commentary "Day one" of "Spring Open" is found at "day-one"

    Scenario: The commentary's title is kept as it was typed, HTML and all
      When the reader signed in to the account for "writer@example.com" starts the commentary "Day <b>one</b>" on "Spring Open"
      Then the tournament "Spring Open" has the commentary "Day <b>one</b>"

    Scenario: The commentary's writer is whoever asked
      When the reader signed in to the account for "writer@example.com" starts the commentary "Day one" on "Spring Open"
      Then the writer of the commentary "Day one" of "Spring Open" is the account for "writer@example.com"

    Scenario: Starting the commentary is recorded as done by whoever asked
      When the reader signed in to the account for "writer@example.com" starts the commentary "Day one" on "Spring Open"
      Then the last thing the commentary "Day one" of "Spring Open" recorded was caused by the account for "writer@example.com"

  Rule: Any reader signed in can start a commentary

    Scenario: A manager of the tournament can start a commentary
      When the reader signed in to the account for "organiser@example.com" starts the commentary "Day one" on "Spring Open"
      Then the tournament "Spring Open" has the commentary "Day one"

    Scenario: A reader the tournament does not know can start a commentary
      When the reader signed in to the account for "writer@example.com" starts the commentary "Day one" on "Spring Open"
      Then the tournament "Spring Open" has the commentary "Day one"

  Rule: The title must break none of its own rules

    Scenario: A missing title is refused for it
      When the reader signed in to the account for "writer@example.com" starts the commentary "" on "Spring Open"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "CommentaryTitle.Missing"

    Scenario: A title longer than 100 characters is refused for it
      When the reader signed in to the account for "writer@example.com" starts a commentary with a title of 101 characters on "Spring Open"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "CommentaryTitle.TooLong"

    Scenario: A title with no letter or digit is refused for it
      When the reader signed in to the account for "writer@example.com" starts the commentary "???" on "Spring Open"
      Then it is refused with "Request.Invalid"
      And the first rule broken is "CommentaryTitle.NoLetterOrDigit"

    Scenario: A commentary that breaks a rule is not started
      When the reader signed in to the account for "writer@example.com" starts the commentary "" on "Spring Open"
      Then the tournament "Spring Open" has no commentaries

  Rule: A title another commentary has is the commentary's to refuse, and an archived tournament the tournament's

    Scenario: A title another commentary has is refused as the commentary refuses it
      Given "writer@example.com" has started the commentary "Day one" on "Spring Open"
      When the reader signed in to the account for "organiser@example.com" starts the commentary "DAY ONE" on "Spring Open"
      Then it is refused with "Commentary.TitleTaken"

    Scenario: Starting a commentary on an archived tournament is refused as the tournament refuses it
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "writer@example.com" starts the commentary "Day one" on "Spring Open"
      Then it is refused with "Tournament.Archived"

  Rule: Of two commentaries given one title at once, the second is refused as any other would be

    Which titles a tournament's commentaries have taken is read from the read
    model of them, and nothing is written to the tournament as a commentary is
    started. So two asked for at the same moment would each read a title as
    free, and the second's would then be refused by the table rather than by
    the commentary, as a fault rather than an answer. Asking which titles are
    taken holds every other asking for the tournament's until the first is
    kept, so that the second reads the title the first took, and is refused
    as `Commentary.TitleTaken`, as it would have been a moment later.

    Scenario: Of two commentaries started at once with one title, one is started
      Given the reader signed in to the account for "writer@example.com" is to start the commentary "Day one" on "Spring Open"
      And the reader signed in to the account for "organiser@example.com" is to start the commentary "Day one" on "Spring Open"
      When both are asked for at once
      Then one of them is answered

    Scenario: Of two commentaries started at once with one title, the other is refused
      Given the reader signed in to the account for "writer@example.com" is to start the commentary "Day one" on "Spring Open"
      And the reader signed in to the account for "organiser@example.com" is to start the commentary "Day one" on "Spring Open"
      When both are asked for at once
      Then one of them is refused with "Commentary.TitleTaken"

    Scenario: A commentary started with a title another is changed to at once is refused, or the change is
      Given "writer@example.com" has started the commentary "Day one" on "Spring Open"
      And the reader signed in to the account for "writer@example.com" is to change the title of "Day one" of "Spring Open" to "Day 1"
      And the reader signed in to the account for "organiser@example.com" is to start the commentary "Day 1" on "Spring Open"
      When both are asked for at once
      Then one of them is refused with "Commentary.TitleTaken"

  Rule: A forgotten writer's commentary keeps its title and its slug

    Scenario: A title a forgotten writer's commentary has is refused
      Given "someone@example.com" has an account, confirmed
      And "someone@example.com" has started the commentary "Day one" on "Spring Open"
      And the account for "someone@example.com" is taken hold of
      And the account for "someone@example.com" has been forgotten
      When the reader signed in to the account for "writer@example.com" starts the commentary "Day one" on "Spring Open"
      Then it is refused with "Commentary.TitleTaken"

    Scenario: A slug a forgotten writer's commentary has is followed by "-01"
      Given "someone@example.com" has an account, confirmed
      And "someone@example.com" has started the commentary "Böck Cup" on "Spring Open"
      And the account for "someone@example.com" is taken hold of
      And the account for "someone@example.com" has been forgotten
      When the reader signed in to the account for "writer@example.com" starts the commentary "Bock Cup" on "Spring Open"
      Then the commentary "Bock Cup" of "Spring Open" is found at "bock-cup-01"

  Rule: Only a tournament there is can have a commentary started

    Scenario: Starting a commentary on a tournament there is not is refused
      When the reader signed in to the account for "writer@example.com" starts the commentary "Day one" on a tournament there is not
      Then it is refused with "StartCommentary.NoSuchTournament"

  Rule: A forgotten account starts nothing

    Scenario: A forgotten account is refused
      Given the account for "writer@example.com" is taken hold of
      And the account for "writer@example.com" has been forgotten
      When the reader signed in to that account starts the commentary "Day one" on "Spring Open"
      Then it is refused with "Account.Forgotten"
