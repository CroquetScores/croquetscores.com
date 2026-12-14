@postgres
Feature: The fingerprints of a website's tournaments

  Whoever copies a website's tournaments somewhere else, as the export does
  (`export_tournaments_cli.feature`), copies again only the ones that have
  changed since they last did. So the application answers a fingerprint for
  each tournament of the website asked about: a mark that is the same for as
  long as nothing more is kept of the tournament or of any of its
  competitions, and different once anything is. The mark says nothing else,
  so the scenarios here only compare one with another. A manager's note is
  kept apart from the tournament and is not copied, so writing one leaves the
  fingerprint as it was.

  It is made of what was kept and not of when it was kept, since a moment
  says nothing of something kept at the same moment as another, or kept by a
  slow transaction after a later one.

  An archived tournament is given no fingerprint, since it is not copied. A
  website there is not is refused as the website refuses it. Nobody need be
  signed in to ask, since tournaments are public, and every scenario here asks
  with nobody signed in.

  Converted from `TournamentFingerprints.feature`. A step that does something
  to a tournament or a competition does it to the one the scenario last made,
  in the words the Rust port's other features use, so a tournament on another
  website is made by saying first that the request came to it.

  These scenarios run against Postgres, with the application's event store and
  read models.

  Background:
    Given the application's tournaments
    And the moment "2026-09-26T10:00:00Z"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: Each tournament of the website is given a fingerprint

    Scenario: A tournament is given a fingerprint
      When the fingerprints of the tournaments are asked for
      Then "Spring Open" is given a fingerprint

    Scenario: Each tournament is given one fingerprint
      Given "organiser@example.com" has created the tournament "Autumn Open"
      When the fingerprints of the tournaments are asked for
      Then 2 fingerprints are answered

    Scenario: An archived tournament is given no fingerprint
      Given "organiser@example.com" has archived the tournament "Spring Open"
      When the fingerprints of the tournaments are asked for
      Then "Spring Open" is not given a fingerprint

    Scenario: A restored tournament is given a fingerprint again
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And "organiser@example.com" has restored the tournament "Spring Open"
      When the fingerprints of the tournaments are asked for
      Then "Spring Open" is given a fingerprint

  Rule: The fingerprints are of the website asked about

    Scenario: Another website's tournament is given no fingerprint
      Given the request came to "gateballscores.com"
      And "organiser@example.com" has created the tournament "Beach Open"
      When the fingerprints of the tournaments are asked for
      Then "Beach Open" is not given a fingerprint

    Scenario: A website's own tournament is given a fingerprint
      Given the request came to "gateballscores.com"
      And "organiser@example.com" has created the tournament "Beach Open"
      When the fingerprints of the tournaments on "gateballscores.com" are asked for
      Then "Beach Open" is given a fingerprint

    Scenario: A website with no tournaments is given no fingerprints
      When the fingerprints of the tournaments on "gateballscores.com" are asked for
      Then 0 fingerprints are answered

    Scenario: A website there is not is refused
      When the fingerprints of the tournaments on "example.com" are asked for
      Then it is refused with "Website.Unknown"

  Rule: A fingerprint changes when anything is kept of its tournament or its competitions, and not otherwise

    Scenario: A fingerprint stays the same while nothing is kept
      Given the fingerprints of the tournaments have been asked for
      When the fingerprints of the tournaments are asked for
      Then the fingerprint of "Spring Open" is as it was

    Scenario: A fingerprint changes when something is kept of the tournament
      Given the fingerprints of the tournaments have been asked for
      And "organiser@example.com" has added the player "Sam Someone"
      When the fingerprints of the tournaments are asked for
      Then the fingerprint of "Spring Open" has changed

    Scenario: A fingerprint changes when something is kept of one of its competitions
      Given "organiser@example.com" has added the block "Block A"
      And "organiser@example.com" has added the player "Sam Someone"
      And the fingerprints of the tournaments have been asked for
      And "organiser@example.com" has entered the player "Sam Someone" in "Block A"
      When the fingerprints of the tournaments are asked for
      Then the fingerprint of "Spring Open" has changed

    Scenario: A fingerprint stays the same when something is kept of another tournament
      Given "organiser@example.com" has created the tournament "Autumn Open"
      And the fingerprints of the tournaments have been asked for
      And "organiser@example.com" has added the player "Sam Someone"
      When the fingerprints of the tournaments are asked for
      Then the fingerprint of "Spring Open" is as it was

    Scenario: A fingerprint stays the same when a note is written to the tournament
      Given the fingerprints of the tournaments have been asked for
      And "organiser@example.com" has added the manager note "Bring a hat" to "Spring Open"
      When the fingerprints of the tournaments are asked for
      Then the fingerprint of "Spring Open" is as it was
