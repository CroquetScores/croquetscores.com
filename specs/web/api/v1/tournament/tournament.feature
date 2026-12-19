@postgres
Feature: An app reads a tournament, its competitions and its players

  An app that follows a tournament asks the API for it, at
  `/api/v1/tournaments/{id}`, with the tournament named by the part of its id
  after "tournament/", as the permissions are (`permissions.feature`). Or it
  asks for it by where its page is on the site, as the last rule says. It is
  told what the tournament is, which competitions it has and which players
  are entered in it, so that an app can list a tournament and the people in it
  before a game has been played, and tell the people it follows when one of
  them enters.

  The tournament says what the list of a year says of it (`tournaments.feature`)
  and when it last changed. Each competition says its id, its name, which kind
  it is, where its page is on the site (its uri) and where the API tells of it
  (its href), and when it last changed, and each player their id, name, the name the
  world rankings know them by, their handicap, a number, who they represent, where
  they have one, and their place in the tournament's order. A kind is a block,
  a Swiss, a knockout or a test, which is the site's word for a match between
  two teams. A tournament played by teams says its teams, each with its
  players, and has no players of its own.

  Each competition, each player and each team carries an `etag` of its own,
  made of what it says (`tournaments.feature`).

  A tournament also says the most hoops its games are played to unless a
  competition says otherwise, and whether it counts towards the world
  rankings. Both are its sport's, and they are what the site's own form starts
  a new competition from, so an app adding a competition can start from the
  same.
  An app that kept a tournament by the date it was given, and sends no mark, is
  told it has not changed until it next does, and so sees these two only then;
  an app that sends the mark it was given sees them at once, since the mark is
  of what is said.

  The site keeps no venue for a tournament, so none is said.

  The conventions are those of the list. A caller with no key is answered as a
  caller with a key is; a key that does not work is refused; every answer has
  an `ETag` and a `Last-Modified`, and one the app already has is answered
  `304`; and an error has a code, the field at fault where there is one, and a
  sentence. A key made for one tournament may read that tournament and no
  other, as it may not write to any other (`permissions.feature`).

  No browser is needed: these scenarios send plain requests.

  Background:
    Given a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "reader@example.com" has an account, confirmed, called "Rae Reader"
    And "reader@example.com" has made a key that may only read
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: The tournament says what it is

    Scenario: A tournament says its id
      When the tournament "Spring Open" is read with that key
      Then the API answers 200
      And the tournament read says its id

    Scenario: A tournament says its name
      When the tournament "Spring Open" is read with that key
      Then the tournament read says its name is "Spring Open"

    Scenario: A tournament says when it starts
      When the tournament "Spring Open" is read with that key
      Then the tournament read says it starts on "2026-10-03"

    Scenario: A tournament says when it finishes
      When the tournament "Spring Open" is read with that key
      Then the tournament read says it finishes on "2026-10-05"

    Scenario: A tournament says its country
      When the tournament "Spring Open" is read with that key
      Then the tournament read says its country is "au"

    Scenario: A tournament says its region
      When the tournament "Spring Open" is read with that key
      Then the tournament read says its region is "vic"

    Scenario: A tournament says its sport
      When the tournament "Spring Open" is read with that key
      Then the tournament read says its sport is "ac"

    Scenario: A tournament says where the API tells of it
      When the tournament "Spring Open" is read with that key
      Then the tournament read says its href is its own address in the API

    Scenario: A tournament says where it is found on the site
      When the tournament "Spring Open" is read with that key
      Then the tournament read says where it is found

    Scenario: A tournament says when it last changed
      Given the server's clock reads "2026-03-01T10:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the server's clock reads "2026-03-02T10:00:00Z"
      And the tournament "Autumn Open" is national
      When the tournament "Autumn Open" is read with that key
      Then the tournament read says it last changed at "2026-03-02T10:00:00.000Z"

    Scenario: A tournament is read with no key
      When the tournament "Spring Open" is read with no key
      Then the API answers 200

    Scenario Outline: A tournament says the most hoops its games are usually played to
      Given the tournament "Spring Open" is for the sport "<sport>"
      When the tournament "Spring Open" is read with that key
      Then the tournament read says its games are usually played to <hoops> hoops

      Examples:
        | sport | hoops |
        | ac    | 26    |
        | gc    | 13    |
        | a6w   | 26    |
        | rc    | 26    |

    Scenario Outline: A tournament of a ranked sport says it counts towards the world rankings
      Given the tournament "Spring Open" is for the sport "<sport>"
      When the tournament "Spring Open" is read with that key
      Then the tournament read says it counts towards the world rankings

      Examples:
        | sport |
        | ac    |
        | gc    |
        | a6w   |

    Scenario: A tournament of ricochet says it does not count towards the world rankings
      Given the tournament "Spring Open" is for the sport "rc"
      When the tournament "Spring Open" is read with that key
      Then the tournament read says it does not count towards the world rankings

  Rule: The tournament lists its competitions

    Scenario: A block is listed with its id
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the tournament read lists the competition "Block A" with its id

    Scenario: A block says it is a block
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the competition "Block A" says its kind is "block"

    Scenario: A block says where its page is on the site
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the competition "Block A" says its uri is "/2026/ac/spring-open/competitions/block-a"

    Scenario: A block says where the API tells of it
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the competition "Block A" says its href is its own address in the API

    Scenario: A test says where its page is on the site
      Given the tournament is to be played in the format "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      When the tournament "Spring Tests" is read with that key
      Then the tournament read lists one competition whose uri is under "/2026/ac/spring-tests/tests/"

    Scenario: A Swiss says it is a Swiss
      Given "organiser@example.com" has added the Swiss "Swiss A" to "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the competition "Swiss A" says its kind is "swiss"

    Scenario: A knockout says it is a knockout
      Given "organiser@example.com" has added the knockout "Knockout A" to "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the competition "Knockout A" says its kind is "knockout"

    Scenario: A test says it is a test
      Given the tournament is to be played in the format "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      When the tournament "Spring Tests" is read with that key
      Then the tournament read lists one competition of the kind "test"

    Scenario: A competition says when it last changed
      Given the server's clock reads "2026-10-04T10:00:00Z"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the competition "Block A" says it last changed at "2026-10-04T10:00:00.000Z"

    Scenario: A competition has changed when something is done in it
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And the server's clock reads "2026-10-05T10:00:00Z"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the competition "Block A" says it last changed at "2026-10-05T10:00:00.000Z"

    Scenario: A tournament has changed when something is done in a competition
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And the server's clock reads "2026-10-05T10:00:00Z"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the tournament read says it last changed at "2026-10-05T10:00:00.000Z"

    Scenario: A competition carries a mark of itself
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the competition "Block A" says a mark of itself

    Scenario: A tournament with no competitions lists none
      When the tournament "Spring Open" is read with that key
      Then the tournament read lists no competitions

  Rule: The tournament lists its players

    Scenario: A player is listed with their id
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the tournament read lists the player "Sam Someone" with their id

    Scenario: A player says the name the world rankings know them by
      Given the player is to have the world ranking name "Samuel Someone"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the player "Sam Someone" says their world ranking name is "Samuel Someone"

    Scenario: A player with none given is known by their name
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the player "Sam Someone" says their world ranking name is "Sam Someone"

    Scenario Outline: A player says their handicap as a number
      Given the player is to have the handicap "<written>"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the player "Sam Someone" says their handicap is the number <said>

      Examples:
        | written | said |
        | 5       | 5    |
        | 4.0     | 4    |
        | +4      | 4    |
        | -1.5    | -1.5 |
        | 0       | 0    |

    Scenario: A player says who they represent
      Given the player is to represent "Sydney"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the player "Sam Someone" says they represent "Sydney"

    Scenario: A player with no handicap says none
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the player "Sam Someone" says they have no handicap

    Scenario: A player carries a mark of themselves
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the player "Sam Someone" says a mark of themselves

    Scenario: A player archived is not listed
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has archived the player "Sam Someone" in "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the tournament read lists no players

    Scenario: A tournament played by teams lists its teams and their players
      Given the tournament is to be played in the format "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has added the player "Pat Player" to the team "Australia" of "Spring Tests"
      When the tournament "Spring Tests" is read with that key
      Then the tournament read lists the team "Australia" with the player "Pat Player"

  Rule: The players are listed in the tournament's order, each with their place

    A manager puts a tournament's players in an order of its own, by seeding,
    by club, or however the draw is to be made (`move_player.feature`), and
    every competition's order starts from it. An app that makes a draw of its
    own puts each player in a place in a competition
    (`competition_players.feature`), and reads this order to see the seeding
    the manager has set.

    The players are listed first to last in that order, and each says their
    place in it, the first being 1. The place is counted among the players
    listed, so an archived player takes none: an archived player is out of
    the tournament's list altogether, where a withdrawn player keeps their
    place in a competition's draw. It is a place and not the number the site
    keeps the order by, since that number says nothing an app can use, and it
    changes when the site spaces the players out again although nobody has
    moved.

    Scenario: The players are listed in the tournament's order
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the first player the API lists is "Sam Someone"
      And the second player the API lists is "Alex Another"

    Scenario: A player moved up is listed in their new place
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
      And "organiser@example.com" has moved the player "Alex Another" in "Spring Open" up
      When the tournament "Spring Open" is read with that key
      Then the first player the API lists is "Alex Another"

    Scenario: A player says their place in the order
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the player "Alex Another" the API lists says the place 2

    Scenario: A player moved says the place they were moved to
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
      And "organiser@example.com" has moved the player "Alex Another" in "Spring Open" up
      When the tournament "Spring Open" is read with that key
      Then the player "Alex Another" the API lists says the place 1

    Scenario: A player archived is not counted in the places
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
      And "organiser@example.com" has archived the player "Sam Someone" in "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the player "Alex Another" the API lists says the place 1

  Rule: A team carries a mark

    Scenario: A team carries a mark of itself
      Given the tournament is to be played in the format "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      When the tournament "Spring Tests" is read with that key
      Then the team "Australia" says a mark of itself

  Rule: A tournament there is not is answered not found

    Scenario: A tournament there is not is answered not found
      When a tournament there is not is read with that key
      Then the API answers 404
      And the API's code is "Tournament.NotFound"

    Scenario: A tournament archived is answered not found
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the API answers 404
      And the API's code is "Tournament.NotFound"

    Scenario: A key that does not work is refused
      When the tournament "Spring Open" is read with the key "cs_notakey"
      Then the API answers 401
      And the API's code is "ApiKey.Invalid"

  Rule: A tournament is found by where it is on the site

    An app is often given a tournament's page rather than its id, as when a
    captain gives it the page of a division. So a tournament can be asked for
    by the year, the sport and the name its page's address is made of, at
    `/api/v1/tournaments/at/{year}/{sport}/{slug}`, and is answered as it is by
    its id, in one request rather than by paging through the year's list.
    Each of its competitions says where its page is, so the competition a page
    is of is found in the same answer.

    Only the address a tournament has now finds it: an app that was given an
    address the tournament has moved on from is told there is nothing there,
    rather than given a tournament whose address is not the one it asked for.

    Scenario: A tournament is found at its address
      When the tournament at "2026/ac/spring-open" is read with that key
      Then the API answers 200
      And the tournament read says its id

    Scenario: A tournament found at its address lists its competitions
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      When the tournament at "2026/ac/spring-open" is read with that key
      Then the tournament read lists the competition "Block A" with its id

    Scenario: A tournament is found at its address with no key
      When the tournament at "2026/ac/spring-open" is read with no key
      Then the API answers 200

    Scenario: An address no tournament is at is answered not found
      When the tournament at "2026/ac/autumn-open" is read with that key
      Then the API answers 404
      And the API's code is "Tournament.NotFound"

    Scenario: A tournament archived is not found at its address
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the tournament at "2026/ac/spring-open" is read with that key
      Then the API answers 404
      And the API's code is "Tournament.NotFound"

    Scenario: A tournament moved to another sport is not found at the address it had
      Given the tournament "Spring Open" is for the sport "gc"
      When the tournament at "2026/ac/spring-open" is read with that key
      Then the API answers 404
      And the API's code is "Tournament.NotFound"

    Scenario: A key that does not work is refused at an address
      When the tournament at "2026/ac/spring-open" is read with the key "cs_notakey"
      Then the API answers 401
      And the API's code is "ApiKey.Invalid"

    Scenario: A key made for another tournament is refused at an address
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "reader@example.com" has made a key limited to the tournament "Autumn Open"
      When the tournament at "2026/ac/spring-open" is read with that key
      Then the API answers 403
      And the API's code is "ApiKey.LimitedToAnotherTournament"

    Scenario: A key made for a tournament is refused at an address no tournament is at
      Given "reader@example.com" has made a key limited to the tournament "Spring Open"
      When the tournament at "2026/ac/autumn-open" is read with that key
      Then the API answers 403
      And the API's code is "ApiKey.LimitedToAnotherTournament"

    Scenario: A tournament found at its address is answered not modified once its mark is sent
      Given the tournament at "2026/ac/spring-open" is read with that key
      When the tournament at "2026/ac/spring-open" is read again with that key and the mark it gave
      Then the API answers 304

  Rule: A key made for one tournament reads that one and no other

    Scenario: A key made for a tournament reads it
      Given "reader@example.com" has made a key limited to the tournament "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the API answers 200

    Scenario: A key made for another tournament is refused
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "reader@example.com" has made a key limited to the tournament "Autumn Open"
      When the tournament "Spring Open" is read with that key
      Then the API answers 403
      And the API's code is "ApiKey.LimitedToAnotherTournament"

  Rule: An answer unchanged is answered not modified

    Scenario: An answer carries a mark of what it said
      When the tournament "Spring Open" is read with that key
      Then the API gives a mark of its answer

    Scenario: An answer says when it last changed
      When the tournament "Spring Open" is read with that key
      Then the API says when its answer last changed

    Scenario: The same question is answered not modified once its mark is sent
      Given the tournament "Spring Open" is read with that key
      When the tournament "Spring Open" is read again with that key and the mark it gave
      Then the API answers 304
      And the API says nothing more

    Scenario: The same question is answered not modified once its date is sent
      Given the tournament "Spring Open" is read with that key
      When the tournament "Spring Open" is read again with that key and the date it gave
      Then the API answers 304

    Scenario: Archiving a competition is a change of the tournament
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the server's clock reads "2026-10-05T10:00:00Z"
      And "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      When the tournament "Spring Open" is read with that key
      Then the tournament read says it last changed at "2026-10-05T10:00:00.000Z"

    Scenario: A change is answered in full
      Given the tournament "Spring Open" is read with that key
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      When the tournament "Spring Open" is read again with that key and the mark it gave
      Then the API answers 200
      And the tournament read lists the player "Sam Someone" with their id

    Scenario: A player moved is answered in full
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
      And the tournament "Spring Open" is read with that key
      And "organiser@example.com" has moved the player "Alex Another" in "Spring Open" up
      When the tournament "Spring Open" is read again with that key and the mark it gave
      Then the API answers 200
      And the first player the API lists is "Alex Another"

    Scenario: The answer is kept by the app and not by anybody between
      When the tournament "Spring Open" is read with that key
      Then the API says the answer is for the app to keep and to check before it uses it
