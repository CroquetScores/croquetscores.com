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

  A pair anonymised on one side only is called, once anonymised, by the
  anonymous name in place of that side and the partner's name as it was, which
  the event recording it holds, since it cannot be said from the id alone. Its
  events are rewritten to hold that name, and that name as their world ranking
  name, and the anonymous slug, as a player anonymised whole has theirs. The
  event that anonymised the side holds the partner's name in that name, so
  when the partner is anonymised too, and the pair with them, it is rewritten
  as well, or the partner's name would be kept in it.

  What people wrote of the tournament may name the player: a comment in one
  of its commentaries, a commentary's title, and a manager note's title and
  what it says. Every name the player's events held before they were
  rewritten, each name they were called and each world ranking name, is
  rewritten wherever any of those says it, to what the player is called once
  anonymised: in the events that wrote them and changed them, and in them as
  they are read, which are kept beside the tournament rather than worked out
  from the events each time. A name is
  found however it is capitalised and whatever spaces or line breaks are
  between its words, but only as whole words, so that "Sam Some" is not found
  in "Sam Someone". Where the player is a pair, each of its two names is found
  as well as the pair's: one that comes off becomes the anonymous name, and a
  partner who keeps their name in the tournament keeps it in the comments too.
  Writing the anonymous name would make longer than it may be is cut to the
  longest it may be: 100,000 characters for a comment, 100 for a title, and
  750,000 for what a note says (`comment_text.rs`, `commentary_title.rs`,
  `manager_note_title.rs` and `manager_note_description.rs` in the domain),
  since a commentary or a note holding one longer could not be read back.

  A commentary and a note are found at a slug made from the title they were
  first given, so a slug may hold the name too. Where it does, as whole words
  between its hyphens, those words become the slug of what the name becomes,
  and the old address no longer finds it. No two commentaries of a tournament
  may have the same slug, nor two of its notes, and no two of its commentaries
  the same title however it is capitalised. Two that named the player in two
  of their names, as one by the name they played under and one by their world
  ranking name, can be rewritten to the same, so a slug that another has is
  followed by the uuid in the commentary's or the note's own id, which nothing
  else has (`free_slugs.rs` in the domain), and a commentary's title that
  another has is followed by " (2)", or the first number after that no other
  has.

  A name written any other way is not found: a first name alone, a nickname,
  or a name with Markdown between its words. Comments are read as they were
  typed, and who a person meant cannot be told from them. Nor is anything
  written after the anonymising rewritten. Nor is anything outside the events
  table and what people wrote as it is read: a backup written before
  still has the name (`backup_cli.feature`), and so do the tables whose names
  begin with "import" (`AI.md` §9).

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
    among them: they are held by `account_keys.feature`. Nor is the record of
    an anonymising (`domain/anonymisings/anonymising/record`), which is kept
    apart from every tournament, read by an administrator alone, and keeps the
    request that names the person on purpose. The kinds that hold what a
    person wrote of the tournament, a commentary's title and its comments and
    a manager note, are rewritten in what was written and in the slugs made
    from it.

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
        | commentary-comment-added          | text               |
        | commentary-comment-edited         | text               |
        | commentary-started                | title              |
        | commentary-started                | slug               |
        | commentary-title-changed          | title              |
        | manager-note-added                | title              |
        | manager-note-added                | description        |
        | manager-note-added                | slug               |
        | manager-note-edited               | title              |
        | manager-note-edited               | description        |
        | tournament-player-anonymised      | name               |

  Rule: A pair with one side anonymised has its new name written into its events

    Scenario: The event that added the pair holds its new name
      Given the player "Sam Someone & Alex Another" is kept as added to the tournament as "tournament-player/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      When the first side of the player "Sam Someone & Alex Another" is kept as anonymised
      Then the event that added the player holds the name "Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a & Alex Another"

    Scenario: The event that added the pair holds the anonymous slug
      Given the player "Sam Someone & Alex Another" is kept as added to the tournament as "tournament-player/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      When the first side of the player "Sam Someone & Alex Another" is kept as anonymised
      Then the event that added the player holds the slug "anonymised-player-0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"

    Scenario: The event that added the pair holds its new name as its world ranking name
      Given the player is to have the world ranking name "Sam Someone & Alex Another"
      And the player "Sam Someone & Alex Another" is kept as added to the tournament as "tournament-player/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      When the first side of the player "Sam Someone & Alex Another" is kept as anonymised
      Then the event that added the player holds the world ranking name "Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a & Alex Another"

    Scenario: Nothing kept of the tournament's events holds the anonymised side's name
      Given the player "Sam Someone & Alex Another" is kept as added to the tournament as "tournament-player/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      When the first side of the player "Sam Someone & Alex Another" is kept as anonymised
      Then nothing kept of the tournament's events contains "Sam Someone"

    Scenario: Anonymising the partner too takes their name out of the event that anonymised the first side
      Given the player "Sam Someone & Alex Another" is kept as added to the tournament as "tournament-player/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      And the first side of the player "Sam Someone & Alex Another" is kept as anonymised
      When the player "Sam Someone & Alex Another" is kept as anonymised
      Then nothing kept of the tournament's events contains "Alex Another"

  Rule: The player's name is rewritten out of the comments of the tournament's commentaries

    Background:
      Given the commentary "Day one" is kept as started on "Spring Open"

    Scenario: A comment that named the player names the anonymous player instead
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the comment "Sam Someone won the final" is kept as added to "Day one"
      When the player "Sam Someone" is kept as anonymised
      Then the event that added the comment holds the text "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7 won the final"

    Scenario: A comment edited to name the player names the anonymous player instead
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the comment "The final was close" is kept as added to "Day one"
      And the comment is kept as edited to say "Sam Someone won the final"
      When the player "Sam Someone" is kept as anonymised
      Then the event that edited the comment holds the text "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7 won the final"

    Scenario: The name is found however it is capitalised
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the comment "SAM SOMEONE won the final" is kept as added to "Day one"
      When the player "Sam Someone" is kept as anonymised
      Then the event that added the comment holds the text "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7 won the final"

    Scenario: The name is found with a line break between its words
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the comment "The winner was Sam\nSomeone" is kept as added to "Day one"
      When the player "Sam Someone" is kept as anonymised
      Then the event that added the comment holds the text "The winner was Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7"

    Scenario: The name is found every time the comment says it
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the comment "Sam Someone beat Tom, then Sam Someone won the final" is kept as added to "Day one"
      When the player "Sam Someone" is kept as anonymised
      Then the event that added the comment holds the text "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7 beat Tom, then Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7 won the final"

    Scenario: A name the player was called before they were renamed is found
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the player "Sam Someone" is kept as updated to be called "Samantha Someone"
      And the comment "Sam Someone won the final" is kept as added to "Day one"
      When the player "Samantha Someone" is kept as anonymised
      Then the event that added the comment holds the text "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7 won the final"

    Scenario: The player's world ranking name is found
      Given the player is to have the world ranking name "Samuel Someone"
      And the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the comment "Samuel Someone won the final" is kept as added to "Day one"
      When the player "Sam Someone" is kept as anonymised
      Then the event that added the comment holds the text "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7 won the final"

    Scenario: The name is not found inside a longer word
      Given the player "Sam Some" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the comment "Sam Someone won the final" is kept as added to "Day one"
      When the player "Sam Some" is kept as anonymised
      Then the event that added the comment holds the text "Sam Someone won the final"

    Scenario: A comment that does not name the player is kept as it was
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the comment "Tom Someone won the final" is kept as added to "Day one"
      And every event is noted
      When the player "Sam Someone" is kept as anonymised
      Then the events of the commentary "Day one" are kept exactly as they were noted

    Scenario: A comment of another tournament's commentary is kept as it was
      Given the player "Sam Someone" is kept as added to the tournament
      And another tournament is kept as created as "Autumn Open"
      And the player "Sam Someone" is kept as added to that tournament
      And the commentary "Day one" is kept as started on "Autumn Open"
      And the comment "Sam Someone won the final" is kept as added to "Day one" of "Autumn Open"
      And every event is noted
      When the player "Sam Someone" of "Spring Open" is kept as anonymised
      Then the events of the commentary "Day one" of "Autumn Open" are kept exactly as they were noted

    Scenario: A comment that named a player in a team names the anonymous player instead
      Given the team "Australia" is kept as added to the tournament
      And the player "Sam Someone" is kept as added to the team "Australia" as "team-player/5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f"
      And the comment "Sam Someone won the final" is kept as added to "Day one"
      When the player "Sam Someone" of the team "Australia" is kept as anonymised
      Then the event that added the comment holds the text "Anonymised Player 5f0c7a2e-3b1d-4c8e-9f6a-2d4b8e1c7a3f won the final"

    Scenario: A comment that named a pair with one side anonymised names its new name
      Given the player "Sam Someone & Alex Another" is kept as added to the tournament as "tournament-player/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      And the comment "Sam Someone & Alex Another won the doubles" is kept as added to "Day one"
      When the first side of the player "Sam Someone & Alex Another" is kept as anonymised
      Then the event that added the comment holds the text "Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a & Alex Another won the doubles"

    Scenario: A comment that named the side anonymised alone names the anonymous player instead
      Given the player "Sam Someone & Alex Another" is kept as added to the tournament as "tournament-player/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      And the comment "Sam Someone played well" is kept as added to "Day one"
      When the first side of the player "Sam Someone & Alex Another" is kept as anonymised
      Then the event that added the comment holds the text "Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a played well"

    Scenario: A comment that named the partner who keeps their name still names them
      Given the player "Sam Someone & Alex Another" is kept as added to the tournament as "tournament-player/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      And the comment "Alex Another played well" is kept as added to "Day one"
      When the first side of the player "Sam Someone & Alex Another" is kept as anonymised
      Then the event that added the comment holds the text "Alex Another played well"

    Scenario: A comment that named either of a pair anonymised whole names the anonymous player instead
      Given the player "Sam Someone & Alex Another" is kept as added to the tournament as "tournament-player/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      And the comment "Alex Another played well" is kept as added to "Day one"
      When the player "Sam Someone & Alex Another" is kept as anonymised
      Then the event that added the comment holds the text "Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a played well"

    Scenario: The comment as it is read names the anonymous player
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the comment "Sam Someone won the final" is kept as added to "Day one"
      And the read models are rebuilt
      When the player "Sam Someone" is kept as anonymised
      Then the comment of "Day one" is read back as "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7 won the final"

    Scenario: The comment as a rebuild reads it names the anonymous player
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the comment "Sam Someone won the final" is kept as added to "Day one"
      And the player "Sam Someone" is kept as anonymised
      When the read models are rebuilt
      Then the comment of "Day one" is read back as "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7 won the final"

    Scenario: An anonymising whose transaction does not finish leaves the comments as they were
      Given the player "Sam Someone" is kept as added to the tournament
      And the comment "Sam Someone won the final" is kept as added to "Day one"
      And the read models are rebuilt
      And every event is noted
      And the transaction keeping the anonymising fails once it is kept
      When the player "Sam Someone" is kept as anonymised
      Then every event is kept exactly as it was noted
      And the comment of "Day one" is read back as "Sam Someone won the final"

    Scenario: A comment the anonymous name would make too long is cut to the longest a comment may be
      Given the player "Sam Someone" is kept as added to the tournament
      And a comment of 100000 characters, beginning "Sam Someone", is kept as added to "Day one"
      When the player "Sam Someone" is kept as anonymised
      Then the event that added the comment holds a text 100000 characters long

  Rule: The player's name is rewritten out of the titles of the tournament's commentaries

    Scenario: A commentary's title that named the player names the anonymous player instead
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the commentary "Sam Someone wins" is kept as started on "Spring Open"
      When the player "Sam Someone" is kept as anonymised
      Then the event that started the commentary holds the title "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7 wins"

    Scenario: A title the commentary was changed to names the anonymous player instead
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the commentary "Day one" is kept as started on "Spring Open"
      And the commentary is kept as retitled "Sam Someone wins"
      When the player "Sam Someone" is kept as anonymised
      Then the event that retitled the commentary holds the title "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7 wins"

    Scenario: A commentary's slug that held the player's name holds the anonymous slug instead
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the commentary "Sam Someone wins" is kept as started on "Spring Open"
      When the player "Sam Someone" is kept as anonymised
      Then the event that started the commentary holds the slug "anonymised-player-7c9e6679-7425-40de-944b-e07fc1f90ae7-wins"

    Scenario: A slug is rewritten only where it holds the name as whole words
      Given the player "Sam Some" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the commentary "Sam Someone wins" is kept as started on "Spring Open"
      When the player "Sam Some" is kept as anonymised
      Then the event that started the commentary holds the slug "sam-someone-wins"

    Scenario: A pair's title with one side anonymised keeps the partner's name
      Given the player "Sam Someone & Alex Another" is kept as added to the tournament as "tournament-player/0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a"
      And the commentary "Sam Someone & Alex Another win" is kept as started on "Spring Open"
      When the first side of the player "Sam Someone & Alex Another" is kept as anonymised
      Then the event that started the commentary holds the title "Anonymised Player 0d1e2f3a-4b5c-4d6e-8f7a-9b0c1d2e3f4a & Alex Another win"

    Scenario: The commentary as it is read has the anonymous title and slug
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the commentary "Sam Someone wins" is kept as started on "Spring Open"
      And the read models are rebuilt
      When the player "Sam Someone" is kept as anonymised
      Then the commentary kept as "Sam Someone wins" is read back with the title "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7 wins"
      And the commentary kept as "Sam Someone wins" is read back with the slug "anonymised-player-7c9e6679-7425-40de-944b-e07fc1f90ae7-wins"

    Scenario: A commentary's title the anonymous name would make too long is cut to the longest a title may be
      Given the player "Sam Someone" is kept as added to the tournament
      And a commentary titled with 100 characters, beginning "Sam Someone", is kept as started on "Spring Open"
      When the player "Sam Someone" is kept as anonymised
      Then the event that started the commentary holds a title 100 characters long

    Scenario: Two commentaries rewritten to the same title keep titles of their own
      Given the player is to have the world ranking name "Samuel Someone"
      And the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the commentary "Sam Someone wins" is kept as started on "Spring Open"
      And the commentary "Samuel Someone wins" is kept as started on "Spring Open"
      And the read models are rebuilt
      When the player "Sam Someone" is kept as anonymised
      Then the commentary kept as "Sam Someone wins" is read back with the title "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7 wins"
      And the commentary kept as "Samuel Someone wins" is read back with the title "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7 wins (2)"

    Scenario: Two commentaries rewritten to the same slug keep slugs of their own
      Given the player is to have the world ranking name "Samuel Someone"
      And the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the commentary "Sam Someone wins" is kept as started on "Spring Open"
      And the commentary "Samuel Someone wins" is kept as started on "Spring Open"
      And the read models are rebuilt
      When the player "Sam Someone" is kept as anonymised
      Then the commentary kept as "Sam Someone wins" is read back with the slug "anonymised-player-7c9e6679-7425-40de-944b-e07fc1f90ae7-wins"
      And the commentary kept as "Samuel Someone wins" is read back with the slug "anonymised-player-7c9e6679-7425-40de-944b-e07fc1f90ae7-wins" followed by its own id

    Scenario: Commentaries rewritten to titles of their own are rebuilt as they were rewritten
      Given the player is to have the world ranking name "Samuel Someone"
      And the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the commentary "Sam Someone wins" is kept as started on "Spring Open"
      And the commentary "Samuel Someone wins" is kept as started on "Spring Open"
      And the player "Sam Someone" is kept as anonymised
      When the read models are rebuilt
      Then the commentary kept as "Samuel Someone wins" is read back with the title "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7 wins (2)"

  Rule: The player's name is rewritten out of the tournament's manager notes

    Scenario: A note's title that named the player names the anonymous player instead
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the note "Sam Someone" saying "Prize winner" is kept as added to "Spring Open"
      When the player "Sam Someone" is kept as anonymised
      Then the event that added the note holds the title "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7"

    Scenario: What a note says that named the player names the anonymous player instead
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the note "Prizes" saying "Sam Someone won the final" is kept as added to "Spring Open"
      When the player "Sam Someone" is kept as anonymised
      Then the event that added the note holds the description "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7 won the final"

    Scenario: A note's slug that held the player's name holds the anonymous slug instead
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the note "Sam Someone" saying "Prize winner" is kept as added to "Spring Open"
      When the player "Sam Someone" is kept as anonymised
      Then the event that added the note holds the slug "anonymised-player-7c9e6679-7425-40de-944b-e07fc1f90ae7"

    Scenario: A note edited to name the player names the anonymous player instead
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the note "Prizes" saying "To come" is kept as added to "Spring Open"
      And the note is kept as edited to "Sam Someone" saying "Sam Someone won the final"
      When the player "Sam Someone" is kept as anonymised
      Then the event that edited the note holds the title "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the event that edited the note holds the description "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7 won the final"

    Scenario: The note as it is read has the anonymous title, description and slug
      Given the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the note "Sam Someone" saying "Sam Someone won the final" is kept as added to "Spring Open"
      And the read models are rebuilt
      When the player "Sam Someone" is kept as anonymised
      Then the note kept as "Sam Someone" is read back with the title "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the note kept as "Sam Someone" is read back with the description "Anonymised Player 7c9e6679-7425-40de-944b-e07fc1f90ae7 won the final"
      And the note kept as "Sam Someone" is read back with the slug "anonymised-player-7c9e6679-7425-40de-944b-e07fc1f90ae7"

    Scenario: Two notes rewritten to the same slug keep slugs of their own
      Given the player is to have the world ranking name "Samuel Someone"
      And the player "Sam Someone" is kept as added to the tournament as "tournament-player/7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the note "Sam Someone" saying "Prize winner" is kept as added to "Spring Open"
      And the note "Samuel Someone" saying "Prize winner" is kept as added to "Spring Open"
      And the read models are rebuilt
      When the player "Sam Someone" is kept as anonymised
      Then the note kept as "Sam Someone" is read back with the slug "anonymised-player-7c9e6679-7425-40de-944b-e07fc1f90ae7"
      And the note kept as "Samuel Someone" is read back with the slug "anonymised-player-7c9e6679-7425-40de-944b-e07fc1f90ae7" followed by its own id

    Scenario: A note of another tournament is kept as it was
      Given the player "Sam Someone" is kept as added to the tournament
      And another tournament is kept as created as "Autumn Open"
      And the player "Sam Someone" is kept as added to that tournament
      And the note "Sam Someone" saying "Sam Someone won the final" is kept as added to "Autumn Open"
      And every event is noted
      When the player "Sam Someone" of "Spring Open" is kept as anonymised
      Then the events of the note "Sam Someone" of "Autumn Open" are kept exactly as they were noted
