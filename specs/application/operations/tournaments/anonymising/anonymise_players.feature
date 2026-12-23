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

  What people wrote of a tournament, its commentaries' titles and comments and
  its manager notes, has every name an anonymised player had taken out of it
  wherever it is written out whole, as the events are rewritten
  (`infrastructure/player_event_anonymising.feature`). The person may be named
  in writing of a tournament they did not play in too, so the administrator
  may also choose commentaries and notes, each named by its id, as the search
  found them (`players_to_anonymise.feature`), with the name to take out of
  them, which is what was searched for. Wherever a commentary chosen, its
  title and every comment it ever had, or a note chosen, its title and what it
  says, writes that name out whole, as the search finds it, it is written as
  "Anonymised Player" followed by the uuid in the anonymising's own id, so
  that everything one anonymising took the name out of names the person the
  same way. That is done as for writing of a player's tournament: in the
  events and in the writing as it is read, the slug made from a title
  included, with titles and slugs kept apart from the tournament's others, and
  what the new name makes too long cut to the longest it may be. The name
  itself is kept nowhere: not in the events, and not in the record of the
  anonymising, which names the commentaries and notes chosen and not what was
  taken out of them.

  What the import keeps of the old sites, in the tables whose names begin with
  "import", is never touched (`AI.md` §9). Nor is a copy made before: a
  backup, or the history of the repository the tournaments are copied to.

  Only an administrator can ask: anybody else, a manager of the tournament
  among them, is refused with `Account.NotAnAdministrator`, before any
  tournament is looked for. A request that chooses no player, commentary or
  note is refused with `Request.Invalid` and the rule
  `AnonymisePlayers.NobodyChosen`. One that chooses a commentary or a note
  with no name to take out, or a name of nothing but spaces, is refused with
  `Request.Invalid` and the rule `AnonymisePlayers.NameMissing`. A commentary
  there is not is refused as `AnonymisePlayers.NoSuchCommentary`, and a note
  as `AnonymisePlayers.NoSuchNote`, and nothing is done. A tournament
  there is not is refused as `AnonymisePlayers.NoSuchTournament`, and a player,
  a team or a team's player it does not have is refused as the tournament
  refuses it. The players chosen are anonymised together, in one transaction,
  or none of them is: a request with one player that cannot be found anonymises
  nobody, rather than leaving the administrator to work out which were done,
  and takes the name out of no commentary or note.
  A player anonymised already is not refused, and nothing more is recorded of
  them.

  A doubles pair may be chosen with one of its sides, the one that is the
  person, so that only that side is anonymised and the partner keeps their
  name (`domain/tournaments/tournament/anonymise_player`); chosen without one,
  it is anonymised whole. A side of a player whose name is not a pair's is
  refused as the tournament refuses it, with `Tournament.NotAPair`, and a side
  of a team's player with `AnonymisePlayers.NotAPair`, since a team's players
  are never pairs.

  Each anonymising carries a comment, which is where the administrator pastes
  the email that asked for it, so that why it was done, and who asked, is
  kept with what was done. The comment names the person, so it is never put
  in a tournament's events, which are copied to the public repository: an
  anonymising is kept as a record of its own, with the comment, the players
  chosen, the administrator and the moment
  (`domain/anonymisings/anonymising/record`), in the same transaction as the
  tournaments, so that it is kept if and only if they are changed. A request
  anonymising only players anonymised already still keeps a record, since it
  was asked for. A comment that is missing, or is nothing but spaces and line
  breaks, is refused with `Request.Invalid` and the rule
  `AnonymisePlayers.CommentMissing`; one longer than 20000 characters, with
  the rule `AnonymisePlayers.CommentTooLong`, which leaves room for an email
  and the messages before it.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-12-14T10:00:00Z"
    And the comment given is "Please take my name off the site. Sam Someone"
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
      When the public players of the tournament at "2026/ac/spring-open" are asked for once anonymised
      Then a player answered is the anonymous name of the player who was "Sam Someone"

    Scenario: The player's page is found at the anonymous slug
      When the public players of the tournament at "2026/ac/spring-open" are asked for once anonymised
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

  Rule: Each anonymising is kept as a record of its own, with its comment

    Scenario: Anonymising keeps a record
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then 1 anonymising is recorded

    Scenario: The record keeps the comment
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the last anonymising recorded has the comment "Please take my name off the site. Sam Someone"

    Scenario: The record keeps the player chosen
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the last anonymising recorded chose "Sam Someone" of "Spring Open"

    Scenario: The record keeps a team's player chosen
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Test Series"
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the player "Sam Someone" to the team
      And the team's player "Sam Someone" of "Australia" in "Test Series" is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the last anonymising recorded chose the team's player "Sam Someone" of "Australia" in "Test Series"

    Scenario: The record is caused by the administrator
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the last anonymising recorded was caused by the account for "admin@example.com"

    Scenario: The record happened at the moment asked
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the last anonymising recorded happened at "2026-12-14T10:00:00Z"

    Scenario: The comment is not in the tournament's events
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      And the reader signed in to the account for "admin@example.com" has anonymised the players chosen
      When the reader signed in to the account for "admin@example.com" reads the events of "Spring Open"
      Then no event answered holds "Please take my name off the site"

    Scenario: Anonymising players anonymised already keeps another record
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      And the reader signed in to the account for "admin@example.com" has anonymised the players chosen
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then 2 anonymisings are recorded

    Scenario: A missing comment is refused
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      And the comment given is ""
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then it is refused with "Request.Invalid"

    Scenario: A missing comment breaks the rule about the comment
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      And the comment given is ""
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the first rule broken is "AnonymisePlayers.CommentMissing"

    Scenario: A comment of nothing but spaces breaks the rule about the comment
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      And the comment given is "   "
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the first rule broken is "AnonymisePlayers.CommentMissing"

    Scenario: A missing comment anonymises nobody
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      And the comment given is ""
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the player "Sam Someone" of "Spring Open" is not anonymised

    Scenario: A comment of 20000 characters is kept
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      And the comment given is 20000 characters long
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then it is not refused

    Scenario: A comment longer than 20000 characters breaks the rule about its length
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      And the comment given is 20001 characters long
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the first rule broken is "AnonymisePlayers.CommentTooLong"

    Scenario: An anonymising refused for the comment keeps no record
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      And the comment given is ""
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then no anonymising is recorded

    Scenario: An anonymising refused to a manager keeps no record
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      When the reader signed in to the account for "organiser@example.com" anonymises the players chosen
      Then no anonymising is recorded

    Scenario: An anonymising with one player that cannot be found keeps no record
      Given "Sam Someone" of "Spring Open" is chosen to be anonymised
      And a player "Spring Open" does not have is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then no anonymising is recorded

  Rule: A pair chosen with one of its sides keeps the other's name

    Background:
      Given "organiser@example.com" has added the player "Sam Someone & Chris Partner"

    Scenario: A pair chosen with its first side keeps its second
      Given the first side of "Sam Someone & Chris Partner" of "Spring Open" is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the pair that was "Sam Someone & Chris Partner" in "Spring Open" keeps the partner "Chris Partner"

    Scenario: A pair chosen with its second side keeps its first
      Given the second side of "Sam Someone & Chris Partner" of "Spring Open" is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the pair that was "Sam Someone & Chris Partner" in "Spring Open" keeps the partner "Sam Someone"

    Scenario: A pair chosen without a side is anonymised whole
      Given "Sam Someone & Chris Partner" of "Spring Open" is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the pair that was "Sam Someone & Chris Partner" in "Spring Open" is called by its id alone

    Scenario: The tournament's events do not hold the anonymised side's name with the partner's
      Given the first side of "Sam Someone & Chris Partner" of "Spring Open" is chosen to be anonymised
      And the reader signed in to the account for "admin@example.com" has anonymised the players chosen
      When the reader signed in to the account for "admin@example.com" reads the events of "Spring Open"
      Then no event answered holds "Sam Someone & Chris Partner"

    Scenario: A side of a player who is not a pair is refused
      Given the first side of "Alex Another" of "Spring Open" is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then it is refused with "Tournament.NotAPair"

    Scenario: A side of a team's player is refused
      Given the tournament is to be played as "Teams"
      And "organiser@example.com" has created the tournament "Test Series"
      And "organiser@example.com" has added the team "Australia"
      And "organiser@example.com" has added the player "Sam Someone" to the team
      And the first side of the team's player "Sam Someone" of "Australia" in "Test Series" is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then it is refused with "AnonymisePlayers.NotAPair"

  Rule: The name is taken out of the commentaries and notes chosen

    Background:
      Given the name to take out is "Alan Honey"

    Scenario: A comment of a commentary chosen names the anonymous name instead
      Given "organiser@example.com" has started the commentary "Day one" on "Spring Open"
      And "organiser@example.com" has added the comment "Alan Honey won the final" to "Day one" of "Spring Open"
      And the commentary "Day one" of "Spring Open" is chosen to have the name taken out
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the comments of the commentary first called "Day one" of "Spring Open" say "{name} won the final", where {name} is the last anonymising's anonymous name

    Scenario: The title of a commentary chosen names the anonymous name instead
      Given "organiser@example.com" has started the commentary "Alan Honey v John Levick" on "Spring Open"
      And the commentary "Alan Honey v John Levick" of "Spring Open" is chosen to have the name taken out
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the commentary first called "Alan Honey v John Levick" of "Spring Open" is called "{name} v John Levick", where {name} is the last anonymising's anonymous name

    Scenario: A commentary chosen is found at a slug without the name
      Given "organiser@example.com" has started the commentary "Alan Honey v John Levick" on "Spring Open"
      And the commentary "Alan Honey v John Levick" of "Spring Open" is chosen to have the name taken out
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the commentary first called "Alan Honey v John Levick" of "Spring Open" is found at "{slug}-v-john-levick", where {slug} is the last anonymising's anonymous slug

    Scenario: A comment deleted from a commentary chosen has the name taken out of its events
      Given "organiser@example.com" has started the commentary "Day one" on "Spring Open"
      And "organiser@example.com" has added the comment "Alan Honey won the final" to "Day one" of "Spring Open"
      And "organiser@example.com" has deleted the comment "Alan Honey won the final" in "Day one" of "Spring Open"
      And the commentary "Day one" of "Spring Open" is chosen to have the name taken out
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then no event kept holds "Alan Honey"

    Scenario: The title and what a note chosen says name the anonymous name instead
      Given the manager note is to say "Alan Honey won the final."
      And "organiser@example.com" has added the manager note "Alan Honey" to "Spring Open"
      And the note "Alan Honey" of "Spring Open" is chosen to have the name taken out
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the note first called "Alan Honey" of "Spring Open" is called "{name}" and says "{name} won the final.", where {name} is the last anonymising's anonymous name

    Scenario: Everything one anonymising takes the name out of names the person the same way
      Given "organiser@example.com" has started the commentary "Alan Honey v John Levick" on "Spring Open"
      And the manager note is to say "Alan Honey won the final."
      And "organiser@example.com" has added the manager note "Prizes" to "Spring Open"
      And the commentary "Alan Honey v John Levick" of "Spring Open" is chosen to have the name taken out
      And the note "Prizes" of "Spring Open" is chosen to have the name taken out
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the note first called "Prizes" of "Spring Open" is called "Prizes" and says "{name} won the final.", where {name} is the last anonymising's anonymous name
      And the commentary first called "Alan Honey v John Levick" of "Spring Open" is called "{name} v John Levick", where {name} is the last anonymising's anonymous name

    Scenario: A commentary not chosen keeps the name
      Given "organiser@example.com" has started the commentary "Alan Honey v John Levick" on "Spring Open"
      And "organiser@example.com" has started the commentary "Alan Honey wins" on "Spring Open"
      And the commentary "Alan Honey v John Levick" of "Spring Open" is chosen to have the name taken out
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the commentary first called "Alan Honey wins" of "Spring Open" is called "Alan Honey wins"

    Scenario: A commentary chosen with no player is not refused
      Given "organiser@example.com" has started the commentary "Alan Honey v John Levick" on "Spring Open"
      And the commentary "Alan Honey v John Levick" of "Spring Open" is chosen to have the name taken out
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then it is not refused

    Scenario: The name is kept in no event
      Given "organiser@example.com" has started the commentary "Alan Honey v John Levick" on "Spring Open"
      And the commentary "Alan Honey v John Levick" of "Spring Open" is chosen to have the name taken out
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then no event kept holds "Alan Honey"

    Scenario: The record keeps the commentary chosen
      Given "organiser@example.com" has started the commentary "Alan Honey v John Levick" on "Spring Open"
      And the commentary "Alan Honey v John Levick" of "Spring Open" is chosen to have the name taken out
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the last anonymising recorded chose the commentary first called "Alan Honey v John Levick" of "Spring Open"

    Scenario: The record keeps the note chosen
      Given the manager note is to say "Alan Honey won the final."
      And "organiser@example.com" has added the manager note "Prizes" to "Spring Open"
      And the note "Prizes" of "Spring Open" is chosen to have the name taken out
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the last anonymising recorded chose the note first called "Prizes" of "Spring Open"

    Scenario: A commentary chosen with no name to take out is refused
      Given "organiser@example.com" has started the commentary "Alan Honey v John Levick" on "Spring Open"
      And the commentary "Alan Honey v John Levick" of "Spring Open" is chosen to have the name taken out
      And the name to take out is " "
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then it is refused with "Request.Invalid"
      And the first rule broken is "AnonymisePlayers.NameMissing"

    Scenario: A commentary there is not is refused
      Given a commentary there is not is chosen to have the name taken out
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then it is refused with "AnonymisePlayers.NoSuchCommentary"

    Scenario: A note there is not is refused
      Given a note there is not is chosen to have the name taken out
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then it is refused with "AnonymisePlayers.NoSuchNote"

    Scenario: A request with a commentary that cannot be found takes the name out of nothing
      Given "organiser@example.com" has started the commentary "Alan Honey v John Levick" on "Spring Open"
      And the commentary "Alan Honey v John Levick" of "Spring Open" is chosen to have the name taken out
      And a commentary there is not is chosen to have the name taken out
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the commentary first called "Alan Honey v John Levick" of "Spring Open" is called "Alan Honey v John Levick"

    Scenario: A request with a player that cannot be found takes the name out of nothing
      Given "organiser@example.com" has started the commentary "Alan Honey v John Levick" on "Spring Open"
      And the commentary "Alan Honey v John Levick" of "Spring Open" is chosen to have the name taken out
      And a player "Spring Open" does not have is chosen to be anonymised
      When the reader signed in to the account for "admin@example.com" anonymises the players chosen
      Then the commentary first called "Alan Honey v John Levick" of "Spring Open" is called "Alan Honey v John Levick"
