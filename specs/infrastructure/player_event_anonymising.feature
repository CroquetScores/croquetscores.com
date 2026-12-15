@postgres
Feature: Rewriting a player's name out of a tournament's events as they are anonymised

  A kept event is never changed: the event log is only ever added to, and the
  read models, the accounts and the tournaments are all made from it. There
  are two exceptions, both made so that something of a person is kept no
  longer. The first is forgetting an account (`account_keys.feature`). This is
  the second: anonymising a player of a tournament, or a player in one of its
  teams (`domain/tournaments/tournament/anonymise_player`,
  `domain/tournaments/tournament/anonymise_team_player`).

  As the event recording that a player was anonymised is kept, in the same
  transaction, every earlier event of the tournament that holds that player's
  name is rewritten to hold what an anonymised player is called instead, so
  that the tournament's events read back hold nothing of the person, and a
  rebuild of the read models makes the same anonymous name the anonymising
  gave them. A rewriting that is not kept is not done: when the keeping is
  refused, or the transaction does not finish, every event is as it was.

  The events rewritten are those that added the player and those that updated
  them, in either version of an update (`events.feature`), in the tournament's own stream, and in them the fields that hold the
  player's name, the slug made from it, and the name the world rankings know
  the player by. Each becomes what the tournament calls the player once
  anonymised: "Anonymised Player" and the uuid in their id for the name and the
  world ranking name, and "anonymised-player-" and the same uuid for the slug. A
  world ranking name that was never given is left not given, since a player
  with none is known in the rankings by their name, which is now the anonymous
  one. The world ranking player the player was tied to, where they were tied to
  one, is taken out too, since the tie says who in the rankings they are: the
  field is left out, as it is for a player tied to nobody, since a field that
  is there is never null. Nothing
  else of any event is changed: not what the player represents,
  their handicap, their flag or their place, not another player's events, not
  the tournament's own, and not any event of another tournament, a player of
  the same name among them. No event is taken away, and none is added but the
  one that records the anonymising. A field that already holds what it is to
  be rewritten to is left as it is, so that anonymising twice writes nothing
  the second time.

  What a commentary, a comment or a manager note says was written by a person
  and is kept as it was written; it is not a player's name kept as one, and is
  not rewritten here. Nor is anything outside the events table: a backup
  written before still has the name (`backup_cli.feature`), and so do the
  tables whose names begin with "import" (`AI.md` §9).

  A tournament's events are not encrypted, as an account's are, since nothing
  in them was thought personal when they were first kept. So the name is
  rewritten as it is kept, as plain text.

  Background:
    Given an event store in Postgres
    And a tournament is kept as created as "Spring Open"

  Rule: The player's name is rewritten in the events that added them and updated them

    Scenario: The event that added the player holds the anonymous name
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      When the player "Sam Someone" is kept as anonymised
      Then the event that added the player holds the name "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7"

    Scenario: The event that added the player holds the anonymous slug
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      When the player "Sam Someone" is kept as anonymised
      Then the event that added the player holds the slug "anonymised-player-7c9e6679-7425-40de-944b-e07fc1f90ae7"

    Scenario: The event that added the player holds the anonymous name as their world ranking name
      Given the player is to have the world ranking name "Samuel Someone"
      And the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      When the player "Sam Someone" is kept as anonymised
      Then the event that added the player holds the world ranking name "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7"

    Scenario: The event that added a player with no world ranking name still holds none
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      When the player "Sam Someone" is kept as anonymised
      Then the event that added the player holds no world ranking name

    Scenario: The event that updated the player holds the anonymous name
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the player "Sam Someone" is kept as updated to be called "Samantha Someone"
      When the player "Samantha Someone" is kept as anonymised
      Then the event that updated the player holds the name "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7"

    Scenario: The event that updated the player holds the anonymous name as their world ranking name
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the player "Sam Someone" is kept as updated to be known in the world rankings as "Samuel Someone"
      When the player "Sam Someone" is kept as anonymised
      Then the event that updated the player holds the world ranking name "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7"

    Scenario: Nothing kept of the tournament's events holds the player's name
      Given the player "Sam Someone" is kept as added to the tournament
      And the player "Sam Someone" is kept as updated to be called "Samantha Someone"
      When the player "Samantha Someone" is kept as anonymised
      Then nothing kept of the tournament's events contains "Sam Someone"

    Scenario: Nothing kept of the tournament's events holds a name the player was changed to
      Given the player "Sam Someone" is kept as added to the tournament
      And the player "Sam Someone" is kept as updated to be called "Samantha Someone"
      When the player "Samantha Someone" is kept as anonymised
      Then nothing kept of the tournament's events contains "Samantha Someone"

    Scenario: Nothing kept of the tournament's events holds the player's world ranking name
      Given the player is to have the world ranking name "Samuel Someone"
      And the player "Sam Someone" is kept as added to the tournament
      When the player "Sam Someone" is kept as anonymised
      Then nothing kept of the tournament's events contains "Samuel Someone"

    Scenario: The event that added the player holds no world ranking player
      Given the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      When the player "Sam Someone" is kept as anonymised
      Then the event that added the player holds no world ranking player

    Scenario: The event that updated the player holds no world ranking player
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the player "Sam Someone" is kept as updated to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      When the player "Sam Someone" is kept as anonymised
      Then the event that updated the player holds no world ranking player

    Scenario: Nothing kept of the tournament's events holds the world ranking player the player was tied to
      Given the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "Sam Someone" is kept as added to the tournament
      And the player "Sam Someone" is kept as updated to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      When the player "Sam Someone" is kept as anonymised
      Then nothing kept of the tournament's events contains "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"

  Rule: A player in a team has their name rewritten in the events that added them and updated them

    Background:
      Given the team "Australia" is kept as added to the tournament

    Scenario: The event that added the player in a team holds the anonymous name
      Given the player "Sam Someone" is kept as added to the team "Australia" as "team-player/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f"
      When the player "Sam Someone" of the team "Australia" is kept as anonymised
      Then the event that added the player holds the name "Anonymised Player 5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f"

    Scenario: The event that added the player in a team holds the anonymous slug
      Given the player "Sam Someone" is kept as added to the team "Australia" as "team-player/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f"
      When the player "Sam Someone" of the team "Australia" is kept as anonymised
      Then the event that added the player holds the slug "anonymised-player-5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f"

    Scenario: The event that added the player in a team holds the anonymous name as their world ranking name
      Given the player is to have the world ranking name "Samuel Someone"
      And the player "Sam Someone" is kept as added to the team "Australia" as "team-player/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f"
      When the player "Sam Someone" of the team "Australia" is kept as anonymised
      Then the event that added the player holds the world ranking name "Anonymised Player 5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f"

    Scenario: The event that updated the player in a team holds the anonymous name
      Given the player "Sam Someone" is kept as added to the team "Australia" as "team-player/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f"
      And the player "Sam Someone" of the team "Australia" is kept as updated to be called "Samantha Someone"
      When the player "Samantha Someone" of the team "Australia" is kept as anonymised
      Then the event that updated the player holds the name "Anonymised Player 5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f"

    Scenario: The event that updated the player in a team holds the anonymous name as their world ranking name
      Given the player "Sam Someone" is kept as added to the team "Australia" as "team-player/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f"
      And the player "Sam Someone" of the team "Australia" is kept as updated to be known in the world rankings as "Samuel Someone"
      When the player "Sam Someone" of the team "Australia" is kept as anonymised
      Then the event that updated the player holds the world ranking name "Anonymised Player 5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f"

    Scenario: Nothing kept of the tournament's events holds the name of the player in a team
      Given the player "Sam Someone" is kept as added to the team "Australia"
      When the player "Sam Someone" of the team "Australia" is kept as anonymised
      Then nothing kept of the tournament's events contains "Sam Someone"

    Scenario: The event that added the player in a team holds no world ranking player
      Given the player is to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      And the player "Sam Someone" is kept as added to the team "Australia" as "team-player/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f"
      When the player "Sam Someone" of the team "Australia" is kept as anonymised
      Then the event that added the player holds no world ranking player

    Scenario: The event that updated the player in a team holds no world ranking player
      Given the player "Sam Someone" is kept as added to the team "Australia" as "team-player/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f"
      And the player "Sam Someone" of the team "Australia" is kept as updated to be tied to the world ranking player "ac-world-ranking-id/0b7c2d4e-8f1a-4c3b-9e5d-6a7f8b9c0d1e"
      When the player "Sam Someone" of the team "Australia" is kept as anonymised
      Then the event that updated the player holds no world ranking player

  Rule: Nothing else of any event is changed

    Scenario Outline: The event that added the player keeps <what>
      Given the player is to <given>
      And the player "Sam Someone" is kept as added to the tournament
      When the player "Sam Someone" is kept as anonymised
      Then the event that added the player still holds <what> as it was kept

      Examples:
        | given                               | what                       |
        | represent "Canterbury Croquet Club" | what the player represents |
        | have the handicap "2.5"             | the player's handicap      |
        | fly the flag "au"                   | the player's flag          |

    Scenario: The event that added the player keeps their place in the list
      Given the player "Sam Someone" is kept as added to the tournament
      When the player "Sam Someone" is kept as anonymised
      Then the event that added the player still holds the player's place as it was kept

    Scenario: The event that added the player keeps their id
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      When the player "Sam Someone" is kept as anonymised
      Then the event that added the player still holds the player's id as it was kept

    Scenario: Every event that held nothing of the player is kept exactly as it was
      Given the player "Sam Someone" is kept as added to the tournament
      And the player "Alex Another" is kept as added to the tournament
      And the block "Block A" is kept as added to the tournament
      And the player "Sam Someone" is kept as entered in "Block A"
      And the player "Alex Another" is kept as entered in "Block A"
      And the game of "Sam Someone" beating "Alex Another" 26 to 17 is kept in "Block A"
      And every event is noted
      When the player "Sam Someone" is kept as anonymised
      Then every event that did not hold the name of "Sam Someone" is kept exactly as it was noted

    Scenario: Anonymising takes no event away
      Given the player "Sam Someone" is kept as added to the tournament
      And the player "Sam Someone" is kept as updated to be called "Samantha Someone"
      And every event is noted
      When the player "Samantha Someone" is kept as anonymised
      Then the tournament's events are all still kept

    Scenario: Another player of the same name in another tournament is untouched
      Given the player "Sam Someone" is kept as added to the tournament
      And another tournament is kept as created as "Autumn Open"
      And the player "Sam Someone" is kept as added to that tournament
      And every event is noted
      When the player "Sam Someone" of "Spring Open" is kept as anonymised
      Then the events of "Autumn Open" are kept exactly as they were noted

    Scenario: Anonymising a player whose events already hold the anonymous name rewrites nothing
      Given the player "Sam Someone" is kept as added to the tournament
      And the player "Sam Someone" is kept as anonymised
      And every event is noted
      When the anonymising of the player is kept again, going around the tournament
      Then every event before the second anonymising is kept exactly as it was noted

  Rule: The rewriting is done in the transaction that keeps the event recording it

    Scenario: An anonymising refused for the version it expected is refused
      Given the player "Sam Someone" is kept as added to the tournament
      When the player "Sam Someone" is anonymised expecting the stream to have been added to
      Then it is refused with "EventStore.Concurrency"

    Scenario: An anonymising refused for the version it expected rewrites nothing
      Given the player "Sam Someone" is kept as added to the tournament
      And every event is noted
      When the player "Sam Someone" is anonymised expecting the stream to have been added to
      Then every event is kept exactly as it was noted

    Scenario: An anonymising whose transaction does not finish rewrites nothing
      Given the player "Sam Someone" is kept as added to the tournament
      And every event is noted
      And the transaction keeping the anonymising fails once it is kept
      When the player "Sam Someone" is kept as anonymised
      Then every event is kept exactly as it was noted

    Scenario: A name changed in the same append as the anonymising is not kept
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the player "Sam Someone" is updated to be called "Samantha Someone", not yet kept
      And the player is anonymised, not yet kept
      When what the tournament recorded is kept
      Then the event that updated the player holds the name "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7"

  Rule: Read models rebuilt from the rewritten events show the anonymous name

    Scenario: A rebuilt read model holds the anonymous name
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the player "Sam Someone" is kept as anonymised
      When the read models are rebuilt
      And the players of "Spring Open" are read back
      Then the player "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7" is held

    Scenario: A rebuilt read model does not hold the player's name
      Given the player "Sam Someone" is kept as added to the tournament
      And the player "Sam Someone" is kept as anonymised
      When the read models are rebuilt
      And the players of "Spring Open" are read back
      Then no player "Sam Someone" is held

  Rule: Every kind of event kept of a tournament is either rewritten or holds no player's name

    A kind of event that cannot be changed by adding to it is not edited: a
    second version is made beside it, and the events already kept stay as
    they were. A version of an event that holds a player's name is one
    anonymising has to rewrite, and one that was not named to it would keep
    the person for good, with nothing to say so. So each kind of event kept
    of a tournament, its competitions, its commentaries and its manager notes
    is either one anonymising rewrites, with the fields it rewrites, or one
    this feature says holds no player's name, and a kind that is neither fails
    here, where whoever added it is looking, rather than being found when
    somebody asks for their name to be taken away. Account events are not
    among them: they are held by `account_keys.feature`. A kind that holds
    what a person wrote, a commentary's comment or a manager note, is said to
    hold no player's name, since it holds none kept as one.

    It sees kinds and not fields: a player's name added to a kind already said
    to hold none is not caught, so adding one means moving that kind to those
    anonymising rewrites.

    Scenario: A kind of tournament event is neither rewritten nor said to hold no player's name
      Given a kind of tournament event the site knows
      And anonymising does not rewrite it
      And it is not said to hold no player's name
      When the kinds of tournament event are checked
      Then the kind is named as not accounted for

    Scenario: A kind of tournament event that anonymising rewrites is accounted for
      Given a kind of tournament event the site knows
      And anonymising rewrites it
      When the kinds of tournament event are checked
      Then nothing is named as not accounted for

    Scenario: A kind of tournament event said to hold no player's name is accounted for
      Given a kind of tournament event the site knows
      And it is said to hold no player's name
      When the kinds of tournament event are checked
      Then nothing is named as not accounted for

    Scenario: Every kind of tournament event the site knows is accounted for
      Given every kind of tournament event the site knows
      When the kinds of tournament event are checked
      Then nothing is named as not accounted for

    Scenario Outline: A kind that holds a player's name is rewritten in the fields that hold it
      When the fields anonymising rewrites are listed
      Then the <field> of "<kind>" is among them

      Examples:
        | kind                           | field              |
        | tournament-player-added        | name               |
        | tournament-player-added        | slug               |
        | tournament-player-added        | world ranking name |
        | tournament-player-updated      | name               |
        | tournament-player-updated      | world ranking name |
        | tournament-team-player-added   | name               |
        | tournament-team-player-added   | slug               |
        | tournament-team-player-added   | world ranking name |
        | tournament-team-player-updated | name               |
        | tournament-team-player-updated | world ranking name |
        | tournament-player-updated-v2      | name               |
        | tournament-player-updated-v2      | world ranking name |
        | tournament-team-player-updated-v2 | name               |
        | tournament-team-player-updated-v2 | world ranking name |
