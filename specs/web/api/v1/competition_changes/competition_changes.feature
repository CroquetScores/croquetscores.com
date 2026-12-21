@postgres
Feature: A competition is changed, made another kind, and has what its players carry forward said, through the API

  A manager of a tournament, or an app with their key, changes one of its
  competitions, makes it another kind, and says what a player carries forward
  into it; and a reader is offered the names the website's competitions have,
  for the dialog that adds one to suggest from. A tournament, a competition and
  a player are named in the address by the part of their ids after the slash.
  A change is answered `204`.

  What the tournament refuses is answered with its code, as the API answers
  any refusal (`errors.feature`), and so is what breaks a rule. A change is
  asked for as `writer.feature` says of every change. The names are answered
  for the key sent, which may be one made only to read, or, where none is
  sent, for the reader signed in, and to nobody else, so they are not to be
  kept.

  Each was at `/api/site`, where the website's pages called it and a key did
  not stand in for the session. It is no longer there, so that there is one
  address for it to be at.

  No browser is needed: these scenarios send plain requests.

  Background:
    Given a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "scorer@example.com" has an account, confirmed, called "Sue Scorer"
    And "reader@example.com" has an account, confirmed, called "Rae Reader"
    And "organiser@example.com" has created the tournament "Spring Open"
    And "organiser@example.com" has made "scorer@example.com" a scorer of "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
    And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
    And "organiser@example.com" has added the block "Block A" to "Spring Open"
    And "organiser@example.com" has added the block "Block B" to "Spring Open"
    And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
    And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"

  Rule: A reader is offered the names the website's competitions have, for the dialog to suggest from

    The names of competitions in tournaments that are not archived, each once,
    less those the tournament already has, since another of its competitions
    with the same name would be refused. Matching what is typed to them is the
    dialog's. They are asked for with
    `GET /api/v1/tournaments/{id}/competition-names`, by any reader signed in
    or any key, since they are the website's and no tournament's own; a key
    made for another tournament is refused, as it is for anything of this one.

    Background:
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Semi Final" to "Autumn Open"
      And "organiser@example.com" has added the block "Block A" to "Autumn Open"

    Scenario: A name the website's competitions have is offered
      Given the caller is signed in as "organiser@example.com"
      When the names of competitions for "Spring Open" are asked for
      Then the names offered hold "Semi Final"

    Scenario: A name the tournament has already is not offered
      Given the caller is signed in as "organiser@example.com"
      When the names of competitions for "Spring Open" are asked for
      Then the names offered do not hold "Block A"

    Scenario: A name is offered once
      Given the caller is signed in as "organiser@example.com"
      When the names of competitions for "Autumn Open" are asked for
      Then the names offered hold "Block B" once

    Scenario: A name only an archived tournament has is not offered
      Given "organiser@example.com" has archived the tournament "Autumn Open"
      And the caller is signed in as "organiser@example.com"
      When the names of competitions for "Spring Open" are asked for
      Then the names offered do not hold "Semi Final"

    Scenario: A reader with no tournament is offered them too
      Given the caller is signed in as "reader@example.com"
      When the names of competitions for "Spring Open" are asked for
      Then the names offered hold "Semi Final"

    Scenario: The names are not to be kept
      Given the caller is signed in as "organiser@example.com"
      When the names of competitions for "Spring Open" are asked for
      Then the API says the answer is not to be kept

    Scenario: A reader who is not signed in is refused
      When the names of competitions for "Spring Open" are asked for
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A key is offered them
      Given "reader@example.com" has made a key that may only read
      And the caller sends that key
      When the names of competitions for "Spring Open" are asked for
      Then the names offered hold "Semi Final"

    Scenario: A key made for another tournament is refused
      Given "reader@example.com" has made a key limited to the tournament "Autumn Open"
      And the caller sends that key
      When the names of competitions for "Spring Open" are asked for
      Then the API answers 403
      And the API's code is "ApiKey.LimitedToAnotherTournament"

    Scenario: The address they were at is gone
      Given the caller is signed in as "organiser@example.com"
      When the names of competitions for "Spring Open" are asked for at the address they were at
      Then the API answers 404

  Rule: A manager changes a competition

    The name and what each match is the best of, and how many matches each two
    players play. A block that is changed is the same block, found at the
    address its name gave it. It is sent to
    `POST /api/v1/tournaments/{id}/competitions/{competition}/change`.

    Scenario: A competition's name is changed
      Given the caller is signed in as "organiser@example.com"
      And the competition is to be called "Final Block"
      When the competition "Block A" of "Spring Open" is changed
      Then the API answers 204

    Scenario: The new name is the one listed afterwards
      Given the caller is signed in as "organiser@example.com"
      And the competition is to be called "Final Block"
      And the competition "Block A" of "Spring Open" is changed
      When the competitions of "Spring Open" are asked for
      Then the competitions listed hold "Final Block"

    Scenario: What each match is the best of is changed
      Given the caller is signed in as "organiser@example.com"
      And each match is to be the best of 3
      And the competition "Block A" of "Spring Open" is changed
      When the competitions of "Spring Open" are asked for
      Then the competition "Block A" listed has matches that are the best of 3

    Scenario: How many matches each two players play is changed
      Given the caller is signed in as "organiser@example.com"
      And each two players are to play 2 matches
      And the competition "Block A" of "Spring Open" is changed
      When the competitions of "Spring Open" are asked for
      Then the competition "Block A" listed has each two players playing 2 matches

    Scenario: A name another competition of the tournament has is refused
      Given the caller is signed in as "organiser@example.com"
      And the competition is to be called "Block B"
      When the competition "Block A" of "Spring Open" is changed
      Then the API answers 422
      And the API's code is "Tournament.CompetitionNameTaken"

    Scenario: A match that is the best of none is refused
      Given the caller is signed in as "organiser@example.com"
      And each match is to be the best of 0
      When the competition "Block A" of "Spring Open" is changed
      Then the API answers 422
      And the API's code is "BestOf.TooSmall"

    Scenario: A refused change leaves the competition as it was
      Given the caller is signed in as "organiser@example.com"
      And the competition is to be called "Block B"
      And the competition "Block A" of "Spring Open" is changed
      When the competitions of "Spring Open" are asked for
      Then the competitions listed hold "Block A"

    Scenario: A competition the tournament has not is refused
      Given the caller is signed in as "organiser@example.com"
      When a competition that is not there is changed
      Then the API answers 422
      And the API's code is "Tournament.NoSuchCompetition"

    Scenario: A scorer may not change it
      Given the caller is signed in as "scorer@example.com"
      And the competition is to be called "Final Block"
      When the competition "Block A" of "Spring Open" is changed
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament may not change it
      Given the caller is signed in as "reader@example.com"
      And the competition is to be called "Final Block"
      When the competition "Block A" of "Spring Open" is changed
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A refusal for want of being a manager changes nothing
      Given the caller is signed in as "scorer@example.com"
      And the competition is to be called "Final Block"
      And the competition "Block A" of "Spring Open" is changed
      And the caller is signed in as "organiser@example.com"
      When the competitions of "Spring Open" are asked for
      Then the competitions listed hold "Block A"

    Scenario: A competition of an archived tournament may not be changed
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      And the competition is to be called "Final Block"
      When the competition "Block A" of "Spring Open" is changed
      Then the API answers 422
      And the API's code is "Tournament.Archived"

    Scenario: A reader who is not signed in is refused
      Given the competition is to be called "Final Block"
      When the competition "Block A" of "Spring Open" is changed
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A key changes it for its account
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the competition is to be called "Final Block"
      When the competition "Block A" of "Spring Open" is changed
      Then the API answers 204

    Scenario: A key made only to read may not change it
      Given "organiser@example.com" has made a key that may only read
      And the caller sends that key
      And the competition is to be called "Final Block"
      When the competition "Block A" of "Spring Open" is changed
      Then the API answers 403
      And the API's code is "ApiKey.ReadOnly"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      And the competition is to be called "Final Block"
      When the competition "Block A" of "Spring Open" is changed at the address it was at
      Then the API answers 404

  Rule: A manager changes a competition's kind

    A block, a knockout or a Swiss is made either of the other two, saying its
    name and its new shape as a change does, so long as no game is kept in it.
    A change of kind is asked for as such, apart from a change: a change of
    the wrong kind is still refused. It is sent to
    `POST /api/v1/tournaments/{id}/competitions/{competition}/kind`.

    Scenario: A competition's kind is changed
      Given the caller is signed in as "organiser@example.com"
      And the competition is to be made a knockout
      When the kind of the competition "Block A" of "Spring Open" is changed
      Then the API answers 204

    Scenario: The new kind is the one listed afterwards
      Given the caller is signed in as "organiser@example.com"
      And the competition is to be made a knockout
      And the kind of the competition "Block A" of "Spring Open" is changed
      When the competitions of "Spring Open" are asked for
      Then the competition "Block A" listed is a "knockout"

    Scenario: A competition made a Swiss is listed as one
      Given the caller is signed in as "organiser@example.com"
      And the competition is to be made a Swiss
      And the kind of the competition "Block B" of "Spring Open" is changed
      When the competitions of "Spring Open" are asked for
      Then the competition "Block B" listed is a "swiss"

    Scenario: A competition with a score is refused
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the caller is signed in as "organiser@example.com"
      And the competition is to be made a knockout
      When the kind of the competition "Block A" of "Spring Open" is changed
      Then the API answers 422
      And the API's code is "Tournament.CompetitionHasGames"

    Scenario: A refused change of kind leaves the competition as it was
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the caller is signed in as "organiser@example.com"
      And the competition is to be made a knockout
      And the kind of the competition "Block A" of "Spring Open" is changed
      When the competitions of "Spring Open" are asked for
      Then the competition "Block A" listed is a "block"

    Scenario: A competition made the kind it already is is refused
      Given the caller is signed in as "organiser@example.com"
      And the competition is to be made a block
      When the kind of the competition "Block A" of "Spring Open" is changed
      Then the API answers 422
      And the API's code is "Tournament.CompetitionAlreadyThatKind"

    Scenario: A scorer may not change its kind
      Given the caller is signed in as "scorer@example.com"
      And the competition is to be made a knockout
      When the kind of the competition "Block A" of "Spring Open" is changed
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A reader who is not signed in is refused
      Given the competition is to be made a knockout
      When the kind of the competition "Block A" of "Spring Open" is changed
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A key changes it for its account
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the competition is to be made a knockout
      When the kind of the competition "Block A" of "Spring Open" is changed
      Then the API answers 204

    Scenario: A key made only to read may not change it
      Given "organiser@example.com" has made a key that may only read
      And the caller sends that key
      And the competition is to be made a knockout
      When the kind of the competition "Block A" of "Spring Open" is changed
      Then the API answers 403
      And the API's code is "ApiKey.ReadOnly"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      And the competition is to be made a knockout
      When the kind of the competition "Block A" of "Spring Open" is changed at the address it was at
      Then the API answers 404

  Rule: A manager says what a player carries forward into a competition

    All seven counts are said again: matches and games won and lost, hoops
    for and against, and net SF%. A count left empty is nothing carried
    forward in it. Each is a whole number, and none is below nothing but net
    SF%, since more points can be made against a player than they made. They
    are sent to `POST .../competitions/{competition}/players/{player}/carry-forward`,
    with the player named by the part of their id after "competition-player/".

    Scenario: A carry forward is changed
      Given the caller is signed in as "organiser@example.com"
      And the carry forward to set is "3" for the match wins
      When the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      Then the API answers 204

    Scenario: What was carried forward is listed afterwards
      Given the caller is signed in as "organiser@example.com"
      And the carry forward to set is "3" for the match wins
      And the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      When the players of "Block A" of "Spring Open" are asked for
      Then the player "Sam Someone" listed carries 3 match wins forward

    Scenario: Net SF% carried forward is listed afterwards, below nothing as it may be
      Given the caller is signed in as "organiser@example.com"
      And the carry forward to set is "-30" for the net SF%
      And the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      When the players of "Block A" of "Spring Open" are asked for
      Then the player "Sam Someone" listed carries -30 net SF% forward

    Scenario: A count that is left empty carries nothing forward
      Given the caller is signed in as "organiser@example.com"
      And the carry forward to set is "3" for the match wins
      And the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      And the carry forward to set is "" for the match wins
      And the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      When the players of "Block A" of "Spring Open" are asked for
      Then the player "Sam Someone" listed carries no match wins forward

    Scenario: A count below nothing is refused
      Given the caller is signed in as "organiser@example.com"
      And the carry forward to set is "-1" for the match wins
      When the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      Then the API answers 422
      And the API's code is "CarryForward.MatchWinsBelowZero"

    Scenario: A count that is not whole is refused
      Given the caller is signed in as "organiser@example.com"
      And the carry forward to set is "2.5" for the game wins
      When the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      Then the API answers 422
      And the API's code is "CarryForward.GameWinsNotWhole"

    Scenario: A count typed as a number in another way is refused
      Given the caller is signed in as "organiser@example.com"
      And the carry forward to set is "1e2" for the hoops for
      When the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      Then the API answers 422
      And the API's code is "CarryForward.HoopsForNotWhole"

    Scenario: Net SF% that is not whole is refused
      Given the caller is signed in as "organiser@example.com"
      And the carry forward to set is "2.5" for the net SF%
      When the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      Then the API answers 422
      And the API's code is "CarryForward.NetSfNotWhole"

    Scenario: A refused carry forward changes nothing
      Given the caller is signed in as "organiser@example.com"
      And the carry forward to set is "-1" for the match wins
      And the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      When the players of "Block A" of "Spring Open" are asked for
      Then the player "Sam Someone" listed carries no match wins forward

    Scenario: A scorer may not change it
      Given the caller is signed in as "scorer@example.com"
      And the carry forward to set is "3" for the match wins
      When the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: A reader with no part in the tournament may not change it
      Given the caller is signed in as "reader@example.com"
      And the carry forward to set is "3" for the match wins
      When the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: An archived competition may not be changed
      Given "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      And the caller is signed in as "organiser@example.com"
      And the carry forward to set is "3" for the match wins
      When the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      Then the API answers 422
      And the API's code is "Tournament.CompetitionArchived"

    Scenario: A reader who is not signed in is refused
      Given the carry forward to set is "3" for the match wins
      When the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A key changes it for its account
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the carry forward to set is "3" for the match wins
      When the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      Then the API answers 204

    Scenario: A key made only to read may not change it
      Given "organiser@example.com" has made a key that may only read
      And the caller sends that key
      And the carry forward to set is "3" for the match wins
      When the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed
      Then the API answers 403
      And the API's code is "ApiKey.ReadOnly"

    Scenario: The address it was at is gone
      Given the caller is signed in as "organiser@example.com"
      And the carry forward to set is "3" for the match wins
      When the carry forward of "Sam Someone" in "Block A" of "Spring Open" is changed at the address it was at
      Then the API answers 404
