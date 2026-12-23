@postgres
Feature: When each tournament last changed is kept, and is rebuilt from the events

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `listing.feature`, beside it.

  Background:
    Given the tournaments by website read model

  Rule: When a tournament, a competition and a game last changed is held

    A row says when it last changed, which is when the last event that changed
    it happened, and never when the row was written, so that making the read
    model again from the events gives the same moments. The API asks them and
    so asks the events nothing.

    A game has changed when an event about it was kept: added, corrected,
    moved, withdrawn, archived or restored. A competition has changed when
    anything was kept of its own events, or of its tournament's that are about
    it, and when its tournament's days, address or players change, since what
    is told of every competition says them. A tournament has changed when
    anything was kept of its own events or of any of its competitions'.

    Scenario: A tournament created is held as last changed when it was created
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      Then the tournament "Spring Open" is held as last changed at "2026-09-26T10:00:00Z"

    Scenario: A competition added is held as last changed when it was added
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      Then the competition "Block A" of "Spring Open" is held as last changed at "2026-09-26T10:00:00Z"

    Scenario: A game added is held as last changed when it was added
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      Then the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is held as last changed at "2026-09-30T10:00:00Z"

    Scenario: A game added changes its competition
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      Then the competition "Block A" of "Spring Open" is held as last changed at "2026-09-30T10:00:00Z"

    Scenario: A game added changes its tournament
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      Then the tournament "Spring Open" is held as last changed at "2026-09-30T10:00:00Z"

    Scenario: A game corrected is held as last changed when it was corrected
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is corrected at "2026-10-02T10:00:00Z"
      Then the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is held as last changed at "2026-10-02T10:00:00Z"

    Scenario: A game restored is held as last changed when it was restored
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is archived
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is restored at "2026-10-03T10:00:00Z"
      Then the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is held as last changed at "2026-10-03T10:00:00Z"

    Scenario: A change that happened before the last does not move it back
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is archived
      Then the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is held as last changed at "2026-09-30T10:00:00Z"

    Scenario: A game added changes the competition it is in and no other
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And the block "Block B" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      Then the competition "Block B" of "Spring Open" is held as last changed at "2026-09-26T10:00:00Z"

    Scenario: A game added does not change another game
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And a game is added to "Block A" of "Spring Open" at "2026-10-02T10:00:00Z"
      Then the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is held as last changed at "2026-09-30T10:00:00Z"
      And the competition "Block A" of "Spring Open" is held as last changed at "2026-10-02T10:00:00Z"

    Scenario: A tournament renamed is held as last changed when it was renamed
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is renamed "Autumn Open" at "2026-10-05T10:00:00Z"
      Then the tournament "Autumn Open" is held as last changed at "2026-10-05T10:00:00Z"

    Scenario: A tournament renamed changes what is told of its competitions
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And "Spring Open" is renamed "Autumn Open" at "2026-10-05T10:00:00Z"
      Then the competition "Block A" of "Spring Open" is held as last changed at "2026-10-05T10:00:00Z"

    Scenario: A tournament renamed does not change a game
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And "Spring Open" is renamed "Autumn Open" at "2026-10-05T10:00:00Z"
      Then the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is held as last changed at "2026-09-30T10:00:00Z"

    Scenario: A competition changed by its tournament is held as last changed when it was changed
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And the competition "Block A" of "Spring Open" is renamed "Block Z" at "2026-10-05T10:00:00.000Z"
      Then the competition "Block A" of "Spring Open" is held as last changed at "2026-10-05T10:00:00Z"

  Rule: Projecting the same events again changes nothing

    Scenario: A tournament's creation projected twice is one tournament
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      When its events are projected again
      And the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then 1 tournament is found

    Scenario: A game projected twice leaves the last game where it was
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      When the events of "Block A" of "Spring Open" are projected again
      And the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is held as last played at "2026-09-30T10:00:00Z"

    Scenario: A game's archiving projected twice leaves it archived
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is archived
      When the events of "Block A" of "Spring Open" are projected again
      And the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is not found

    Scenario: A game projected twice leaves when it last changed where it was
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      When the events of "Block A" of "Spring Open" are projected again
      Then the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is held as last changed at "2026-09-30T10:00:00Z"
      And the tournament "Spring Open" is held as last changed at "2026-09-30T10:00:00Z"

  Rule: The read model is rebuilt from the events alone

    Every scenario here says the rebuild did not fail as well as what the
    table holds afterwards, because a rebuild that fails is rolled back with
    the transaction it ran in, which leaves the table exactly as it was.

    Scenario: A tournament rebuilt is found as starting
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      When the read model is rebuilt from the events
      And the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then it is rebuilt without failing
      And "Spring Open" is found

    Scenario: A tournament rebuilt keeps when it was last played
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      When the read model is rebuilt from the events
      And the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then it is rebuilt without failing
      And "Spring Open" is held as last played at "2026-09-30T10:00:00Z"

    Scenario: A competition's games rebuilt before its tournament are still its games
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And the competitions' streams are to be rebuilt before the tournament's
      When the read model is rebuilt from the events
      And the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then it is rebuilt without failing
      And "Spring Open" is found

    Scenario: A rebuild holds when each last changed as the projection did
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      When the read model is rebuilt from the events
      Then it is rebuilt without failing
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is held as last changed at "2026-09-30T10:00:00Z"
      And the competition "Block A" of "Spring Open" is held as last changed at "2026-09-30T10:00:00Z"
      And the tournament "Spring Open" is held as last changed at "2026-09-30T10:00:00Z"

    Scenario: A competition's change rebuilt before its tournament still reaches the tournament
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And the competitions' streams are to be rebuilt before the tournament's
      When the read model is rebuilt from the events
      Then it is rebuilt without failing
      And the competition "Block A" of "Spring Open" is held as last changed at "2026-09-30T10:00:00Z"
      And the tournament "Spring Open" is held as last changed at "2026-09-30T10:00:00Z"

    Scenario: A tournament renamed later is held as last changed then once rebuilt
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And "Spring Open" is renamed "Autumn Open" at "2026-10-05T10:00:00Z"
      And the competitions' streams are to be rebuilt before the tournament's
      When the read model is rebuilt from the events
      Then it is rebuilt without failing
      And the tournament "Autumn Open" is held as last changed at "2026-10-05T10:00:00Z"
      And the competition "Block A" of "Spring Open" is held as last changed at "2026-10-05T10:00:00Z"
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is held as last changed at "2026-09-30T10:00:00Z"

    Scenario: An archived tournament rebuilt is not found
      Given a tournament "Spring Open" to start on "2026-10-10"
      And "Spring Open" is created by the account for "organiser@example.com"
      And "Spring Open" is archived
      When the read model is rebuilt from the events
      And the tournaments starting from "2026-10-02" to "2026-12-01" are looked for
      Then it is rebuilt without failing
      And "Spring Open" is not found

  Rule: A migration holds when each tournament was last played

    The tournaments held before this was kept are given it by the migration
    that makes room for it, from the games already held, so that the home page
    lists the week's results as soon as the site is deployed, with nobody
    having to remember to rebuild the read models.

    Scenario: A tournament with games is held as last played once migrated
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-29T10:00:00Z"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T15:00:00Z"
      And nothing is held of when "Spring Open" was last played, as it was before the migration
      When the migration holding when each tournament was last played is applied
      And the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is held as last played at "2026-09-30T15:00:00Z"

    Scenario: An archived game does not count once migrated
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And the game added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z" is archived
      And nothing is held of when "Spring Open" was last played, as it was before the migration
      When the migration holding when each tournament was last played is applied
      And the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is not found

    Scenario: The games of an archived competition do not count once migrated
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T10:00:00Z"
      And "Spring Open" has its competition "Block A" archived
      And nothing is held of when "Spring Open" was last played, as it was before the migration
      When the migration holding when each tournament was last played is applied
      And the tournaments played since "2026-09-25T10:00:00Z" are looked for
      Then "Spring Open" is not found

  Rule: A fingerprint changes with every event kept, whenever it says it happened

    It is made of how many events were kept and not of when, since a moment
    says nothing of something kept at the same moment as another, or kept by a
    slow transaction after a later one. When a tournament last changed moves
    only forwards, so a change that says it happened before the last would
    leave it as it was, and the export would not copy the tournament again.

    Scenario: A fingerprint changes when a competition keeps something that says it happened earlier
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T15:00:00Z"
      And the fingerprints of the tournaments have been asked for
      And the game added to "Block A" of "Spring Open" at "2026-09-30T15:00:00Z" is corrected at "2026-09-29T10:00:00Z"
      When the fingerprints of the tournaments are asked for
      Then the fingerprint of "Spring Open" has changed

    Scenario: A fingerprint stays the same while nothing is kept
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T15:00:00Z"
      And the fingerprints of the tournaments have been asked for
      When the fingerprints of the tournaments are asked for
      Then the fingerprint of "Spring Open" is as it was

  Rule: A fingerprint is as it was once the read model is rebuilt

    A rebuild hands every event of each stream over again, so a tournament
    rebuilt is held with as many events as it was, and the export does not copy
    it again for having been rebuilt.

    Scenario: A fingerprint is as it was once rebuilt
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T15:00:00Z"
      And the fingerprints of the tournaments have been asked for
      When the read model is rebuilt from the events
      And the fingerprints of the tournaments are asked for
      Then the fingerprint of "Spring Open" is as it was

  Rule: A migration holds how many events were kept of each tournament and competition

    The tournaments held before this was kept are given it by the migration
    that makes room for it, counted from the events already kept, so that each
    fingerprint is the one the export was last given, and nothing is copied
    again for the site having been deployed.

    Scenario: A fingerprint is as it was once migrated
      Given a tournament "Spring Open" to start on "2026-09-28"
      And "Spring Open" is created by the account for "organiser@example.com"
      And the block "Block A" is added to "Spring Open"
      And a game is added to "Block A" of "Spring Open" at "2026-09-30T15:00:00Z"
      And the fingerprints of the tournaments have been asked for
      And the events of "Spring Open" are in the event store
      And nothing is held of how many events were kept of "Spring Open", as it was before the migration
      When the migration holding how many events were kept of each tournament is applied
      And the fingerprints of the tournaments are asked for
      Then the fingerprint of "Spring Open" is as it was
