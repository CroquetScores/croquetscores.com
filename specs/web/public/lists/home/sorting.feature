@browser @postgres
Feature: The home page's tables are sorted by the column heading pressed

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `the_lists.feature`, beside it.

  Background:
    Given a viewport 1200 pixels wide
    And a site served as "croquetscores.com"
    And the server's clock reads "2026-10-02T10:00:00Z"
    And "organiser@example.com" has an account, confirmed

  Rule: Pressing a column heading sorts the table by it

    Background:
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2026-11-07"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-10"

    Scenario: The upcoming tournaments begin sorted by date
      When the home page is opened
      Then the column "Date" of the upcoming tournaments is marked as sorted from the smallest

    Scenario: The upcoming tournaments begin sorted by nothing else
      When the home page is opened
      Then the column "Name" of the upcoming tournaments is not marked as sorted

    Scenario: A column not sorted by sorts from the smallest
      Given the home page is open
      When the column "Name" of the upcoming tournaments is pressed
      Then the first of the upcoming tournaments is "Autumn Open"
      And the second of the upcoming tournaments is "Spring Open"

    Scenario: A column pressed is marked as sorted from the smallest
      Given the home page is open
      When the column "Name" of the upcoming tournaments is pressed
      Then the column "Name" of the upcoming tournaments is marked as sorted from the smallest

    Scenario: The country's column cannot be pressed to sort by it
      When the home page is opened
      Then the third column of the upcoming tournaments cannot be pressed

    Scenario: The column sorted by is turned round when pressed
      Given the home page is open
      When the column "Date" of the upcoming tournaments is pressed
      Then the first of the upcoming tournaments is "Autumn Open"
      And the second of the upcoming tournaments is "Spring Open"

    Scenario: A column turned round is marked as sorted from the largest
      Given the home page is open
      When the column "Date" of the upcoming tournaments is pressed
      Then the column "Date" of the upcoming tournaments is marked as sorted from the largest

    Scenario: A column pressed twice is turned round
      Given the home page is open
      And the column "Name" of the upcoming tournaments is pressed
      When the column "Name" of the upcoming tournaments is pressed
      Then the first of the upcoming tournaments is "Spring Open"
      And the second of the upcoming tournaments is "Autumn Open"

    Scenario: A column pressed three times is turned back
      Given the home page is open
      And the column "Name" of the upcoming tournaments is pressed
      And the column "Name" of the upcoming tournaments is pressed
      When the column "Name" of the upcoming tournaments is pressed
      Then the column "Name" of the upcoming tournaments is marked as sorted from the smallest

    Scenario: The column sorted by before is no longer marked
      Given the home page is open
      When the column "Name" of the upcoming tournaments is pressed
      Then the column "Date" of the upcoming tournaments is not marked as sorted

    Scenario: Sorting from the smallest is shown by an arrow pointing up
      Given the home page is open
      When the column "Name" of the upcoming tournaments is pressed
      Then the heading "Name" of the upcoming tournaments begins with an arrow pointing up

    Scenario: Sorting from the largest is shown by an arrow pointing down
      Given the home page is open
      And the column "Name" of the upcoming tournaments is pressed
      When the column "Name" of the upcoming tournaments is pressed
      Then the heading "Name" of the upcoming tournaments begins with an arrow pointing down

    Scenario: A column not sorted by has no arrow
      Given the home page is open
      When the column "Name" of the upcoming tournaments is pressed
      Then the heading "Date" of the upcoming tournaments has no arrow

    Scenario: Sorting from the smallest is said to a screen reader
      Given the home page is open
      When the column "Name" of the upcoming tournaments is pressed
      Then the column "Name" of the upcoming tournaments is announced as sorted ascending

    Scenario: Sorting from the largest is said to a screen reader
      Given the home page is open
      And the column "Name" of the upcoming tournaments is pressed
      When the column "Name" of the upcoming tournaments is pressed
      Then the column "Name" of the upcoming tournaments is announced as sorted descending

    Scenario: Rows alike in the column sorted by keep the order the list began in
      Given "organiser@example.com" has created the tournament "Summer Open"
      And the tournament "Summer Open" starts on "2026-10-10"
      And the home page is open
      When the column "Date" of the upcoming tournaments is pressed
      Then the second of the upcoming tournaments is "Spring Open"
      And the third of the upcoming tournaments is "Summer Open"

    Scenario: A table sorted stays sorted when the page is opened again at its address
      Given the home page is open
      And the column "Name" of the upcoming tournaments is pressed
      When the page is opened again at its address
      Then the first of the upcoming tournaments is "Autumn Open"

    Scenario: Going back is to the page as the device remembers it
      Given the home page is open
      And the column "Name" of the upcoming tournaments is pressed
      When the browser goes back
      Then the first of the upcoming tournaments is "Autumn Open"

  Rule: The recent results sort as the upcoming tournaments do, and apart from them

    Background:
      Given the server's clock reads "2026-09-19T10:00:00Z"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2026-09-28"
      And "organiser@example.com" has added the player "Sam Someone" to "Autumn Open"
      And "organiser@example.com" has added the player "Alex Another" to "Autumn Open"
      And "organiser@example.com" has added the block "Block A" to "Autumn Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Autumn Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Autumn Open"
      And "organiser@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-09-26"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
      And "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And the server's clock reads "2026-09-30T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Autumn Open"
      And the server's clock reads "2026-10-01T10:00:00Z"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the server's clock reads "2026-10-02T10:00:00Z"
      And "organiser@example.com" has created the tournament "Summer Open"
      And the tournament "Summer Open" starts on "2026-11-07"
      And "organiser@example.com" has created the tournament "Winter Open"
      And the tournament "Winter Open" starts on "2026-10-10"

    Scenario: The recent results begin marked as sorted by no column
      When the home page is opened
      Then no column of the recent results is marked as sorted

    Scenario: A column of the recent results sorts them
      Given the home page is open
      When the column "Name" of the recent results is pressed
      Then the first of the recent results is "Autumn Open"
      And the second of the recent results is "Spring Open"

    Scenario: The dates of the recent results sort from the earliest when first pressed
      Given the home page is open
      When the column "Date" of the recent results is pressed
      Then the column "Date" of the recent results is marked as sorted from the smallest

    Scenario: Sorting the recent results leaves the upcoming tournaments as they were
      Given the home page is open
      When the column "Name" of the recent results is pressed
      Then the first of the upcoming tournaments is "Winter Open"

    Scenario: Sorting the upcoming tournaments leaves the recent results as they were
      Given the home page is open
      When the column "Name" of the upcoming tournaments is pressed
      Then the first of the recent results is "Spring Open"

    Scenario: Each table keeps its own sorting
      Given the home page is open
      And the column "Name" of the recent results is pressed
      When the column "Name" of the upcoming tournaments is pressed
      Then the first of the recent results is "Autumn Open"
