@postgres
Feature: Anonymising a player in every tournament they played in

  A person who played in tournaments may ask for their name to be taken off
  the site. Each tournament knows its players by an id of its own, and nothing
  says that a player of one tournament is the same person as a player of
  another, nor that two players of the same name are one person. So the site
  does not guess: the administrator chooses the players to anonymise, each
  named by their tournament and their id, or by their tournament, their team
  and their id, and every one chosen is anonymised as the tournament does it
  (`domain/tournaments/tournament/anonymise_player`,
  `domain/tournaments/tournament/anonymise_team_player`). Whether the request
  came from the person, or from somebody they asked, is for the administrator
  to have settled before choosing; nothing here can tell.

  The games stay as they were, with their scores and their winners, and so do
  the other players' records, since each game was played against somebody
  else. What changes is the name the anonymised player is shown by, which is
  what the read models are told, and what every page and every list of games
  then shows. A tournament's earlier events are rewritten in the same
  transaction, so that the events read back hold the anonymous name and not
  the person's (`infrastructure/player_event_anonymising.feature`), and a
  tournament changed this way has something new kept of it, so that whatever
  copies tournaments elsewhere copies it again
  (`tournament_fingerprints.feature`).

  What people wrote, in commentaries, comments and manager notes, is not a
  player's name kept as one, and is left as it was written: where it names the
  player, it is edited as anything else written there is. What the import
  keeps of the old sites, in the tables whose names begin with "import", is
  never touched (`AI.md` §9). Nor is a copy made before: a backup, or the
  history of the repository the tournaments are copied to.

  Only an administrator can ask: anybody else, a manager of the tournament
  among them, is refused with `Account.NotAnAdministrator`, before any
  tournament is looked for. A request that chooses nobody is refused with
  `Request.Invalid` and the rule `AnonymisePlayers.NobodyChosen`. A tournament
  there is not is refused as `AnonymisePlayers.NoSuchTournament`, and a player,
  a team or a team's player it does not have is refused as the tournament
  refuses it. The players chosen are anonymised together, in one transaction,
  or none of them is: a request with one player that cannot be found anonymises
  nobody, rather than leaving the administrator to work out which were done.
  A player anonymised already is not refused, and nothing more is recorded of
  them.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-12-14T10:00:00Z"
    And "admin@example.com" has an account, confirmed
    And "admin@example.com" has been given the role "Administrator"
    And "organiser@example.com" has an account, confirmed
    And the tournament is to start at "2026-10-03T00:00:00Z"
    And the tournament is to finish at "2026-10-05T00:00:00Z"
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone"
    And "organiser@example.com" has added the player "Alex Another"
    And "organiser@example.com" has added the block "Block A"
    And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
    And "organiser@example.com" has entered the player "Alex Another" in "Block A"
    And "organiser@example.com" has added the game of "Sam Someone" beating "Alex Another" 26 to 17 in "Block A"

  Rule: Only an administrator may anonymise a player

    Scenario: An administrator anonymises a player
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then it is not refused

    Scenario: A manager of the tournament is refused
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      When the reader signed in to the account for "organiser@example.com" anonymises the players chosen
      Then it is refused with "Account.NotAnAdministrator"

    Scenario: A manager of the tournament anonymises nobody
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      When the reader signed in to the account for "organiser@example.com" anonymises the players chosen
      Then the player "Sam Someone" of "Spring Open" is not anonymised

    Scenario: A reader who is not an administrator is refused before the tournament is looked for
      Given "reader@example.com" has an account, confirmed
      And a player of a tournament there is not is chosen to be anonymised
      When the reader signed in to the account for "reader@example.com" anonymises the players chosen
      Then it is refused with "Account.NotAnAdministrator"

    Scenario: Anonymising is recorded as done by the administrator
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the last thing the tournament recorded was caused by the account for "admin@example.com"

  Rule: The read models show the anonymous name

    Background:
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      And the reader signed in to the account for "admin@example.com" has anonymised the players chosen

    Scenario: The tournament's players are listed with the anonymous name
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player who was "Sam Someone" is answered by their anonymous name

    Scenario: The tournament's players are not listed with the player's name
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Sam Someone" is not answered

    Scenario: The tournament's public players are listed with the anonymous name
      When the public players of the tournament at "2026/ac/spring-open" are asked for
      Then the first player answered is the anonymous name of the player who was "Sam Someone"

    Scenario: The player's page is found at the anonymous slug
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player who was "Sam Someone" is answered as found at their anonymous slug

    Scenario: The player is not found by their name
      When the players of the website are searched for "someone"
      Then the player "Sam Someone" is not found

    Scenario: The tournament's events do not hold the player's name
      When the reader signed in to the account for "admin@example.com" reads the events of "Spring Open"
      Then no event answered holds "Sam Someone"

    Scenario: The tournament's events record the anonymising last
      When the reader signed in to the account for "admin@example.com" reads the events of "Spring Open"
      Then the last event answered is a "tournament-player-anonymised"

    Scenario: The tournament is copied again
      Given the fingerprints of the tournaments have been asked for
      And "Alex Another" of "Spring Open" is chosen to be anonymised
      And the reader signed in to the account for "admin@example.com" has anonymised the players chosen
      When the fingerprints of the tournaments are asked for
      Then the fingerprint of "Spring Open" has changed

  Rule: Results and the other players' records stay as they were

    Background:
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      And the reader signed in to the account for "admin@example.com" has anonymised the players chosen

    Scenario: The game is won by the anonymised player
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the first game answered is won by the player who was "Sam Someone"

    Scenario: The game is lost by the other player
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the first game answered is lost by "Alex Another"

    Scenario: The game keeps its scores
      When the reader signed in to the account for "organiser@example.com" lists the games of "Block A"
      Then the first game answered is kept as "26" to "17"

    Scenario: The other player keeps their name
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player "Alex Another" is answered

    Scenario: The anonymised player is still in the competition
      When the reader signed in to the account for "organiser@example.com" lists the tournament's players
      Then the player who was "Sam Someone" is answered in the competition "Block A"

    Scenario: The tournament keeps its name
      When the reader signed in to the account for "admin@example.com" reads the events of "Spring Open"
      Then the events answered are of the tournament called "Spring Open"

  Rule: Every player chosen is anonymised, in whichever tournament, and nobody else

    Background:
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the player "Sam Someone"

    Scenario: A player is anonymised in each tournament they are chosen in
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      And "Sam Someone" of "Autumn Open" is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the player "Sam Someone" of "Autumn Open" is anonymised

    Scenario: A player of the same name in a tournament not chosen keeps their name
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the player "Sam Someone" of "Autumn Open" is not anonymised

    Scenario: A pair made from the player keeps its name unless it is chosen
      Given "organiser@example.com" has added the player "Alex Another"
      And "organiser@example.com" has paired the players "Sam Someone" and "Alex Another"
      And "Sam Someone" of "Autumn Open" is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the pair "Sam Someone & Alex Another" of "Autumn Open" is not anonymised

    Scenario: A player of a team is anonymised
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Test Series"
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the player "Sam Someone" to the team
      And the team's player "Sam Someone" of "Australia" in "Test Series" is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the team's player "Sam Someone" of "Australia" in "Test Series" is anonymised

    Scenario: An archived player is anonymised
      Given "organiser@example.com" has archived the player "Sam Someone"
      And "Sam Someone" of "Autumn Open" is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the player "Sam Someone" of "Autumn Open" is anonymised

    Scenario: A player of an archived tournament is anonymised
      Given "organiser@example.com" has archived the tournament "Autumn Open"
      And "Sam Someone" of "Autumn Open" is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the player "Sam Someone" of "Autumn Open" is anonymised

    Scenario: A player anonymised already is not refused
      Given "Sam Someone" of "Autumn Open" is chosen to be anonymised
      And the reader signed in to the account for "admin@example.com" has anonymised the players chosen
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then it is not refused

    Scenario: A player anonymised already has nothing more recorded
      Given "Sam Someone" of "Autumn Open" is chosen to be anonymised
      And the reader signed in to the account for "admin@example.com" has anonymised the players chosen
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then nothing more is recorded of the tournament

  Rule: The players chosen are anonymised together, or none of them is

    Scenario: A request that chooses nobody is refused
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then it is refused with "Request.Invalid"

    Scenario: A request that chooses nobody breaks the rule about choosing
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the first rule broken is "AnonymisePlayers.NobodyChosen"

    Scenario: A tournament there is not is refused
      Given a player of a tournament there is not is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then it is refused with "AnonymisePlayers.NoSuchTournament"

    Scenario: A player the tournament does not have is refused
      Given a player "Spring Open" does not have is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then it is refused with "Tournament.NoSuchPlayer"

    Scenario: A request with one player that cannot be found anonymises nobody
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      And a player "Spring Open" does not have is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the player "Sam Someone" of "Spring Open" is not anonymised

    Scenario: A request with one player that cannot be found rewrites no event
      Given every event is noted
      And "Sam Someone" of "Spring Open" is chosen to be anonymised
      And a player "Spring Open" does not have is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then every event is kept exactly as it was noted
