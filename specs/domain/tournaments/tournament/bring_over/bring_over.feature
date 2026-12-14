Feature: Bringing a tournament over from the old sites

  A tournament brought over from the old sites (`ImportTournaments.feature`)
  begins as a created one does (`create.feature`), with everything creating
  says and every refusal creating makes, but for two things. The first is
  where it is found. A created tournament is found at a slug made from its name, and the
  first of its numbered forms that nobody has. A tournament brought over is
  found at the slug the old site gave it, since links to it are all over the
  web, and the old site had often renamed it since.

  The slug is given rather than made, and is not asked whether somebody else
  has it. The old sites never gave two tournaments of one year and one sport
  the same slug, and a tournament is brought over before the site has any
  tournament of its own. The year and the sport are the tournament's, as
  they are for a created one, so that the address still says when and what
  it was.

  The second is how far ahead it may finish. A created tournament finishes
  before the year after next, so that a year typed wrongly in its finish is
  caught as it is entered. A tournament brought over was entered long ago,
  and keeps the finish the old site gave it, so that a slip in its finish
  does not lose it, its games and the links to it. Its start is held as a
  created one's, the years counted from its start, since the old sites kept
  no moment a tournament was created at, so its start is always within them.

  Being brought over is recorded as its creation is, since the tournament
  rebuilt from it is a tournament like any other.

  This is the old site's behaviour, held to the same scenarios in the same words (a moment is said in milliseconds), and the port
  has to keep the same and refuse the same, since what it keeps is read by the old site after a
  rollback. A character that cannot be seen is written \u and four hexadecimal digits, and a line
  break \n.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1393632000000 milliseconds after the start of 1970

  Rule: A tournament brought over is found at the slug it is given

    Scenario: A tournament brought over is found at its year, its sport and the slug it was given
      Given the tournament is to start at 1393632000000 milliseconds after the start of 1970
      And the sport "ac"
      And the tournament name "Canterbury Open"
      When a tournament is brought over at the slug "canterbury-championships"
      Then the tournament is found at "2014/ac/canterbury-championships"

    Scenario: A tournament brought over at a numbered slug is found at it
      Given the tournament is to start at 1393632000000 milliseconds after the start of 1970
      And the sport "ac"
      And the tournament name "Canterbury Open"
      When a tournament is brought over at the slug "canterbury-open-1"
      Then the tournament is found at "2014/ac/canterbury-open-1"

    Scenario: A tournament brought over has been found nowhere else
      Given the tournament is to start at 1393632000000 milliseconds after the start of 1970
      And the sport "ac"
      And the tournament name "Canterbury Open"
      When a tournament is brought over at the slug "canterbury-championships"
      Then the tournament has been found at 1 address

    Scenario: A slug that is not one is refused as a slug is
      Given the tournament name "Canterbury Open"
      When a tournament is brought over at the slug ""
      Then it is refused for breaking "Slug.Empty"

  Rule: A tournament brought over is otherwise what it would be created as

    Scenario: Bringing a tournament over records its creation
      When a tournament is brought over at the slug "canterbury-open"
      Then it has recorded 1 event
      And the first thing it recorded is its creation

    Scenario: A tournament brought over has the name it was given
      Given the tournament name "Canterbury Open"
      When a tournament is brought over at the slug "canterbury-championships"
      Then the tournament is called "Canterbury Open"

    Scenario: Whoever brings a tournament over manages it
      When a tournament is brought over at the slug "canterbury-open"
      Then the account "account/123e4567-e89b-42d3-a456-426614174000" manages the tournament

    Scenario: A tournament brought over need be in no region
      Given the country "nz"
      And no region
      When a tournament is brought over at the slug "canterbury-open"
      Then the tournament is played in no region

    Scenario: A tournament brought over is refused what a created one is refused
      Given the tournament is to start at 1393804800000 milliseconds after the start of 1970
      And the tournament is to finish at 1393632000000 milliseconds after the start of 1970
      When a tournament is brought over at the slug "canterbury-open"
      Then it is refused for breaking "Tournament.FinishesBeforeStarts"

  Rule: A tournament brought over starts in a year written in four digits

    Scenario: A tournament that starts before the year 1000 is refused
      Given the tournament is to start at -30641760000000 milliseconds after the start of 1970
      And the tournament is to finish at -30641760000000 milliseconds after the start of 1970
      When a tournament is brought over at the slug "canterbury-open"
      Then it is refused for breaking "TournamentAddress.YearOutOfRange"

  Rule: A tournament brought over keeps the finish the old site gave it

    Scenario: A tournament that finishes after the year after next is brought over
      Given the tournament is to start at 1393632000000 milliseconds after the start of 1970
      And the tournament is to finish at 2245881600000 milliseconds after the start of 1970
      When a tournament is brought over at the slug "canterbury-open"
      Then it is not refused

  Rule: A tournament rebuilt from being brought over is found where it was brought over to

    Scenario: A tournament rebuilt from being brought over is found at the slug it was given
      Given the tournament is to start at 1393632000000 milliseconds after the start of 1970
      And the sport "ac"
      And a stream where a tournament was brought over at the slug "canterbury-championships"
      When the tournament is rebuilt from the stream
      Then the tournament is found at "2014/ac/canterbury-championships"
