Feature: Moving a tournament's player up, down or to a place

  A tournament lists its players lowest order first (`add_player.feature`), and
  a manager puts them in the order that suits the tournament — by seeding, by
  club, or however the draw is to be made — by moving one up or down a place at
  a time. A player entered in a competition takes their order there from this
  one (`enter_player.feature`), so the tournament's order is where every
  competition's starts.

  A player is moved as a competition is (`move_competition.feature`): given the
  order halfway between the orders of the two they now come between, rounded
  down, so that nothing else moves, and a player dragged further than a place
  will be put the same way. Moving up is putting them just before the player
  above, and moving down just after the player below. Put first, a player is
  given half the order of the one they come before; put last, 10,000 more than
  the highest order there is, as a player added is. Where there is no whole
  number left between two orders, the tournament first spaces its players out
  again, 10,000 apart in the order they are in, and records that, and then
  moves the player.

  An archived player is out of the way (`archive_player.feature`), and a list of
  the players in use does not show them, so moving a place passes over them:
  the player above or below is the nearest one who is not archived. An
  archived player is listed last whatever their order
  (`archive_player.feature`), but a player added after them is given a higher
  order, so by order one can lie between two in use. Their order still
  counts, so no order is ever given twice, and one lying between two players
  in use is where the room between them ends. An archived player can only be
  restored (`tournament_player.feature`), so moving one is refused.

  Moving the first player up, or the last down, records nothing, because there
  is nowhere for them to go: a button pressed twice is not a mistake worth
  refusing.

  A player can also be put straight into a place, counted from the first,
  rather than moved one place at a time, so that one dragged on the Players
  tab is put where they were let go in one move. They are put just past
  whoever is in that place now: before them where they move up, and after
  them where they move down, given their order as a move up or down past that
  player would give it. Putting a player in the place they have records
  nothing, as moving the first up does.

  An archived tournament can only be restored (`restore.feature`), so moving a
  player in one is refused, and only its managers can move one
  (`only_managers.feature`).

  A moment is said in milliseconds. A character that cannot be seen is written
  \u and four hexadecimal digits, and a line break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970

  Rule: Moving a player up puts them just before the player above

    Scenario: A player moved up comes before the player who was above
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the tournament is rebuilt from the stream
      When the player "Alex Another" is moved up
      Then the tournament's first player is "Alex Another"
      And the tournament's second player is "Sam Someone"

    Scenario: A player moved up between two others is given the order halfway between them
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Pat Player" was added to it
      And the tournament is rebuilt from the stream
      When the player "Pat Player" is moved up
      Then the tournament's player "Pat Player" has the order 15000

    Scenario: A player moved up to the top is given half the order of the one they come before
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the tournament is rebuilt from the stream
      When the player "Alex Another" is moved up
      Then the tournament's player "Alex Another" has the order 5000

    Scenario: Halfway between two is rounded down
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Pat Player" was added to it
      And the player "Alex Another" was moved to the order 20001
      And the tournament is rebuilt from the stream
      When the player "Pat Player" is moved up
      Then the tournament's player "Pat Player" has the order 15000

    Scenario: Half the order of the first is rounded down
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Sam Someone" was moved to the order 10001
      And the tournament is rebuilt from the stream
      When the player "Alex Another" is moved up
      Then the tournament's player "Alex Another" has the order 5000

    Scenario: The player who was above keeps their order
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the tournament is rebuilt from the stream
      When the player "Alex Another" is moved up
      Then the tournament's player "Sam Someone" has the order 10000

    Scenario: Moving a player up records it
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the tournament is rebuilt from the stream
      When the player "Alex Another" is moved up
      Then it has recorded 1 event
      And the first thing it recorded is a player being moved

  Rule: Moving a player down puts them just after the player below

    Scenario: A player moved down comes after the player who was below
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is moved down
      Then the tournament's first player is "Alex Another"
      And the tournament's second player is "Sam Someone"

    Scenario: A player moved down between two others is given the order halfway between them
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Pat Player" was added to it
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is moved down
      Then the tournament's player "Sam Someone" has the order 25000

    Scenario: A player moved down to the bottom is given 10,000 more than the highest order
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is moved down
      Then the tournament's player "Sam Someone" has the order 30000

    Scenario: Moving a player down records it
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is moved down
      Then it has recorded 1 event
      And the first thing it recorded is a player being moved

  Rule: A tournament rebuilt after a player was moved has them where they were moved to

    Scenario: A tournament rebuilt after a player was moved up has them first
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Alex Another" was moved to the order 5000
      When the tournament is rebuilt from the stream
      Then the tournament's first player is "Alex Another"

    Scenario: A tournament rebuilt after a player was moved keeps the order they were given
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Alex Another" was moved to the order 5000
      When the tournament is rebuilt from the stream
      Then the tournament's player "Alex Another" has the order 5000

  Rule: Where there is no room between two orders, the players are spaced out first

    Scenario: Moving into a place with no room spaces the players out and then moves
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Pat Player" was added to it
      And the player "Alex Another" was moved to the order 10001
      And the tournament is rebuilt from the stream
      When the player "Pat Player" is moved up
      Then it has recorded 2 events
      And the first thing it recorded is the players being spaced out
      And the second thing it recorded is a player being moved

    Scenario: The players are spaced out 10,000 apart in the order they were in
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Pat Player" was added to it
      And the player "Alex Another" was moved to the order 10001
      And the tournament is rebuilt from the stream
      When the player "Pat Player" is moved up
      Then the tournament's player "Alex Another" has the order 20000

    Scenario: The player moved is then given the order halfway into their place
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Pat Player" was added to it
      And the player "Alex Another" was moved to the order 10001
      And the tournament is rebuilt from the stream
      When the player "Pat Player" is moved up
      Then the tournament's player "Pat Player" has the order 15000

    Scenario: The players are in their new order once spaced out and moved
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Pat Player" was added to it
      And the player "Alex Another" was moved to the order 10001
      And the tournament is rebuilt from the stream
      When the player "Pat Player" is moved up
      Then the tournament's second player is "Pat Player"

    Scenario: Moving to the top with no room below the first spaces them out
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Sam Someone" was moved to the order 1
      And the tournament is rebuilt from the stream
      When the player "Alex Another" is moved up
      Then the tournament's player "Alex Another" has the order 5000

    Scenario: Archived players are spaced out with the others
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Alex Another" was archived
      And the player "Pat Player" was added to it
      And the player "Pat Player" was moved to the order 30001
      And the player "Kim Keeper" was added to it
      And the tournament is rebuilt from the stream
      When the player "Kim Keeper" is moved up
      Then the tournament's player "Alex Another" has the order 20000

    Scenario: A tournament rebuilt after its players were spaced out has them spaced out
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Alex Another" was moved to the order 10001
      And the players were spaced out
      When the tournament is rebuilt from the stream
      Then the tournament's player "Alex Another" has the order 20000

  Rule: An archived player is passed over

    Scenario: A player moved up passes over an archived one above
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Alex Another" was archived
      And the player "Pat Player" was added to it
      And the tournament is rebuilt from the stream
      When the player "Pat Player" is moved up
      Then the tournament's player "Pat Player" has the order 5000

    Scenario: The archived player passed over keeps their order
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Alex Another" was archived
      And the player "Pat Player" was added to it
      And the tournament is rebuilt from the stream
      When the player "Pat Player" is moved up
      Then the tournament's player "Alex Another" has the order 30000

    Scenario: A player moved down passes over an archived one below
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Alex Another" was archived
      And the player "Pat Player" was added to it
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is moved down
      Then the tournament's player "Sam Someone" has the order 50000

    Scenario: The room between two players ends at an archived one between them
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Pat Player" was added to it
      And the player "Pat Player" was archived
      And the player "Kim Keeper" was added to it
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is moved down
      Then the tournament's player "Sam Someone" has the order 30000

    Scenario: A player with only archived ones above them is already first
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was archived
      And the player "Alex Another" was added to it
      And the tournament is rebuilt from the stream
      When the player "Alex Another" is moved up
      Then it has recorded 0 events

  Rule: The first cannot go up, nor the last down, and trying records nothing

    Scenario: Moving the first player up records nothing
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is moved up
      Then it has recorded 0 events

    Scenario: Moving the first player up is not refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is moved up
      Then it is not refused

    Scenario: Moving the last player down records nothing
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the tournament is rebuilt from the stream
      When the player "Alex Another" is moved down
      Then it has recorded 0 events

    Scenario: Moving the last player down is not refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the tournament is rebuilt from the stream
      When the player "Alex Another" is moved down
      Then it is not refused

  Rule: A player can be put in a place among those in use

    A place counts the players in use alone, in the tournament's order, since
    those are the players a list of them shows and the archived are listed
    after them whatever their order. So an archived player is passed over as
    it is by a move up or down, and a place past the last of those in use is
    refused, though the archived would make up the number.

    Scenario: A player put in the first place comes first
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Pat Player" was added to it
      And the tournament is rebuilt from the stream
      When the player "Pat Player" is put in the first place
      Then the tournament's first player is "Pat Player"

    Scenario: A player put in the first place is given half the order of the one they come before
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Pat Player" was added to it
      And the tournament is rebuilt from the stream
      When the player "Pat Player" is put in the first place
      Then the tournament's player "Pat Player" has the order 5000

    Scenario: The players passed over keep their order
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Pat Player" was added to it
      And the tournament is rebuilt from the stream
      When the player "Pat Player" is put in the first place
      Then the tournament's player "Alex Another" has the order 20000

    Scenario: A player put in a place higher up comes just before whoever was there
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Pat Player" was added to it
      And the tournament is rebuilt from the stream
      When the player "Pat Player" is put in the second place
      Then the tournament's player "Pat Player" has the order 15000

    Scenario: A player put in a place lower down comes just after whoever was there
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Pat Player" was added to it
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is put in the second place
      Then the tournament's player "Sam Someone" has the order 25000

    Scenario: A player put in the last place is given 10,000 more than the highest order
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Pat Player" was added to it
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is put in the third place
      Then the tournament's player "Sam Someone" has the order 40000

    Scenario: Putting a player in a place records it
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Pat Player" was added to it
      And the tournament is rebuilt from the stream
      When the player "Pat Player" is put in the first place
      Then it has recorded 1 event
      And the first thing it recorded is a player being moved

    Scenario: Putting a player in the place they have records nothing
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the tournament is rebuilt from the stream
      When the player "Alex Another" is put in the second place
      Then it has recorded 0 events

    Scenario: Putting a player in the place they have is not refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the tournament is rebuilt from the stream
      When the player "Alex Another" is put in the second place
      Then it is not refused

    Scenario: An archived player is not counted among the places
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Alex Another" was archived
      And the player "Pat Player" was added to it
      And the player "Kim Keeper" was added to it
      And the tournament is rebuilt from the stream
      When the player "Kim Keeper" is put in the second place
      Then the tournament's player "Kim Keeper" has the order 35000

    Scenario: A place past the last of those in use is refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is put in the third place
      Then it is refused for breaking "Tournament.NoSuchPlace"

    Scenario: A place an archived player would make up is refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Pat Player" was added to it
      And the player "Pat Player" was archived
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is put in the third place
      Then it is refused for breaking "Tournament.NoSuchPlace"

    Scenario: Putting a player in a place with no room spaces the players out first
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Pat Player" was added to it
      And the player "Alex Another" was moved to the order 10001
      And the tournament is rebuilt from the stream
      When the player "Pat Player" is put in the second place
      Then it has recorded 2 events
      And the first thing it recorded is the players being spaced out
      And the second thing it recorded is a player being moved

    Scenario: Putting an archived player in a place is refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Alex Another" was archived
      And the tournament is rebuilt from the stream
      When the player "Alex Another" is put in the first place
      Then it is refused for breaking "TournamentPlayer.Archived"

    Scenario: Putting a player in a place in an archived tournament is refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And it was archived
      And the tournament is rebuilt from the stream
      When the player "Alex Another" is put in the first place
      Then it is refused for breaking "Tournament.Archived"

  Rule: Only a player there is, and one not archived, can be moved

    Scenario: Moving a player the tournament does not have is refused
      Given a stream where a tournament was created as "Spring Open"
      And the tournament is rebuilt from the stream
      When the player "tournament-player/123e4567-e89b-42d3-a456-426614174000" is moved up by their id
      Then it is refused for breaking "Tournament.NoSuchPlayer"

    Scenario: Moving an archived player is refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Alex Another" was archived
      And the tournament is rebuilt from the stream
      When the player "Alex Another" is moved up
      Then it is refused for breaking "TournamentPlayer.Archived"

  Rule: A player in an archived tournament cannot be moved

    Scenario: Moving a player in an archived tournament is refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And it was archived
      And the tournament is rebuilt from the stream
      When the player "Alex Another" is moved up
      Then it is refused for breaking "Tournament.Archived"

  Rule: How a stream where a player is moved is read

    Scenario: A move kept of a player the tournament does not have is passed over
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was moved to the order 5000
      And the last thing kept is of a player the tournament does not have
      When the tournament is rebuilt from the stream
      Then the tournament's player "Sam Someone" has the order 10000

    Scenario Outline: A move kept of a player there is that cannot be read is refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Sam Someone" was moved to the order 5000
      And the last thing kept has the player <thing> "<kept>"
      When the tournament is rebuilt from the stream
      Then it is refused for breaking "Tournament.Unreadable"

      Examples:
        | thing  | kept      |
        | order  | 0         |
        | order  | 1.5       |
        | moment | yesterday |

    Scenario: A spacing out kept with a moment that cannot be read is refused
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the players were spaced out
      And the last thing kept has the player moment "yesterday"
      When the tournament is rebuilt from the stream
      Then it is refused for breaking "Tournament.Unreadable"

    Scenario: A spacing out kept of a player the tournament does not have passes over them
      Given a stream where a tournament was created as "Spring Open"
      And the player "Sam Someone" was added to it
      And the player "Alex Another" was added to it
      And the player "Alex Another" was moved to the order 10001
      And the players were spaced out
      And the last thing kept is of a player the tournament does not have
      When the tournament is rebuilt from the stream
      Then the tournament's player "Sam Someone" has the order 10000
      And the tournament's player "Alex Another" has the order 20000
