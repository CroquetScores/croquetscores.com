Feature: Recording an anonymising

  An administrator anonymises the players a person asked to have their name
  taken off (`application/operations/tournaments/anonymising/anonymise_players.feature`).
  What the site keeps of each tournament says only that its player was
  anonymised, and nothing of the person (`anonymise_player.feature`). So the
  administrator's own account of it is kept as well, as a thing of its own: an
  anonymising, which says which players were anonymised, by whom and when, and
  holds the administrator's comment, a copy of the email that asked for it
  among what it says, so that the site can say afterwards who asked and how it
  was checked.

  The comment names the person, as the email did. That is why an anonymising
  is kept apart from every tournament, under its own id, and is none of a
  tournament's events: those are read on the tournament's pages, listed to its
  administrator, and copied to the repository the tournaments are copied to,
  and the comment would put the name back where it was taken away. An
  anonymising is read by an administrator alone.

  The comment is kept as it was written, its lines and its spacing included,
  since it is a copy. Whether one was written, and how long it may be, is the
  application's to ask before anything is anonymised
  (`anonymise_players.feature`); the anonymising keeps what it is given. Each
  player is named as they were chosen: their tournament, their team where they
  played for one, and their own id, which is all that names a player across the
  site, and nothing of what they were called. A commentary or a manager note
  chosen to have the name taken out of it is named by its own id, and nothing
  of the name taken out, which the comment says already.

  The anonymising's id is given it by whatever records it, and names its
  stream. Recording it is its first event, naming the players, and where
  commentaries or notes were chosen, a second, naming them, so that an
  anonymising recorded before writing could be chosen is read as it was kept.
  Nothing is done to an anonymising once it is recorded.

  A moment is given as a count of milliseconds since the start of 1970, so that
  nothing here is about reading text, and is said as it is written, to the
  millisecond.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970
    And the player "tournament-player/2b3c4d5e-6f7a-4b8c-9d0e-1f2a3b4c5d6e" of the tournament "tournament/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b" is to be anonymised

  Rule: Recording an anonymising records it, as it was given

    Scenario: Recording an anonymising records it
      When the anonymising is recorded with the comment "Please take my name off."
      Then it has recorded 1 event
      And the first thing it recorded is players being anonymised

    Scenario: An anonymising is known by the id it was recorded with
      Given the anonymising id "anonymising/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      When the anonymising is recorded with the comment "Please take my name off."
      Then the anonymising is known by "anonymising/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"

    Scenario: An anonymising keeps its comment
      When the anonymising is recorded with the comment "Please take my name off."
      Then the anonymising's comment is "Please take my name off."

    Scenario: An anonymising keeps its comment's lines as they were written
      When the anonymising is recorded with the comment "From: Sam Someone\n\n  Please take my name off."
      Then the anonymising's comment is "From: Sam Someone\n\n  Please take my name off."

    Scenario: An anonymising keeps the player of a tournament
      When the anonymising is recorded with the comment "Please take my name off."
      Then the anonymising names the player "tournament-player/2b3c4d5e-6f7a-4b8c-9d0e-1f2a3b4c5d6e" of the tournament "tournament/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b"

    Scenario: An anonymising keeps the player of a team
      Given the player "team-player/3c4d5e6f-7a8b-4c9d-8e0f-2a3b4c5d6e7f" of the team "team/4d5e6f7a-8b9c-4d0e-9f1a-3b4c5d6e7f8a" of the tournament "tournament/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b" is to be anonymised
      When the anonymising is recorded with the comment "Please take my name off."
      Then the anonymising names the player "team-player/3c4d5e6f-7a8b-4c9d-8e0f-2a3b4c5d6e7f" of the team "team/4d5e6f7a-8b9c-4d0e-9f1a-3b4c5d6e7f8a" of the tournament "tournament/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b"

    Scenario: An anonymising keeps every player, in the order they were chosen
      Given the player "tournament-player/5e6f7a8b-9c0d-4e1f-8a2b-4c5d6e7f8a9b" of the tournament "tournament/9b2f6a4e-1d3c-4e5f-8a7b-6c5d4e3f2a1b" is to be anonymised
      When the anonymising is recorded with the comment "Please take my name off."
      Then the anonymising's second player is "tournament-player/5e6f7a8b-9c0d-4e1f-8a2b-4c5d6e7f8a9b"

    Scenario: An anonymising that chose no commentary or note records one event
      When the anonymising is recorded with the comment "Please take my name off."
      Then it has recorded 1 event

    Scenario: An anonymising that chose a commentary records the writing chosen second
      Given the commentary "commentary/6f7a8b9c-0d1e-4f2a-9b3c-5d6e7f8a9b0c" is to have the name taken out
      When the anonymising is recorded with the comment "Please take my name off."
      Then it has recorded 2 events
      And the second thing it recorded is writing being anonymised

    Scenario: An anonymising keeps the commentary chosen
      Given the commentary "commentary/6f7a8b9c-0d1e-4f2a-9b3c-5d6e7f8a9b0c" is to have the name taken out
      When the anonymising is recorded with the comment "Please take my name off."
      Then the anonymising names the commentary "commentary/6f7a8b9c-0d1e-4f2a-9b3c-5d6e7f8a9b0c"

    Scenario: An anonymising keeps the note chosen
      Given the note "manager-note/7a8b9c0d-1e2f-4a3b-8c4d-6e7f8a9b0c1d" is to have the name taken out
      When the anonymising is recorded with the comment "Please take my name off."
      Then the anonymising names the note "manager-note/7a8b9c0d-1e2f-4a3b-8c4d-6e7f8a9b0c1d"

    Scenario: An anonymising rebuilt from its stream keeps the commentary chosen
      Given the commentary "commentary/6f7a8b9c-0d1e-4f2a-9b3c-5d6e7f8a9b0c" is to have the name taken out
      And the anonymising was recorded with the comment "Please take my name off."
      When the anonymising is rebuilt from its stream
      Then the anonymising names the commentary "commentary/6f7a8b9c-0d1e-4f2a-9b3c-5d6e7f8a9b0c"

    Scenario: An anonymising is recorded as caused by the administrator
      When the anonymising is recorded with the comment "Please take my name off."
      Then the first thing it recorded was caused by "account/123e4567-e89b-42d3-a456-426614174000"

    Scenario: An anonymising is recorded at the moment it was recorded
      When the anonymising is recorded with the comment "Please take my name off."
      Then the first thing it recorded happened 1790416800000 milliseconds after the start of 1970

    Scenario: An anonymising rebuilt from its stream is as it was recorded
      Given the anonymising was recorded with the comment "Please take my name off."
      When the anonymising is rebuilt from its stream
      Then the anonymising's comment is "Please take my name off."

    Scenario: An anonymising rebuilt from its stream knows who recorded it
      Given the anonymising was recorded with the comment "Please take my name off."
      When the anonymising is rebuilt from its stream
      Then the anonymising was recorded by "account/123e4567-e89b-42d3-a456-426614174000"
