Feature: Anonymising a tournament's player

  A person who played in a tournament may ask for their name to be taken off
  the site. Their games stay: each was played against somebody else, whose
  results would go with them, so what changes is who the games were played by,
  and not what happened in them. The tournament records that the player was
  anonymised, in an event that holds nothing of the person, beside the events
  already kept that hold their name being rewritten to hold the anonymous one
  instead (`infrastructure/player_event_anonymising.feature`). Who may ask, and
  how a player is chosen, are the application's
  (`application/operations/tournaments/anonymising/anonymise_players.feature`).

  An anonymised player is called "Anonymised Player", followed by the uuid in
  their own id, and is found at "anonymised-player-" and the same uuid. The
  uuid comes from the id rather than being made afresh, so that the player
  reads back the same every time, and so that the rewriting can say what an
  event is to hold from the event alone; and since no two players have the same
  id, no two anonymised players have the same name or the same slug, which a
  tournament asks of its players. A world ranking name the player was given is
  the anonymous name too, and a player who was given none is known in the
  rankings by their name, which is now the anonymous one, so neither keeps the
  name the rankings knew them by. A player tied to a world ranking player is
  tied to nobody once anonymised, since the tie says who in the rankings they
  are. What the player represents, their handicap,
  their flag and their place in the list say nothing on their own of who they
  are, and stay as they were.

  A player is anonymised once: anonymising them again records nothing, so that
  whatever acts on it acts once. Once anonymised, they cannot be updated, with
  `TournamentPlayer.Anonymised`, since an update says the player's name again
  and would put a name back where one was taken away. A pair made from the
  player is a player of its own, which nothing links to the two it was made of
  (`application/operations/tournaments/its_players/add_pair.feature`), so it keeps its
  name unless it is anonymised too.

  A pair can be anonymised a side at a time, where the person who asked is one
  of its two and their partner did not ask. Its name is made again as a pair's
  name is (`value_objects/pair_name`), with "Anonymised Player" and the uuid in
  the pair's own id in place of that side, and the other side as it was, so
  that the partner keeps their name. Where the two shared a last name, said
  once, as "Peter & Rosie Landrebe" says it, the partner is given it whole:
  "Peter Landrebe". The pair is then anonymised as a player anonymised whole
  is: found at the anonymous slug, known in the rankings by its new name, tied
  to no world ranking player, and not to be updated. Its name can no longer be
  said from its id alone, so the event that records it holds the name, which
  holds nothing of the person. The partner may ask afterwards too, so a pair
  with a side anonymised can still be anonymised on its other side, or whole,
  either of which leaves it called by its id alone; anonymising the side
  anonymised already records nothing. A side is refused for a player whose name
  is not a pair's, for breaking `Tournament.NotAPair`. A pair whose new name
  would be longer than a player's name may be, since the anonymous name is
  longer than most, is anonymised whole: the person's name is taken off all the
  same, and the tournament keeps no name it could not read back.

  An archived player, and a player of an archived tournament, can be
  anonymised, unlike anything else that changes a player: archiving hides a
  player from the tournament's pages and keeps their name, and the name is what
  was asked to be taken away. A player the tournament does not have is refused
  for breaking `Tournament.NoSuchPlayer`.

  A moment is said in milliseconds.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970
    And a stream where a tournament was created as "Spring Open"
    And the player "Sam Someone" was added to it as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
    And the player "Alex Another" was added to it

  Rule: Anonymising a player is recorded, and holds nothing of the person

    Scenario: Anonymising a player records it
      Given the tournament is rebuilt from the stream
      When the player "Sam Someone" is anonymised
      Then it has recorded 1 event
      And the first thing it recorded is a player being anonymised

    Scenario: What anonymising recorded does not hold the player's name
      Given the tournament is rebuilt from the stream
      When the player "Sam Someone" is anonymised
      Then what it recorded does not contain "Sam Someone"

    Scenario: What anonymising recorded does not hold the player's world ranking name
      Given the player "Sam Someone" was updated to be known in the world rankings as "Samuel Someone"
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is anonymised
      Then what it recorded does not contain "Samuel Someone"

    Scenario: What anonymising recorded is recorded as done by whoever asked
      Given the tournament is rebuilt from the stream
      When the player "Sam Someone" is anonymised
      Then what it recorded was caused by "account/123e4567-e89b-42d3-a456-426614174000"

  Rule: An anonymised player is called by their id

    Scenario: An anonymised player is called anonymised, by their id
      Given the tournament is rebuilt from the stream
      When the player "Sam Someone" is anonymised
      Then the tournament has the player "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7"

    Scenario: An anonymised player is no longer called by their name
      Given the tournament is rebuilt from the stream
      When the player "Sam Someone" is anonymised
      Then the tournament has no player "Sam Someone"

    Scenario: An anonymised player is found at an anonymous slug, by their id
      Given the tournament is rebuilt from the stream
      When the player "Sam Someone" is anonymised
      Then the tournament's player "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7" has the slug "anonymised-player-7c9e6679-7425-40de-944b-e07fc1f90ae7"

    Scenario: An anonymised player given a world ranking name is known in the rankings by the anonymous name
      Given the player "Sam Someone" was updated to be known in the world rankings as "Samuel Someone"
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is anonymised
      Then the tournament's player "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7" has the world ranking name "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7"

    Scenario: An anonymised player given no world ranking name is known in the rankings by the anonymous name
      Given the tournament is rebuilt from the stream
      When the player "Sam Someone" is anonymised
      Then the tournament's player "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7" has the world ranking name "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7"

    Scenario: An anonymised player renamed before is called anonymised, whatever they were renamed to
      Given the player "Sam Someone" was updated to be called "Samantha Someone"
      And the tournament is rebuilt from the stream
      When the player "Samantha Someone" is anonymised
      Then the tournament has the player "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7"

    Scenario: A tournament rebuilt after the player was anonymised calls them anonymised
      Given the player "Sam Someone" was anonymised
      When the tournament is rebuilt from the stream
      Then the tournament has the player "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7"

    Scenario: An anonymised player tied to a world ranking player is tied to nobody
      Given the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "Chris Third" was added to it as "tournament-player/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a" with what they are to be
      And the tournament is rebuilt from the stream
      When the player "Chris Third" is anonymised
      Then the tournament's player "Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a" is tied to no world ranking player

    Scenario: A tournament rebuilt after a tied player was anonymised has them tied to nobody
      Given the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "Chris Third" was added to it as "tournament-player/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a" with what they are to be
      And the player "Chris Third" was anonymised
      When the tournament is rebuilt from the stream
      Then the tournament's player "Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a" is tied to no world ranking player

  Rule: Nothing else about the player or the tournament changes

    Scenario: The anonymised player keeps what they represent
      Given the player is to represent "Canterbury Croquet Club"
      And the player "Chris Third" was added to it as "tournament-player/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a" with what they are to be
      And the tournament is rebuilt from the stream
      When the player "Chris Third" is anonymised
      Then the tournament's player "Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a" represents "Canterbury Croquet Club"

    Scenario: The anonymised player keeps their handicap
      Given the player is to have the handicap "2.5"
      And the player "Chris Third" was added to it as "tournament-player/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a" with what they are to be
      And the tournament is rebuilt from the stream
      When the player "Chris Third" is anonymised
      Then the tournament's player "Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a" has the handicap "2.5"

    Scenario: The anonymised player keeps their flag
      Given the player is to fly the flag "au"
      And the player "Chris Third" was added to it as "tournament-player/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a" with what they are to be
      And the tournament is rebuilt from the stream
      When the player "Chris Third" is anonymised
      Then the tournament's player "Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a" flies the flag "au"

    Scenario: The anonymised player keeps their place in the list
      Given the tournament is rebuilt from the stream
      When the player "Sam Someone" is anonymised
      Then the tournament's first player is "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7"

    Scenario: Another player keeps their name
      Given the tournament is rebuilt from the stream
      When the player "Sam Someone" is anonymised
      Then the tournament has the player "Alex Another"

    Scenario: A pair made from the player keeps its name
      Given the player "Sam Someone & Alex Another" was added to it
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is anonymised
      Then the tournament has the player "Sam Someone & Alex Another"

  Rule: A player is anonymised once

    Scenario: Anonymising an anonymised player records nothing
      Given the player "Sam Someone" was anonymised
      And the tournament is rebuilt from the stream
      When the player "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7" is anonymised
      Then it has recorded 0 events

    Scenario: An anonymised player cannot be updated
      Given the player "Sam Someone" was anonymised
      And the tournament is rebuilt from the stream
      And the update calls the player "Sam Someone"
      When the player "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7" is updated
      Then it is refused for breaking "TournamentPlayer.Anonymised"

  Rule: Being archived does not keep a player from being anonymised

    Scenario: An archived player is anonymised
      Given the player "Sam Someone" was archived
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is anonymised
      Then it has recorded 1 event

    Scenario: A player of an archived tournament is anonymised
      Given it was archived
      And the tournament is rebuilt from the stream
      When the player "Sam Someone" is anonymised
      Then it has recorded 1 event

  Rule: Only a player the tournament has is anonymised

    Scenario: A player the tournament does not have is refused
      Given the tournament is rebuilt from the stream
      When the player "tournament-player/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f" is anonymised by their id
      Then it is refused for breaking "Tournament.NoSuchPlayer"

  Rule: Where the person is one side of a pair, the partner keeps their name

    Background:
      Given the player "Sam Someone & Alex Another" was added to it as "tournament-player/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"

    Scenario: Anonymising the first side of a pair keeps the second
      Given the tournament is rebuilt from the stream
      When the first side of the player "Sam Someone & Alex Another" is anonymised
      Then the tournament has the player "Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a & Alex Another"

    Scenario: Anonymising the second side of a pair keeps the first
      Given the tournament is rebuilt from the stream
      When the second side of the player "Sam Someone & Alex Another" is anonymised
      Then the tournament has the player "Sam Someone & Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"

    Scenario: A partner who shared a last name is given it whole
      Given the player "Peter & Rosie Landrebe" was added to it as "tournament-player/5e6f7a8b-9c0d-4e1f-8a2b-4c5d6e7f8a9b"
      And the tournament is rebuilt from the stream
      When the second side of the player "Peter & Rosie Landrebe" is anonymised
      Then the tournament has the player "Peter Landrebe & Anonymised Player 5e6f7a8b-9c0d-4e1f-8a2b-4c5d6e7f8a9b"

    Scenario: Anonymising a side of a pair records it
      Given the tournament is rebuilt from the stream
      When the first side of the player "Sam Someone & Alex Another" is anonymised
      Then it has recorded 1 event
      And the first thing it recorded is a player being anonymised

    Scenario: What anonymising a side recorded does not hold that side's name
      Given the tournament is rebuilt from the stream
      When the first side of the player "Sam Someone & Alex Another" is anonymised
      Then what it recorded does not contain "Sam Someone"

    Scenario: A pair with a side anonymised is found at an anonymous slug, by its id
      Given the tournament is rebuilt from the stream
      When the first side of the player "Sam Someone & Alex Another" is anonymised
      Then the tournament's player "Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a & Alex Another" has the slug "anonymised-player-0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"

    Scenario: A pair with a side anonymised is known in the rankings by its new name
      Given the tournament is rebuilt from the stream
      When the first side of the player "Sam Someone & Alex Another" is anonymised
      Then the tournament's player "Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a & Alex Another" has the world ranking name "Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a & Alex Another"

    Scenario: A tournament rebuilt after a side was anonymised calls the pair by its new name
      Given the first side of the player "Sam Someone & Alex Another" was anonymised
      When the tournament is rebuilt from the stream
      Then the tournament has the player "Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a & Alex Another"

    Scenario: A pair with a side anonymised cannot be updated
      Given the first side of the player "Sam Someone & Alex Another" was anonymised
      And the tournament is rebuilt from the stream
      And the update calls the player "Sam Someone & Alex Another"
      When the player "Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a & Alex Another" is updated
      Then it is refused for breaking "TournamentPlayer.Anonymised"

    Scenario: Anonymising the side anonymised already records nothing
      Given the first side of the player "Sam Someone & Alex Another" was anonymised
      And the tournament is rebuilt from the stream
      When the first side of the player "Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a & Alex Another" is anonymised
      Then it has recorded 0 events

    Scenario: Anonymising the other side afterwards calls the pair by its id alone
      Given the first side of the player "Sam Someone & Alex Another" was anonymised
      And the tournament is rebuilt from the stream
      When the second side of the player "Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a & Alex Another" is anonymised
      Then the tournament has the player "Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"

    Scenario: Anonymising the pair whole afterwards calls it by its id alone
      Given the first side of the player "Sam Someone & Alex Another" was anonymised
      And the tournament is rebuilt from the stream
      When the player "Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a & Alex Another" is anonymised
      Then the tournament has the player "Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"

    Scenario: A side of a player who is not a pair is refused
      Given the tournament is rebuilt from the stream
      When the first side of the player "Alex Another" is anonymised
      Then it is refused for breaking "Tournament.NotAPair"

    Scenario: A pair whose new name would be too long is anonymised whole
      Given the player "Al" paired with a partner whose name is 220 letters long was added to it as "tournament-player/1a2b3c4d-5e6f-4a7b-8c9d-0e1f2a3b4c5d"
      And the tournament is rebuilt from the stream
      When the first side of the pair with the long partner is anonymised
      Then the tournament has the player "Anonymised Player 1a2b3c4d-5e6f-4a7b-8c9d-0e1f2a3b4c5d"
