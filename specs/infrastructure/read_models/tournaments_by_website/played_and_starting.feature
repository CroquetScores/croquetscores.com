@postgres
Feature: A tournament is found as played, as starting, or as under way

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `listing.feature`, beside it.

  Background:
    Given the tournaments by website read model

  Rule: A tournament is found as played since a game was added to it

    Scenario: A tournament with a game added since the moment is found
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is found

    Scenario: A tournament whose last game was added before the moment is not found
      Given a tournament "Spring Open" to start on "2026-09-14"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-15T10:00:00Z"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is not found

    Scenario: A tournament with a game added at the moment itself is found
      Given a tournament "Spring Open" to start on "2026-09-24"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-25T10:00:00Z"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is found

    Scenario: A tournament with no games is not found as played
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is not found

    Scenario: When the last game was added is held
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-29T10:00:00Z"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T15:00:00Z"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is held as last played at "2026-09-30T15:00:00Z"

    Scenario: A tournament is found once however many games are added to it
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-29T10:00:00Z"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T15:00:00Z"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then 1 tournament is found

    Scenario Outline: A game in any kind of competition counts
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the <kind> "<competition>" is added to "Spring Open"
      And a game is added to "<competition>" of "Spring Open" at "2026-09-30T10:00:00Z"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is found

      Examples:
        | kind            | competition |
        | block           | Block A     |
        | knockout        | Main Event  |
        | losers knockout | Plate       |
        | Swiss           | Swiss Event |
        | test            | AUS v ENG   |

  Rule: Only games in use count

    Scenario: A tournament whose only recent game is archived is not found
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is archived
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is not found

    Scenario: An archived game is not when the last game was added
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-29T10:00:00Z"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T15:00:00Z"
      And the game added to "Block A" of "Spring Open" at "2026-09-30T15:00:00Z" is archived
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is held as last played at "2026-09-29T10:00:00Z"

    Scenario: A game restored counts from when it was restored
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is archived
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is restored at "2026-10-01T10:00:00Z"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is held as last played at "2026-10-01T10:00:00Z"

    Scenario: A game corrected counts from when it was corrected
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is corrected at "2026-10-01T10:00:00Z"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is held as last played at "2026-10-01T10:00:00Z"

    Scenario: The games of an archived competition do not count
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And "Spring Open" has its competition "Block A" archived
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is not found

    Scenario: The games of a competition restored count again
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And "Spring Open" has its competition "Block A" archived
      And "Spring Open" has its competition "Block A" restored
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is found

    Scenario: Archiving a competition leaves the last game of another as the last
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-29T10:00:00Z"
      And the block "Block B" is added to "Spring Open"
      And a game is added to "Block B" of "Spring Open" at "2026-09-30T15:00:00Z"
      And "Spring Open" has its competition "Block B" archived
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is held as last played at "2026-09-29T10:00:00Z"

    Scenario: A game in another tournament does not count
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And a tournament "Autumn Open" to start on "2026-09-28"
      And "Autumn Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Autumn Open"
      And a game is added to "Block A" of "Autumn Open" at "2026-09-30T10:00:00Z"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is not found

  Rule: The tournament played most lately comes first

    Scenario: The tournament with the latest game is first
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T15:00:00Z"
      And a tournament "Autumn Open" to start on "2026-09-26"
      And "Autumn Open" is created by the account for "organiser@example.com"
      And the block "Block B" is added to "Autumn Open"
      And a game is added to "Block B" of "Autumn Open" at "2026-09-30T10:00:00Z"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then the first tournament found is "Spring Open"
      And the second tournament found is "Autumn Open"

    Scenario: Tournaments last played at the same moment are found by name
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And a tournament "Autumn Open" to start on "2026-09-26"
      And "Autumn Open" is created by the account for "organiser@example.com"
      And the block "Block B" is added to "Autumn Open"
      And a game is added to "Block B" of "Autumn Open" at "2026-09-30T10:00:00Z"
      When the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then the first tournament found is "Autumn Open"
      And the second tournament found is "Spring Open"

  Rule: A tournament is found as starting on the day it starts

    Scenario: A tournament starting between the days is found
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is found

    Scenario: A tournament starting on the first day is found
      Given a tournament "Spring Open" to start on "2026-10-02"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is found

    Scenario: A tournament starting on the last day is found
      Given a tournament "Spring Open" to start on "2026-12-01"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is found

    Scenario: A tournament starting before the first day is not found
      Given a tournament "Spring Open" to start on "2026-10-01"
      And "Spring Open" to finish on "2026-10-04"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is not found

    Scenario: A tournament starting after the last day is not found
      Given a tournament "Spring Open" to start on "2026-12-02"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is not found

    Scenario: A tournament moved into the days is found
      Given a tournament "Spring Open" to start on "2027-03-06"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is updated to start on "2026-10-10"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is found

    Scenario: A tournament moved out of the days is not found
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is updated to start on "2027-03-06"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then "Spring Open" is not found

  Rule: A tournament is found as under way on any day from its start to its finish

    The upcoming tournaments are those under way on a day or starting after
    it, so a tournament that started before the first day is still found while
    it has not finished. The ends are both days it is played, so a tournament
    finishing on the first day is found, and one that finished the day before
    is not. Those that started before a day of its own are left out, so that a
    tournament played for weeks is not found for as long as it is played.

    Scenario: A tournament that started before the day it may start from is not found
      Given a tournament "Spring Open" to start on "2026-09-20"
      And "Spring Open" to finish on "2026-10-04"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments under way or starting from "2026-10-02" to "2026-12-01", started from "2026-09-30", are looked for
      Then "Spring Open" is not found

    Scenario: A tournament that started on the day it may start from is found
      Given a tournament "Spring Open" to start on "2026-09-30"
      And "Spring Open" to finish on "2026-10-04"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments under way or starting from "2026-10-02" to "2026-12-01", started from "2026-09-30", are looked for
      Then "Spring Open" is found

    Scenario: A tournament that started before the first day and finishes after it is found
      Given a tournament "Spring Open" to start on "2026-10-01"
      And "Spring Open" to finish on "2026-10-04"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments under way or starting from "2026-10-02" to "2026-12-01", started from "2026-09-01", are looked for
      Then "Spring Open" is found

    Scenario: A tournament finishing on the first day is found
      Given a tournament "Spring Open" to start on "2026-09-30"
      And "Spring Open" to finish on "2026-10-02"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments under way or starting from "2026-10-02" to "2026-12-01", started from "2026-09-01", are looked for
      Then "Spring Open" is found

    Scenario: A tournament finishing before the first day is not found
      Given a tournament "Spring Open" to start on "2026-09-29"
      And "Spring Open" to finish on "2026-10-01"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments under way or starting from "2026-10-02" to "2026-12-01", started from "2026-09-01", are looked for
      Then "Spring Open" is not found

    Scenario: A tournament starting after the last day is not found as under way
      Given a tournament "Spring Open" to start on "2026-12-02"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments under way or starting from "2026-10-02" to "2026-12-01", started from "2026-09-01", are looked for
      Then "Spring Open" is not found

    Scenario: A tournament that started first comes first
      Given a tournament "Autumn Open" to start on "2026-10-10"
      And "Autumn Open" is created by the account for "organiser@example.com"
      And a tournament "Spring Open" to start on "2026-10-01"
      And "Spring Open" to finish on "2026-10-04"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments under way or starting from "2026-10-02" to "2026-12-01", started from "2026-09-01", are looked for
      Then the first tournament found is "Spring Open"
      And the second tournament found is "Autumn Open"

  Rule: The tournament starting soonest comes first

    Scenario: The tournament starting soonest is first
      Given a tournament "Autumn Open" to start on "2026-11-07"
      And "Autumn Open" is created by the account for "organiser@example.com"
      And a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then the first tournament found is "Spring Open"
      And the second tournament found is "Autumn Open"

    Scenario: Tournaments starting on the same day are found by name
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      And a tournament "Autumn Open" to start on "2026-10-10"
      And "Autumn Open" is created by the account for "organiser@example.com"
      When the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then the first tournament found is "Autumn Open"
      And the second tournament found is "Spring Open"
