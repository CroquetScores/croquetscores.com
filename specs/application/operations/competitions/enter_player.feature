@postgres
Feature: Entering a tournament's player in one of its competitions

  A manager of the tournament enters its players in its competitions, and the
  account they are signed in to is who entered them. The tournament, the
  competition and the tournament player are each named by their id, and the
  answer is the id the player is given in the competition
  (`domain/tournaments/competition/enter_player`).

  A competition keeps its own players, and knows nothing of who may enter
  them or of the tournament's players, so the application asks the tournament
  first. Only its managers can: anybody else, a scorer among them, is refused
  with `Tournament.NotAManager`. An archived tournament can only be restored,
  and is refused with `Tournament.Archived`. A competition the tournament
  does not have is refused with `Tournament.NoSuchCompetition`, and an
  archived one, which can only be restored, with
  `Tournament.CompetitionArchived`. A tournament player the tournament does
  not have is refused with `Tournament.NoSuchPlayer`, and an archived one,
  who is set aside, with `TournamentPlayer.Archived`. A tournament there is
  not is refused as `EnterPlayer.NoSuchTournament`, and a tournament, a
  competition or a player written as no id could be with the id's own code.
  The tournament says what kind of competition it is, and what the
  competition refuses, a tournament player already in it, or anybody in a
  knockout that has a game, is the competition's to refuse.

  The tournament player's order is the tournament's too, so the application
  tells the competition what it is, and the player entered is given it, or
  the order just after it where a player in the competition already has it.
  The competition's players start in the order the tournament has them in,
  whatever order they are entered in.

  Whoever asks may say a place instead, counted from the first, and the
  player or bye is put in that place in the competition's order, whatever
  the tournament's order says, so that an app that makes a draw of its own
  gets the draw it means. A place past the end of those entered is the
  competition's to refuse (`enter_knockout_player.feature`).

  A bye is entered as a tournament player is, by the tournament player whose
  id's every digit is 0, and is answered with the id in the competition whose
  every digit is 0. The tournament has no such player, and none is asked of
  it: the bye is nobody, so it has no order in the tournament either, and
  the competition puts it last unless a place is said for it. Whether the
  competition can have a bye is the competition's to say, since only a
  knockout has a draw.

  A forgotten account enters nobody, and is refused with `Account.Forgotten`.

  Archiving and moving a tournament's players, and games, are not yet
  operations of their own, so the scenarios make them as the tournament's
  manager would. They run against Postgres, with the application's event
  store and read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the block "Block A"
    And "organiser@example.com" has added the player "Sam Someone"

  Rule: A tournament player entered is kept as a player in the competition

    Scenario: The player entered is one of the competition's players
      When the reader signed in to the account for "organiser@example.com" enters the player "Sam Someone" in "Block A"
      Then the competition "Block A" has the player "Sam Someone"

    Scenario: The answer is the player's id in the competition
      When the reader signed in to the account for "organiser@example.com" enters the player "Sam Someone" in "Block A"
      Then it is answered with the id of the player "Sam Someone" in "Block A"

    Scenario: A player entered is given their place in the tournament's order
      Given "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A"
      When the reader signed in to the account for "organiser@example.com" enters the player "Sam Someone" in "Block A"
      Then the first player of "Block A" is "Sam Someone"

    Scenario: A player moved in the tournament is entered in the place they were moved to
      Given "organiser@example.com" has added the player "Alex Another"
      And the tournament's player "Alex Another" is moved up
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      When the reader signed in to the account for "organiser@example.com" enters the player "Alex Another" in "Block A"
      Then the first player of "Block A" is "Alex Another"

    Scenario: A player whose order the competition already has is entered just after the player who has it
      Given "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has added the player "Pat Player"
      And "organiser@example.com" has added the player "Kim Keeper"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A"
      And "organiser@example.com" has entered the player "Kim Keeper" in "Block A"
      And the competition looked at is "Block A"
      And "Sam Someone" is moved down in the competition
      When the reader signed in to the account for "organiser@example.com" enters the player "Pat Player" in "Block A"
      Then the third player of "Block A" is "Pat Player"

    Scenario: Entering the player is recorded as done by whoever asked
      When the reader signed in to the account for "organiser@example.com" enters the player "Sam Someone" in "Block A"
      Then the last thing the competition "Block A" recorded was caused by the account for "organiser@example.com"

    Scenario: Entering the player is recorded as happening when it was asked for
      When the reader signed in to the account for "organiser@example.com" enters the player "Sam Someone" in "Block A"
      Then the last thing the competition "Block A" recorded happened at "2026-09-26T10:00:00.000Z"

    Scenario: Entering the player records nothing of the tournament
      When the reader signed in to the account for "organiser@example.com" enters the player "Sam Someone" in "Block A"
      Then nothing more is recorded of the tournament

  Rule: What the competition refuses is the competition's to refuse

    Scenario: A tournament player already in the competition is refused as the competition refuses it
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      When the reader signed in to the account for "organiser@example.com" enters the player "Sam Someone" in "Block A"
      Then it is refused with "Competition.PlayerAlreadyEntered"

    Scenario: A player entered in a knockout with a game is refused as the competition refuses them
      Given "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has added the player "Chris Third"
      And "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage"
      And "organiser@example.com" has entered a bye in "Final Stage"
      And "organiser@example.com" has entered a bye in "Final Stage"
      And the competition looked at is "Final Stage"
      And "Sam Someone" has beaten "Alex Another" in the competition
      When the reader signed in to the account for "organiser@example.com" enters the player "Chris Third" in "Final Stage"
      Then it is refused with "Competition.DrawFixed"


  Rule: A bye is entered in a knockout by the tournament player whose every digit is 0

    Background:
      Given "organiser@example.com" has added the knockout "Final Stage"

    Scenario: A bye entered is one of the knockout's players
      When the reader signed in to the account for "organiser@example.com" enters a bye in "Final Stage"
      Then the competition "Final Stage" has 1 bye

    Scenario: The answer is the id in the competition whose every digit is 0
      When the reader signed in to the account for "organiser@example.com" enters a bye in "Final Stage"
      Then it is answered with the id of a bye

    Scenario: A second bye is entered
      Given "organiser@example.com" has entered a bye in "Final Stage"
      When the reader signed in to the account for "organiser@example.com" enters a bye in "Final Stage"
      Then the competition "Final Stage" has 2 byes

    Scenario: A bye is entered after the players there are
      Given "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      When the reader signed in to the account for "organiser@example.com" enters a bye in "Final Stage"
      Then the second player of "Final Stage" is a bye

    Scenario: A bye entered in a block is refused as the competition refuses it
      When the reader signed in to the account for "organiser@example.com" enters a bye in "Block A"
      Then it is refused with "Competition.ByeOutsideKnockout"

    Scenario: A scorer entering a bye is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" enters a bye in "Final Stage"
      Then it is refused with "Tournament.NotAManager"

  Rule: A player or a bye can be entered in a place

    Background:
      Given "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has added the knockout "Final Stage"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage"

    Scenario: A bye entered in a place is kept in that place
      When the reader signed in to the account for "organiser@example.com" enters a bye in the second place of "Final Stage"
      Then the second player of "Final Stage" is a bye

    Scenario: The player who was in the place is kept one place later
      When the reader signed in to the account for "organiser@example.com" enters a bye in the second place of "Final Stage"
      Then the third player of "Final Stage" is "Alex Another"

    Scenario: A player entered in a place is kept there whatever their order in the tournament
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      When the reader signed in to the account for "organiser@example.com" enters the player "Alex Another" in the first place of "Block A"
      Then the first player of "Block A" is "Alex Another"

    Scenario: A place past the end of those entered is refused as the competition refuses it
      When the reader signed in to the account for "organiser@example.com" enters a bye in the fourth place of "Final Stage"
      Then it is refused with "Competition.NoSuchPlace"

  Rule: Only a tournament player there is, and one not archived, can be entered

    Scenario: A tournament player the tournament does not have is refused
      Given the player asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" enters the player asked about in "Block A"
      Then it is refused with "Tournament.NoSuchPlayer"

    Scenario: An archived tournament player is refused
      Given the tournament's player "Sam Someone" has been archived
      When the reader signed in to the account for "organiser@example.com" enters the player "Sam Someone" in "Block A"
      Then it is refused with "TournamentPlayer.Archived"

    Scenario: An archived tournament player is not entered
      Given the tournament's player "Sam Someone" has been archived
      When the reader signed in to the account for "organiser@example.com" enters the player "Sam Someone" in "Block A"
      Then the competition "Block A" has 0 players

    Scenario: A player written as no id could be is refused
      Given the player asked about is written as "tournament-player/nothing"
      When the reader signed in to the account for "organiser@example.com" enters the player asked about in "Block A"
      Then it is refused with "Id.Malformed"

  Rule: Only a competition there is, and one not archived, in a tournament there is and not archived, has a player entered

    Scenario: A competition the tournament does not have is refused
      Given the competition asked about is one the tournament does not have
      When the reader signed in to the account for "organiser@example.com" enters the player "Sam Someone" in "Block A"
      Then it is refused with "Tournament.NoSuchCompetition"

    Scenario: An archived competition is refused
      Given "organiser@example.com" has archived the competition "Block A"
      When the reader signed in to the account for "organiser@example.com" enters the player "Sam Someone" in "Block A (1)"
      Then it is refused with "Tournament.CompetitionArchived"

    Scenario: A competition written as no id could be is refused
      Given the competition asked about is written as "competition/nothing"
      When the reader signed in to the account for "organiser@example.com" enters the player "Sam Someone" in "Block A"
      Then it is refused with "Id.Malformed"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the reader signed in to the account for "organiser@example.com" enters the player "Sam Someone" in "Block A"
      Then it is refused with "Tournament.Archived"

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      When the reader signed in to the account for "organiser@example.com" enters the player "Sam Someone" in "Block A"
      Then it is refused with "EnterPlayer.NoSuchTournament"

    Scenario: A tournament written as no id could be is refused
      Given the tournament asked about is written as "tournament/nothing"
      When the reader signed in to the account for "organiser@example.com" enters the player "Sam Someone" in "Block A"
      Then it is refused with "Id.Malformed"

  Rule: Only a manager of the tournament can ask for this

    Scenario: A reader who does not manage the tournament is refused
      Given "someone@example.com" has an account, confirmed
      When the reader signed in to the account for "someone@example.com" enters the player "Sam Someone" in "Block A"
      Then it is refused with "Tournament.NotAManager"

    Scenario: A scorer of the tournament is refused
      Given "scorer@example.com" has an account, confirmed
      And "scorer@example.com" has been made a scorer of the tournament
      When the reader signed in to the account for "scorer@example.com" enters the player "Sam Someone" in "Block A"
      Then it is refused with "Tournament.NotAManager"

    Scenario: An account written as no account's id is refused
      When the reader signed in to the account written as "account/nothing" enters the player "Sam Someone" in "Block A"
      Then it is refused with "Id.Malformed"

  Rule: A forgotten account enters nobody

    Scenario: A forgotten account is refused
      Given the account for "organiser@example.com" is taken hold of
      And the account for "organiser@example.com" has been forgotten
      When the reader signed in to that account enters the player "Sam Someone" in "Block A"
      Then it is refused with "Account.Forgotten"
