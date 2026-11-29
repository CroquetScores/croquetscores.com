Feature: Reading every event the site has kept, and keeping it as it was

  The site keeps what happened as events, each as JSON under a name, and it is
  being replaced by one written in Rust. What was kept is never rewritten, and
  the old site has to be able to read all of it again after a rollback, so the
  new one must read every event the old one kept and write back what it read as
  the same thing. "The same" is as Postgres holds it as jsonb: the same keys
  with the same values, in whatever order, with a key that was left out still
  left out and a key that was null still null.

  This is the specification of the Rust domain crate alone. The old site is not
  held to it: it ignores a key it does not know, and this refuses one.

  A name is kept for good, so each kind is known by the name it was kept under,
  written exactly, and a name nothing was kept under is refused and never
  passed through as though it were something.

  Refusing a key that is not known is deliberate, since a key nobody told the
  port about means the port is missing something. Production reading may need
  to be lenient about it, and to say so in a log, before the cutover: a
  rollback to the old site may append a field the Rust site does not know. That
  is not decided here.

  Rule: Each kind of event is known by the name it was kept under

    78 kinds are known, which are every kind the old site's registry names. A
    name is known whole and exactly: there is no kind that is the same name in
    another case, or with a version the old site never wrote. A name belongs to
    one kind and a kind has one name.

    Scenario Outline: A name is given back as it was kept
      Given the name "<name>"
      When the name is looked up
      Then the kind found is kept under "<name>"

      Examples:
        | name                                     |
        | account-registered                       |
        | account-brought-over                     |
        | account-email-address-confirmed          |
        | account-email-address-change-asked       |
        | account-email-address-changed            |
        | account-name-changed                     |
        | account-signed-in                        |
        | account-password-hashed-again            |
        | account-password-set                     |
        | account-google-account-linked            |
        | account-forgotten                        |
        | account-role-added                       |
        | account-api-key-created                  |
        | account-api-key-revoked                  |
        | account-api-key-limits-changed           |
        | account-role-removed                     |
        | commentary-started                       |
        | commentary-title-changed                 |
        | commentary-comment-added                 |
        | commentary-comment-edited                |
        | commentary-comment-deleted               |
        | competition-player-entered               |
        | competition-player-moved                 |
        | competition-players-spaced-out           |
        | competition-player-withdrawn             |
        | competition-player-withdrawal-reversed   |
        | competition-player-carry-forward-changed |
        | competition-player-removed               |
        | competition-bye-moved                    |
        | competition-bye-removed                  |
        | competition-game-added                   |
        | competition-game-archived                |
        | competition-game-moved                   |
        | competition-game-restored                |
        | competition-game-withdrawn               |
        | competition-game-withdrawal-reversed     |
        | competition-game-corrected               |
        | tournament-created                       |
        | tournament-updated                       |
        | tournament-archived                      |
        | tournament-restored                      |
        | tournament-player-added                  |
        | tournament-player-updated                |
        | tournament-player-archived               |
        | tournament-player-moved                  |
        | tournament-players-spaced-out            |
        | tournament-player-restored               |
        | tournament-block-added                   |
        | tournament-block-updated                 |
        | tournament-knockout-added                |
        | tournament-knockout-updated              |
        | tournament-swiss-added                   |
        | tournament-swiss-updated                 |
        | tournament-manager-added                 |
        | tournament-manager-removed               |
        | tournament-scorer-added                  |
        | tournament-scorer-removed                |
        | tournament-competition-archived          |
        | tournament-competition-restored          |
        | tournament-competition-moved             |
        | tournament-competitions-spaced-out       |
        | tournament-team-added                    |
        | tournament-team-updated                  |
        | tournament-team-archived                 |
        | tournament-team-restored                 |
        | tournament-team-moved                    |
        | tournament-teams-spaced-out              |
        | tournament-team-player-added             |
        | tournament-team-player-updated           |
        | tournament-team-player-archived          |
        | tournament-team-player-restored          |
        | tournament-team-player-moved             |
        | tournament-team-players-spaced-out       |
        | tournament-test-added                    |
        | tournament-test-updated                  |
        | manager-note-added                       |
        | manager-note-edited                      |
        | manager-note-deleted                     |

    Scenario: The kinds known are the kinds there are
      When the kinds known are counted
      Then there are 78 of them

    Scenario: Every kind is found under its own name
      When each kind is looked up by the name it is kept under
      Then each is found as itself

    Scenario: No two kinds are kept under one name
      When the names of the kinds are counted
      Then there are 78 different names

    Scenario Outline: A name nothing was kept under is refused
      Given the name "<name>"
      When the name is looked up
      Then it is refused with "EventRegistry.UnknownName"

      Examples:
        | name                   |
        | tournament-teleported  |
        | Tournament-Created     |
        | tournament-created-v99 |
        | tournament-created-    |
        | account-register       |
        |                        |
