@postgres
Feature: A competition of a tournament, as an app is told of it

  The API tells an app about one competition of a tournament, the two named by
  their ids (`competition.feature`), before it asks for the competition's
  standings or its games. A competition is answered with its id, its name,
  its kind — a block, a Swiss, a knockout or a test — where its page is on the
  public site, and when anything was last kept of it, so that an app can tell
  whether what it holds is out of date.

  It is asked of the read model that keeps what is in a tournament
  (`TournamentContents.feature`), and of nothing else. A tournament there is
  not is refused as `CompetitionOfTournamentForApps.NoSuchTournament`, and so
  is one that is archived, one on another website, and an id that is no id at
  all, since an app that mistyped an address has no use for a finer answer. A
  website there is not has no tournaments, so its tournaments are refused the
  same way. A competition there is not, in a tournament there is, is refused
  as `CompetitionOfTournamentForApps.NoSuchCompetition`, and so is one that is
  archived and one of another tournament. The tournament is looked for first,
  so a competition of a tournament there is not is refused for the tournament.

  A website, a tournament or a competition that is not text is refused as
  `CompetitionOfTournamentForApps.NotText` before anything is asked.

  It is for anybody, since tournaments are public, so nobody need be signed in
  to ask, and every scenario here asks with nobody signed in.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: A competition is answered as an app is told of it

    Scenario: A competition is answered with its id
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the tournament asked about is "Spring Open"
      And the competition asked about is "Block A" of "Spring Open"
      When the competition is asked for
      Then the competition answered has the id of the competition "Block A" of "Spring Open"

    Scenario: A competition is answered with its name
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the tournament asked about is "Spring Open"
      And the competition asked about is "Block A" of "Spring Open"
      When the competition is asked for
      Then the competition answered is called "Block A"

    Scenario Outline: A competition is answered with its kind
      Given "organiser@example.com" has added the <kind> "Final Stage" to "Spring Open"
      And the tournament asked about is "Spring Open"
      And the competition asked about is "Final Stage" of "Spring Open"
      When the competition is asked for
      Then the competition answered is a <answered>

      Examples:
        | kind     | answered |
        | block    | block    |
        | Swiss    | swiss    |
        | knockout | knockout |

    Scenario: A competition is answered with where its page is
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the tournament asked about is "Spring Open"
      And the competition asked about is "Block A" of "Spring Open"
      When the competition is asked for
      Then the competition answered is at the address "2026/ac/spring-open/competitions/block-a"

    Scenario: A competition is answered with when it was last changed
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the tournament asked about is "Spring Open"
      And the competition asked about is "Block A" of "Spring Open"
      When the competition is asked for
      Then the competition answered was last changed at "2026-09-26T10:00:00Z"

    Scenario: A competition restored is answered again
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      And "organiser@example.com" has restored the competition "Block A (1)" in "Spring Open"
      And the tournament asked about is "Spring Open"
      And the competition asked about is "Block A (1)" of "Spring Open"
      When the competition is asked for
      Then the competition answered is called "Block A (1)"

  Rule: A test is answered as a test

    Background:
      Given the tournament is to be played in the format "Teams"
      And "organiser@example.com" has created the tournament "Spring Tests"
      And "organiser@example.com" has added the team "Australia" to "Spring Tests"
      And "organiser@example.com" has added the team "England" to "Spring Tests"
      And "organiser@example.com" has added the test between "Australia" and "England" to "Spring Tests"
      And the tournament asked about is "Spring Tests"
      And the competition asked about is "AUS v ENG" of "Spring Tests"

    Scenario: A test is answered as a test
      When the competition is asked for
      Then the competition answered is a test

    Scenario: A test is answered with its two teams' short names
      When the competition is asked for
      Then the competition answered is called "AUS v ENG"

    Scenario: A test is answered with where its page is among the tests
      When the competition is asked for
      Then the competition answered is at the address "2026/ac/spring-tests/tests/aus-v-eng"

  Rule: A tournament that is not one here is refused

    Background:
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competition asked about is "Block A" of "Spring Open"

    Scenario: A tournament there is not is refused
      Given the tournament asked about is one there is not
      When the competition is asked for
      Then it is refused with "CompetitionOfTournamentForApps.NoSuchTournament"

    Scenario: Something that is no id is refused as a tournament there is not
      Given the tournament asked about has the id "not an id"
      When the competition is asked for
      Then it is refused with "CompetitionOfTournamentForApps.NoSuchTournament"

    Scenario: An archived tournament is refused
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the tournament asked about is "Spring Open"
      When the competition is asked for
      Then it is refused with "CompetitionOfTournamentForApps.NoSuchTournament"

    Scenario: A tournament on another website is refused
      Given the request came to "gateballscores.com"
      And the tournament asked about is "Spring Open"
      When the competition is asked for
      Then it is refused with "CompetitionOfTournamentForApps.NoSuchTournament"

    Scenario: A website there is not is refused as having no such tournament
      Given the request came to "example.com"
      And the tournament asked about is "Spring Open"
      When the competition is asked for
      Then it is refused with "CompetitionOfTournamentForApps.NoSuchTournament"

    Scenario: A tournament there is not is refused before its competition is looked for
      Given the tournament asked about is one there is not
      And the competition asked about is one there is not
      When the competition is asked for
      Then it is refused with "CompetitionOfTournamentForApps.NoSuchTournament"

  Rule: A competition that is not one of the tournament is refused

    Background:
      Given the tournament asked about is "Spring Open"

    Scenario: A competition there is not is refused
      Given the competition asked about is one there is not
      When the competition is asked for
      Then it is refused with "CompetitionOfTournamentForApps.NoSuchCompetition"

    Scenario: Something that is no id is refused as a competition there is not
      Given the competition asked about has the id "not an id"
      When the competition is asked for
      Then it is refused with "CompetitionOfTournamentForApps.NoSuchCompetition"

    Scenario: An archived competition is refused
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the competition asked about is "Block A" of "Spring Open"
      And "organiser@example.com" has archived the competition "Block A" in "Spring Open"
      When the competition is asked for
      Then it is refused with "CompetitionOfTournamentForApps.NoSuchCompetition"

    Scenario: A competition of another tournament is refused
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And "organiser@example.com" has added the block "Block A" to "Autumn Open"
      And the competition asked about is "Block A" of "Autumn Open"
      When the competition is asked for
      Then it is refused with "CompetitionOfTournamentForApps.NoSuchCompetition"

  Rule: What is not text is refused

    Background:
      Given "organiser@example.com" has added the block "Block A" to "Spring Open"
      And the tournament asked about is "Spring Open"
      And the competition asked about is "Block A" of "Spring Open"

    Scenario: A website that is not text is refused
      Given the request came to a website that is not text
      When the competition is asked for
      Then it is refused with "CompetitionOfTournamentForApps.NotText"

    Scenario: A tournament that is not text is refused
      Given the tournament asked about is not text
      When the competition is asked for
      Then it is refused with "CompetitionOfTournamentForApps.NotText"

    Scenario: A competition that is not text is refused
      Given the competition asked about is not text
      When the competition is asked for
      Then it is refused with "CompetitionOfTournamentForApps.NotText"
