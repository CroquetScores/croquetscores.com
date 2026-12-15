Feature: Adding a player to a tournament

  A tournament has players, and a player is added to it with an id of their
  own, given by whatever adds them, a person's name, and what they represent
  and the flag they fly if they have either. What a player is, and what is
  asked of each of those, is specified with the player
  (`tournament_player.feature`); this says what the tournament asks.

  No two players in a tournament have the same id, since the id is how
  everything else in the tournament says which player it means. No two have
  the same name either, since a reader choosing a player from a list could not
  tell them apart. A name is the same name however it is capitalised, as a
  reader would take it to be. A player who is archived still has their name,
  so a player added with it is refused: the two could not be told apart if
  the archived one were restored.

  A player is given an order, and the tournament lists its players lowest
  first. The first player added is given 10,000, and each after them 10,000
  more than the highest order there is, so that a player can later be put
  between two others without either of them moving (`move_player.feature`). An
  archived player keeps an order and it still counts, so no order is given
  twice. A player entered in a competition takes their order there from this
  one (`enter_player.feature`), so that a competition's players start in the
  order the tournament has them in.

  A player is found within their tournament by a slug made from their name,
  as "2026/ac/spring-open/players/sam-someone" (`players.feature`). Two names
  that are not the same can still make the same slug, as "Sam Someoné" and
  "Sam Someone" do, and a slug another player has, archived or not, is
  followed by "-01", then "-02", up to "-99", as a team's is
  (`add_team.feature`); should all of them be taken, the slug is followed by
  the player id's own characters. A player keeps their slug when their name is
  corrected (`update_player.feature`), so that a link to them still finds them,
  and an archived player keeps theirs.

  An archived tournament can only be restored (`restore.feature`), so adding a
  player to one is refused.

  A player always has a world ranking name: the one they were added with, or
  their name where they were added with none. It is what a player is known by
  from one tournament to the next, since a name a tournament typed may be spelt
  as another's was not, and it is what the public site finds players by
  (`search.feature`, `search_players_of_website.feature`).

  Only association croquet and golf croquet have world rankings of their own
  to take a name from (`sport.feature`). In every other sport a player is
  known by their own name unless another is given: a world ranking name a
  player is added with or updated to is kept there as it is here, and where
  none is given it is their name, and follows it when it is corrected.

  A moment is said in milliseconds. A character that cannot be seen is written
  \u and four hexadecimal digits, and a line break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970

  Rule: Adding a player is recorded, and the player is the tournament's

    Scenario: Adding a player records it
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is added
      Then it has recorded 1 event
      And the first thing it recorded is a player being added

    Scenario: A player added is one of the tournament's players
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is added
      Then the tournament has the player "Sam Someone"

    Scenario: A player added is known by the id they were added with
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      And the tournament player id "tournament-player/123e4567-e89b-42d3-a456-426614174000"
      When the player "Sam Someone" is added
      Then the tournament's player "Sam Someone" is known by "tournament-player/123e4567-e89b-42d3-a456-426614174000"

    Scenario: A player added represents what they were added representing
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      And the player is to represent "Canterbury Croquet Club"
      When the player "Sam Someone" is added
      Then the tournament's player "Sam Someone" represents "Canterbury Croquet Club"

    Scenario: A player added flies the flag they were added flying
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      And the player is to fly the flag "nz"
      When the player "Sam Someone" is added
      Then the tournament's player "Sam Someone" flies the flag "nz"

    Scenario: A player added has the world ranking name they were added with
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      And the player is to have the world ranking name "Samuel Someone"
      When the player "Sam Someone" is added
      Then the tournament's player "Sam Someone" has the world ranking name "Samuel Someone"

    Scenario: A player added with no world ranking name has their name as their world ranking name
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is added
      Then the tournament's player "Sam Someone" has the world ranking name "Sam Someone"

    Scenario: A player added is not archived
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is added
      Then the tournament's player "Sam Someone" is not archived

    Scenario: A tournament rebuilt after a player was added has the player
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      When the tournament is rebuilt from the stream
      Then the tournament has the player "Sam Someone"

    Scenario: A tournament rebuilt after a player was added has their world ranking name
      Given a stream where a tournament was created as "Spring Open"
      And the player is to have the world ranking name "Samuel Someone"
      And the player "Sam Someone" was added to it
      When the tournament is rebuilt from the stream
      Then the tournament's player "Sam Someone" has the world ranking name "Samuel Someone"

  Rule: Where the sport has no world rankings a player's world ranking name is the one given, or their name where none is

    Scenario: A player added in American 6 Wicket with none has their name as their world ranking name
      Given a stream where a tournament was created in the sport "a6w"
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is added
      Then the tournament's player "Sam Someone" has the world ranking name "Sam Someone"

    Scenario: A player added in a sport that is not ranked with none has their name as their world ranking name
      Given a stream where a tournament was created in the sport "rc"
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is added
      Then the tournament's player "Sam Someone" has the world ranking name "Sam Someone"

    Scenario: The world ranking name a player is added with is kept in a sport that is not ranked
      Given a stream where a tournament was created in the sport "rc"
      And the tournament is rebuilt from the stream
      And the player is to have the world ranking name "Samuel Someone"
      When the player "Sam Someone" is added
      Then the tournament's player "Sam Someone" has the world ranking name "Samuel Someone"

    Scenario: The world ranking name a player is added with is kept in American 6 Wicket
      Given a stream where a tournament was created in the sport "a6w"
      And the tournament is rebuilt from the stream
      And the player is to have the world ranking name "Samuel Someone"
      When the player "Sam Someone" is added
      Then the tournament's player "Sam Someone" has the world ranking name "Samuel Someone"

  Rule: A player is found by a slug of their name that no other player in the tournament has

    Scenario: A player's slug is made from their name
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is added
      Then the tournament's player "Sam Someone" has the slug "sam-someone"

    Scenario: A slug another player has is followed by "-01"
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      When the player "Sam Someoné" is added
      Then the tournament's player "Sam Someoné" has the slug "sam-someone-01"

    Scenario: A slug an archived player has is followed by "-01"
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was archived
      And the tournament is rebuilt from the stream
      When the player "Sam Someoné" is added
      Then the tournament's player "Sam Someoné" has the slug "sam-someone-01"

    Scenario: A slug "-01" follows is followed by "-02" when "-01" is taken too
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someoné" was added to it
      And the tournament is rebuilt from the stream
      When the player "Sam Sómeone" is added
      Then the tournament's player "Sam Sómeone" has the slug "sam-someone-02"

    Scenario: A tournament rebuilt after a player was added keeps the player's slug
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someoné" was added to it
      When the tournament is rebuilt from the stream
      Then the tournament's player "Sam Someoné" has the slug "sam-someone"

    Scenario: A name with letters that leave no slug is refused as a slug is
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      When the player "ͺͺͺ" is added
      Then it is refused for breaking "Slug.Empty"

  Rule: Each player added is given 10,000 more than the highest order there is

    Scenario: The first player added is given 10,000
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is added
      Then the tournament's player "Sam Someone" has the order 10000

    Scenario: The next player is given 10,000 more than the highest order
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the tournament is rebuilt from the stream
      When the player "Pat Player" is added
      Then the tournament's player "Pat Player" has the order 30000

    Scenario: An archived player's order still counts
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Alex Another" was archived
      And the tournament is rebuilt from the stream
      When the player "Pat Player" is added
      Then the tournament's player "Pat Player" has the order 40000

    Scenario: Players are listed lowest order first
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      When the tournament is rebuilt from the stream
      Then the tournament's first player is "Sam Someone"
      And the tournament's second player is "Alex Another"

  Rule: What a player must be is refused as it is for a player

    Scenario: A name that could not be a person's is refused as a person's is
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      When the player "Sa" is added
      Then it is refused for breaking "PersonName.TooShort"

    Scenario: A flag there is not is refused as it is for a player
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      And the player is to fly the flag "zz"
      When the player "Sam Someone" is added
      Then it is refused for breaking "TournamentPlayer.NoSuchFlag"

  Rule: No two players in a tournament have the same id

    Scenario: A player with an id another player has is refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174000"
      And the tournament is rebuilt from the stream
      And the tournament player id "tournament-player/123e4567-e89b-42d3-a456-426614174000"
      When the player "Alex Another" is added
      Then it is refused for breaking "Tournament.PlayerAlreadyAdded"

  Rule: No two players in a tournament have the same name

    Scenario: A player with a name another player has is refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is added
      Then it is refused for breaking "Tournament.PlayerNameTaken"

    Scenario: A name is the same name however it is capitalised
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      When the player "SAM SOMEONE" is added
      Then it is refused for breaking "Tournament.PlayerNameTaken"

    Scenario: A name is the same name however its accents were typed
      Given a stream where a tournament was created as "Spring Open"
      And the player "José Someone" was added to it
      And the tournament is rebuilt from the stream
      When the player "José Someone" is added
      Then it is refused for breaking "Tournament.PlayerNameTaken"

    Scenario: A name is the same name with spaces around it
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the tournament is rebuilt from the stream
      When the player "  Sam Someone  " is added
      Then it is refused for breaking "Tournament.PlayerNameTaken"

    Scenario: A name an archived player has is refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was archived
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is added
      Then it is refused for breaking "Tournament.PlayerNameTaken"

  Rule: A player cannot be added to an archived tournament

    Scenario: Adding a player to an archived tournament is refused
      Given a stream where a tournament was created as "Spring Open"
      And it was archived
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is added
      Then it is refused for breaking "Tournament.Archived"

  Rule: A player cannot be added to a tournament played by teams

    A tournament played by teams is played between its teams' players
    (`add_team_player.feature`), and a player of the tournament's own would play
    for nobody in it.

    Scenario: Adding a player to a tournament played by teams is refused
      Given a stream where a tournament was created in the format "Teams"
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is added
      Then it is refused for breaking "Tournament.PlayedByTeams"

  Rule: A stream with a player added that cannot be read is refused

    What was kept is refused, whole, when a player added in it has an id, a
    name, a flag, a slug, an order or a moment that is not what adding one would
    have made, rather than making half of a tournament from what could be read.

    Scenario Outline: A player added that cannot be read is refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the last thing kept has the player <thing> "<kept>"
      When the tournament is rebuilt from the stream
      Then it is refused for breaking "Tournament.Unreadable"

      Examples:
        | thing  | kept        |
        | id     | nonsense    |
        | name   |             |
        | flag   | zz          |
        | slug   | Not A Slug  |
        | order  | 0           |
        | order  | 1.5         |
        | moment | yesterday   |

  Rule: A stream where a player is added under an id the tournament has keeps one player under it

    Nothing asked of a tournament adds a player under an id it has
    (`Tournament.PlayerAlreadyAdded`), but a stream kept by something else could
    say it, and it is read as the later player in place of the earlier.

    Scenario: A player added again under the same id is the one player under it
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it as "tournament-player/123e4567-e89b-42d3-a456-426614174000"
      And the player "Alex Another" was added to it
      And the player "Pat Player" was kept as added as "tournament-player/123e4567-e89b-42d3-a456-426614174000"
      When the tournament is rebuilt from the stream
      Then the tournament's first player is "Alex Another"
      And the tournament's second player is "Pat Player"
      And the tournament has no player "Sam Someone"

  Rule: A player added with a world ranking player is tied to them

    A world ranking name says what the rankings call a player, and not which
    of their players they are: two golf croquet players may have one name, and
    the rankings rename players. So a player may be added tied to a world
    ranking player as well, by the site's own identifier for them, which stays
    theirs when the rankings renumber or rename them, so that the player can
    be told apart from another of their name and found again after a rename.
    The tournament keeps the identifier it is given and does not look it up,
    since which world ranking players there are is not the tournament's to
    know.

    A player added with none is tied to nobody, and so is every player added
    before players were tied, whose addition was kept with none. Only
    association croquet and golf croquet have world ranking players
    (`sport.feature`), so in any other sport a player is tied to nobody,
    whatever they were added with.

    Scenario: A player added with a world ranking player is tied to them
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      And the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      When the player "Sam Someone" is added
      Then the tournament's player "Sam Someone" is tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"

    Scenario: A player added with no world ranking player is tied to nobody
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is added
      Then the tournament's player "Sam Someone" is tied to no world ranking player

    Scenario: A tournament rebuilt after a player was added tied has them tied
      Given a stream where a tournament was created as "Spring Open"
      And the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "Sam Someone" was added to it
      When the tournament is rebuilt from the stream
      Then the tournament's player "Sam Someone" is tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"

    Scenario: A tournament rebuilt after a player was kept as added with no world ranking player has them tied to nobody
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      When the tournament is rebuilt from the stream
      Then the tournament's player "Sam Someone" is tied to no world ranking player

    Scenario: A player added in American 6 Wicket is tied to nobody
      Given a stream where a tournament was created as "Spring Open"
      And it was updated with the sport "a6w"
      And the tournament is rebuilt from the stream
      And the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      When the player "Sam Someone" is added
      Then the tournament's player "Sam Someone" is tied to no world ranking player
