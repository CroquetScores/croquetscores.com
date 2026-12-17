Feature: Reading every event the site has kept, and keeping it as it was

  The site keeps what happened as events, each as JSON under a name. What was
  kept is never rewritten, so the site must read every event it has kept and
  write back what it read as the same thing. "The same" is as Postgres holds it
  as jsonb: the same keys with the same values, in whatever order, with a key
  that was left out still left out and a key that was null still null.

  This is the specification of the domain crate alone, and it is being written
  one rule at a time. So far it holds the names events are kept under, that an
  event is written back as it was kept, what an event may leave out and what it
  may not, that a key the site has no field for is refused, who caused an event
  and when it happened, and the few words the site checks. What else a field
  holds is not looked into.

  Reading is done two ways. The first refuses a key the site has no field for,
  which is for the tests and for checking the site against what is kept, since
  such a key means the site is missing something. The second is for
  production: it reads what the site has a field for and says which keys it had
  none for, so that they can be logged, because refusing an event kept with
  such a key would make everything built from it unreadable.

  A name is kept for good, so each kind is known by the name it was kept under,
  written exactly, and a name nothing was kept under is refused and never
  passed through as though it were something.

  Rule: Each kind of event is known by the name it was kept under

    87 kinds are known. A name is known whole and exactly: there is no kind
    that is the same name in another case, or with a version that was never
    written. A name belongs to one kind and a kind has one name.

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
        | tournament-competition-made-block        |
        | tournament-competition-made-knockout     |
        | tournament-competition-made-swiss        |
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
        | commentary-started                       |
        | commentary-title-changed                 |
        | commentary-comment-added                 |
        | commentary-comment-edited                |
        | commentary-comment-deleted               |
        | manager-note-added                       |
        | manager-note-edited                      |
        | manager-note-deleted                     |
        | tournament-player-anonymised             |
        | tournament-team-player-anonymised        |
        | tournament-player-updated-v2             |
        | tournament-team-player-updated-v2        |
        | players-anonymised                       |
        | writing-anonymised                       |

    Scenario: The kinds known are the kinds there are
      When the kinds known are counted
      Then there are 87 of them

    Scenario: Every kind is found under its own name
      When each kind is looked up by the name it is kept under
      Then each is found as itself

    Scenario: No two kinds are kept under one name
      When the names of the kinds are counted
      Then there are 87 different names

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

  Rule: An event is written back as it was kept

    Every kind has an example under examples/, a file named for the kind that
    says what an event of it looks like with every field it can have. They are
    made up and hold nothing real. An event read from one and written again is
    the same as it was kept: the same keys with the same values, in whatever
    order.

    Scenario Outline: An event of each kind
      Given the kept event "<name>" as in its example
      When the event is read
      And the event is written
      Then what was written is what was kept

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
        | tournament-competition-made-block        |
        | tournament-competition-made-knockout     |
        | tournament-competition-made-swiss        |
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
        | commentary-started                       |
        | commentary-title-changed                 |
        | commentary-comment-added                 |
        | commentary-comment-edited                |
        | commentary-comment-deleted               |
        | manager-note-added                       |
        | manager-note-edited                      |
        | manager-note-deleted                     |
        | tournament-player-anonymised             |
        | tournament-team-player-anonymised        |
        | tournament-player-updated-v2             |
        | tournament-team-player-updated-v2        |
        | players-anonymised                       |
        | writing-anonymised                       |

    Scenario: Every kind has an example
      When the examples are listed
      Then there is an example for each of the 87 kinds

    Scenario: Nothing else has one
      When the examples are listed
      Then there is no example for any name that is not a kind

  Rule: A field an event can do without is left out when it was, and null when it was

    A field an event does not say is left out of what is kept, and not kept as
    null. Only one is ever kept as null, the most hoops a game is played to,
    where it says there is no most. The three are different things in what was
    kept, and stay different: a field that was left out is left out again, and
    one that was null is null again.

    Scenario Outline: A field that was left out stays left out
      Given the kept event "<name>" as in its example
      And it has no "<field>"
      When the event is read
      And the event is written
      Then what was written is what was kept

      Examples:
        | name                                     | field                 |
        | account-email-address-confirmed          | passwordHash          |
        | account-api-key-created                  | tournament            |
        | tournament-created                       | region                |
        | tournament-created                       | subtitle              |
        | tournament-created                       | levelTestsDrawn       |
        | tournament-updated                       | region                |
        | tournament-updated                       | subtitle              |
        | tournament-updated                       | levelTestsDrawn       |
        | tournament-player-added                  | representing          |
        | tournament-player-added                  | handicap              |
        | tournament-player-added                  | flag                  |
        | tournament-player-added                  | worldRankingName      |
        | tournament-player-added                  | worldRankingPlayerId  |
        | tournament-player-updated                | representing          |
        | tournament-player-updated                | handicap              |
        | tournament-player-updated                | flag                  |
        | tournament-player-updated                | worldRankingName      |
        | tournament-player-updated                | worldRankingPlayerId  |
        | tournament-block-added                   | maximumHoops          |
        | tournament-block-added                   | advantage             |
        | tournament-block-updated                 | maximumHoops          |
        | tournament-block-updated                 | advantage             |
        | tournament-knockout-added                | losersOfCompetitionId |
        | tournament-knockout-added                | losersOfRound         |
        | tournament-knockout-added                | maximumHoops          |
        | tournament-knockout-added                | advantage             |
        | tournament-knockout-updated              | maximumHoops          |
        | tournament-knockout-updated              | advantage             |
        | tournament-swiss-added                   | maximumHoops          |
        | tournament-swiss-added                   | advantage             |
        | tournament-swiss-updated                 | maximumHoops          |
        | tournament-swiss-updated                 | advantage             |
        | tournament-competition-archived          | name                  |
        | tournament-team-added                    | flag                  |
        | tournament-team-updated                  | flag                  |
        | tournament-team-player-added             | worldRankingName      |
        | tournament-team-player-added             | worldRankingPlayerId  |
        | tournament-team-player-updated           | worldRankingName      |
        | tournament-team-player-updated           | worldRankingPlayerId  |
        | tournament-player-updated-v2             | createdBy             |
        | tournament-player-updated-v2             | representing          |
        | tournament-player-updated-v2             | handicap              |
        | tournament-player-updated-v2             | flag                  |
        | tournament-player-updated-v2             | worldRankingName      |
        | tournament-player-updated-v2             | worldRankingPlayerId  |
        | tournament-player-anonymised             | name                  |
        | tournament-team-player-updated-v2        | createdBy             |
        | tournament-team-player-updated-v2        | worldRankingName      |
        | tournament-team-player-updated-v2        | worldRankingPlayerId  |
        | tournament-test-added                    | group                 |
        | tournament-test-added                    | maximumHoops          |
        | tournament-test-added                    | advantage             |
        | tournament-test-updated                  | group                 |
        | tournament-test-updated                  | maximumHoops          |
        | tournament-test-updated                  | advantage             |
        | competition-player-carry-forward-changed | matchWins             |
        | competition-player-carry-forward-changed | matchLosses           |
        | competition-player-carry-forward-changed | gameWins              |
        | competition-player-carry-forward-changed | gameLosses            |
        | competition-player-carry-forward-changed | hoopsFor              |
        | competition-player-carry-forward-changed | hoopsAgainst          |
        | competition-player-carry-forward-changed | netSf                 |
        | competition-game-corrected               | winnerId              |
        | competition-game-corrected               | loserId               |

    Scenario Outline: A most hoops that was null stays null
      Given the kept event "<name>" as in its example
      And its "maximumHoops" is null
      When the event is read
      And the event is written
      Then what was written is what was kept

      Examples:
        | name                        |
        | tournament-block-added      |
        | tournament-block-updated    |
        | tournament-knockout-added   |
        | tournament-knockout-updated |
        | tournament-swiss-added      |
        | tournament-swiss-updated    |
        | tournament-competition-made-block    |
        | tournament-competition-made-knockout |
        | tournament-competition-made-swiss    |
        | tournament-test-added       |
        | tournament-test-updated     |

    Scenario Outline: A null where the field can only be left out is refused
      Given the kept event "<name>" as in its example
      And its "<field>" is null
      When the event is read
      Then it is refused with "EventRegistry.Unreadable"

      Examples:
        | name                                     | field                 |
        | account-email-address-confirmed          | passwordHash          |
        | account-api-key-created                  | tournament            |
        | tournament-created                       | region                |
        | tournament-created                       | subtitle              |
        | tournament-created                       | levelTestsDrawn       |
        | tournament-updated                       | region                |
        | tournament-updated                       | subtitle              |
        | tournament-updated                       | levelTestsDrawn       |
        | tournament-player-added                  | representing          |
        | tournament-player-added                  | handicap              |
        | tournament-player-added                  | flag                  |
        | tournament-player-added                  | worldRankingName      |
        | tournament-player-added                  | worldRankingPlayerId  |
        | tournament-player-updated                | representing          |
        | tournament-player-updated                | handicap              |
        | tournament-player-updated                | flag                  |
        | tournament-player-updated                | worldRankingName      |
        | tournament-player-updated                | worldRankingPlayerId  |
        | tournament-block-added                   | advantage             |
        | tournament-block-updated                 | advantage             |
        | tournament-knockout-added                | losersOfCompetitionId |
        | tournament-knockout-added                | losersOfRound         |
        | tournament-knockout-added                | advantage             |
        | tournament-knockout-updated              | advantage             |
        | tournament-swiss-added                   | advantage             |
        | tournament-swiss-updated                 | advantage             |
        | tournament-competition-archived          | name                  |
        | tournament-team-added                    | flag                  |
        | tournament-team-updated                  | flag                  |
        | tournament-team-player-added             | worldRankingName      |
        | tournament-team-player-added             | worldRankingPlayerId  |
        | tournament-team-player-updated           | worldRankingName      |
        | tournament-team-player-updated           | worldRankingPlayerId  |
        | tournament-player-updated-v2             | createdBy             |
        | tournament-player-updated-v2             | representing          |
        | tournament-player-updated-v2             | handicap              |
        | tournament-player-updated-v2             | flag                  |
        | tournament-player-updated-v2             | worldRankingName      |
        | tournament-player-updated-v2             | worldRankingPlayerId  |
        | tournament-player-anonymised             | name                  |
        | tournament-team-player-updated-v2        | createdBy             |
        | tournament-team-player-updated-v2        | worldRankingName      |
        | tournament-team-player-updated-v2        | worldRankingPlayerId  |
        | tournament-test-added                    | group                 |
        | tournament-test-added                    | advantage             |
        | tournament-test-updated                  | group                 |
        | tournament-test-updated                  | advantage             |
        | competition-player-carry-forward-changed | matchWins             |
        | competition-player-carry-forward-changed | matchLosses           |
        | competition-player-carry-forward-changed | gameWins              |
        | competition-player-carry-forward-changed | gameLosses            |
        | competition-player-carry-forward-changed | hoopsFor              |
        | competition-player-carry-forward-changed | hoopsAgainst          |
        | competition-player-carry-forward-changed | netSf                 |
        | competition-game-corrected               | winnerId              |
        | competition-game-corrected               | loserId               |

  Rule: A field an event cannot do without is refused when it is missing or is not what it should be

    What was kept comes back from a table something else could have written to,
    so a field the event cannot do without that is not there is refused rather
    than guessed at, and one that is there and is not what the event says it is
    is refused the same: a name kept as a number is no more a name than a
    missing one. Who caused the event and when it happened are such fields.
    Something that is not an object at all is not an event either, and neither is
    a list of as many things as an event has fields.

    Scenario Outline: A field that is missing is refused
      Given the kept event "<name>" as in its example
      And it has no "<field>"
      When the event is read
      Then it is refused with "EventRegistry.Unreadable"

      Examples:
        | name                          | field        |
        | account-registered            | emailAddress |
        | account-api-key-created       | perMinute    |
        | tournament-created            | national     |
        | tournament-players-spaced-out | playerIds    |
        | tournament-knockout-added     | rounds       |
        | tournament-competition-made-block    | advantage |
        | tournament-competition-made-knockout | advantage |
        | tournament-competition-made-swiss    | advantage |
        | account-signed-in             | createdBy    |
        | account-signed-in             | occurredAt   |
        | tournament-player-updated     | createdBy    |
        | tournament-team-player-updated | createdBy   |

    Scenario Outline: A field that is not what it should be is refused
      Given the kept event "<name>" as in its example
      And its "<field>" is given as <what>
      When the event is read
      Then it is refused with "EventRegistry.Unreadable"

      Examples:
        | name                          | field         | what |
        | account-registered            | emailAddress  | a number |
        | account-registered            | emailAddress  | a yes or no |
        | account-registered            | emailAddress  | a list of texts |
        | account-api-key-created       | perMinute     | a text |
        | tournament-created            | national      | a text |
        | tournament-created            | national      | a number |
        | tournament-players-spaced-out | playerIds     | a text |
        | tournament-players-spaced-out | playerIds     | a list of numbers |
        | tournament-knockout-added     | rounds        | a list of texts |
        | tournament-created            | subtitle      | a number |
        | tournament-block-added        | advantage     | a text |
        | tournament-knockout-added     | losersOfRound | a text |
        | tournament-block-added        | maximumHoops  | a text |
        | account-signed-in             | createdBy     | a number |
        | account-signed-in             | occurredAt    | a number |

    Scenario Outline: A field that cannot be null is refused when it is
      Given the kept event "<name>" as in its example
      And its "<field>" is null
      When the event is read
      Then it is refused with "EventRegistry.Unreadable"

      Examples:
        | name                    | field |
        | account-registered      | emailAddress |
        | account-api-key-created | perMinute |
        | tournament-created      | national |

    Scenario Outline: What is not an object is refused
      Given the kept event "<name>" is given as <what>
      When the event is read
      Then it is refused with "EventRegistry.Unreadable"

      Examples:
        | name               | what |
        | tournament-created | nothing |
        | tournament-created | a number |
        | tournament-created | a text |
        | tournament-created | an empty list |

    Scenario: A list of what an event says, in order, is not an event
      Given the kept event "account-signed-in" is a list of what its example says
      When the event is read
      Then it is refused with "EventRegistry.Unreadable"

  Rule: A key the site has no field for is refused

    An event written back without such a key would no longer say what it was
    kept saying. So it is refused, rather than read and quietly dropped, since
    such a key means the site is missing something.

    Scenario Outline: A key no field is named for
      Given the kept event "<name>" as in its example
      And it has an extra key "<key>"
      When the event is read
      Then it is refused with "EventRegistry.UnknownKey"

      Examples:
        | name                   | key      |
        | account-name-changed   | nickname |
        | account-signed-in      | name     |
        | tournament-created     | Name     |
        | competition-game-added | foo      |
        | manager-note-deleted   | text     |

  Rule: An event with a key the site has no field for can be read all the same, and says which

    There is a second way to read an event, for production, which reads what
    the site has a field for and gives back the keys it had none for, to be
    said in a log, so that one such event does not make everything built from
    it unreadable. It is the same as the first in everything else: what is
    wrong with an event is refused as before. Reading is not writing: an event
    that was kept is not written again from what is read, so a key left out of
    what is written back from one read this way loses nothing that was kept. The
    one thing that changes a kept event is forgetting an account, which has to
    edit what was kept in place and not write the event from what is read here.

    Scenario Outline: An event with a key no field is named for is read, and the key is named
      Given the kept event "<name>" as in its example
      And it has an extra key "<key>"
      When the event is read leniently
      Then it is not refused
      And the keys it had no field for are "<key>"

      Examples:
        | name                   | key      |
        | account-name-changed   | nickname |
        | account-signed-in      | name     |
        | tournament-created     | Name     |
        | competition-game-added | foo      |
        | manager-note-deleted   | text     |

    Scenario: Every key without a field is named, in order
      Given the kept event "tournament-created" as in its example
      And it has an extra key "zebra"
      And it has an extra key "apple"
      When the event is read leniently
      Then the keys it had no field for are "apple, zebra"

    Scenario Outline: An event with a field for every key has none named
      Given the kept event "<name>" as in its example
      When the event is read leniently
      Then it is not refused
      And it had a field for every key

      Examples:
        | name                   |
        | account-signed-in      |
        | tournament-created     |
        | competition-game-added |

    Scenario: A key without a field is not written back
      Given the kept event "account-name-changed" as in its example
      And it has an extra key "nickname"
      When the event is read leniently
      And the event is written
      Then there is no "nickname" in what was written

    Scenario Outline: What is wrong with an event is refused all the same
      Given the kept event "<name>" as in its example
      And its "<field>" is given as <what>
      When the event is read leniently
      Then it is refused with "EventRegistry.Unreadable"

      Examples:
        | name               | field        | what     |
        | account-registered | emailAddress | a number |
        | tournament-created | national     | a text   |
        | account-signed-in  | createdBy    | a number |

    Scenario: A missing field is refused all the same
      Given the kept event "account-registered" as in its example
      And it has no "emailAddress"
      When the event is read leniently
      Then it is refused with "EventRegistry.Unreadable"

    Scenario Outline: What is not an object is refused all the same
      Given the kept event "<name>" is given as <what>
      When the event is read leniently
      Then it is refused with "EventRegistry.Unreadable"

      Examples:
        | name               | what    |
        | tournament-created | nothing |
        | tournament-created | a text  |

    Scenario: A list of what an event says, in order, is refused all the same
      Given the kept event "account-signed-in" is a list of what its example says
      When the event is read leniently
      Then it is refused with "EventRegistry.Unreadable"

  Rule: When an event happened is a moment, in UTC, to the millisecond

    Every moment kept is written as `2026-09-17T09:00:00.000Z`. Nothing was
    ever kept in another form, so another form is not an event of the site's.

    Scenario: A leap day is a moment
      Given the kept event "account-signed-in" as in its example
      And its "occurredAt" is the text "2024-02-29T12:30:45.678Z"
      When the event is read
      And the event is written
      Then what was written is what was kept

    Scenario Outline: A moment not written that way is refused
      Given the kept event "account-signed-in" as in its example
      And its "occurredAt" is the text "<moment>"
      When the event is read
      Then it is refused with "EventRegistry.Unreadable"

      Examples:
        | moment                        | because |
        | 2026-01-01T00:00:00Z          | there is no fraction |
        | 2026-01-01T00:00:00.000000Z   | the fraction is six digits |
        | 2026-01-01T00:00:00.000+10:00 | it is not in UTC |
        | 2026-01-01T00:00:00.000z      | the Z is lower case |
        | 2026-01-01 00:00:00.000Z      | there is a space for the T |
        | 2026-02-30T00:00:00.000Z      | there is no such day |
        | 2026-02-29T00:00:00.000Z      | it is not a leap year |
        | 2026-13-01T00:00:00.000Z      | there is no such month |
        | 2026-01-01T24:00:00.000Z      | there is no such hour |
        | yesterday-ish                 | it is not a moment |
        |                               | it is nothing |

  Rule: Who caused an event is an account, where an account caused it

    An account is written as the word account, a slash, and a uuid in its plain
    form, which is lower case. Another kind of thing, or a uuid in capitals, is
    not an account and is not quietly made into one.

    Every kind says the account that caused it but two. A player of a
    tournament, or of one of its teams, follows the rankings when they rename
    the world ranking player the player is tied to, and nobody asks for that
    (`follow_world_ranking_rename.feature`). So the updates of a player that
    can be caused by no account, `tournament-player-updated-v2` and
    `tournament-team-player-updated-v2`, leave who caused them out where none
    did, and say the account where one did. Nothing is written in its place,
    since what is written there is an account. A manager's update is written
    in them too, with the manager's account, so the first versions are read,
    as everything kept is, but no longer written. The first versions cannot
    leave who caused them out, as no other kind can, since every one of them
    kept was caused by an account.

    Scenario Outline: Who caused an update that can be caused by no account is an account, where it is said
      Given the kept event "<name>" as in its example
      And its "createdBy" is the text "site"
      When the event is read
      Then it is refused with "EventRegistry.Unreadable"

      Examples:
        | name                              |
        | tournament-player-updated-v2      |
        | tournament-team-player-updated-v2 |

    Scenario Outline: Who caused it is not an account
      Given the kept event "account-signed-in" as in its example
      And its "createdBy" is the text "<who>"
      When the event is read
      Then it is refused with "EventRegistry.Unreadable"

      Examples:
        | who                                             | because |
        | tournament/00000000-0000-4000-8000-000000000001 | it is another kind of thing |
        | 00000000-0000-4000-8000-000000000001            | it has no kind |
        | account/00000000-0000-4000-8000-00000000000A    | the uuid is in capitals |
        | account/00000000-0000-4000-8000-00000000000g    | the uuid is not hex |
        | account/00000000-0000-4000-8000-0000000001      | the uuid is short |
        | account/not-a-uuid                              | it is no uuid |
        | account/                                        | there is nothing after the slash |
        | account                                         | there is no slash |
        |                                                 | it is nothing |

  Rule: A word the site checks is one of the words it knows

    Three fields are checked for what they say, where every other is only
    checked for being text: a role, a tie break and the direction a game is
    moved in. What any other text says is not looked into.

    Scenario Outline: A word the site knows
      Given the kept event "<name>" as in its example
      And its "<field>" is the text "<word>"
      When the event is read
      And the event is written
      Then what was written is what was kept

      Examples:
        | name                     | field     | word |
        | account-role-added       | role      | administrator |
        | account-role-added       | role      | ac-world-ranking-officer |
        | account-role-removed     | role      | gc-world-ranking-officer |
        | tournament-block-added   | tieBreak  | net-games-net-hoops-who-beat-who |
        | tournament-block-updated | tieBreak  | who-beat-who |
        | tournament-block-added   | tieBreak  | other |
        | competition-game-moved   | direction | up |
        | competition-game-moved   | direction | down |

    Scenario Outline: A word the site does not know is refused
      Given the kept event "<name>" as in its example
      And its "<field>" is the text "<word>"
      When the event is read
      Then it is refused with "EventRegistry.Unreadable"

      Examples:
        | name                     | field     | word |
        | account-role-added       | role      | Administrator |
        | account-role-added       | role      | owner |
        | account-role-removed     | role      | |
        | tournament-block-added   | tieBreak  | bogus |
        | tournament-block-updated | tieBreak  | Other |
        | competition-game-moved   | direction | sideways |
        | competition-game-moved   | direction | UP |
