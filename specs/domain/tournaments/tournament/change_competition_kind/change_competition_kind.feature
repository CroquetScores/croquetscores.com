Feature: Changing what kind a tournament's competition is

  A competition is added as a block, a knockout or a Swiss, and one added as
  the wrong kind can be made either of the other two. The kind is the
  tournament's to say: the competition's own stream keeps its players and its
  games whatever kind it is, and the tournament says how they are read.

  A change of kind is not an update. An update says "this block, corrected",
  and an update of the wrong kind is still refused (`update_block.feature`,
  `update_knockout.feature`, `update_swiss.feature`), so that a stale or
  mistaken request cannot change a kind by accident. A change of kind is asked
  for as such, and says the competition's name, its new shape and how it is
  played and counted, as an update says them, and is held to the same rules.
  Asking for the kind a competition already is is refused, since that is an
  update and not a change of kind. The competition keeps its id, its slug and
  its order, so its address still finds it.

  A game played under one kind cannot be read as another: a block's match is
  not a knockout's, and a game archived in a block could not be restored into
  a knockout's draw. So a competition with any game kept, archived and
  withdrawn ones included, keeps its kind. Whether it has one is not the
  tournament's to know, so whatever asks says, as it does for switching to or
  from Advantage (`advantage.feature`).

  A losers knockout has its players put in as another knockout's matches are
  decided, and its places fixed by the round they come from, so it keeps its
  kind. So does a knockout another takes losers from, an archived one
  included, since restoring that one would leave it taking the losers of a
  block. A test is between teams and has a shape of its own, so it is not made
  a block, a knockout or a Swiss.

  A moment is said in milliseconds.

  Background:
    Given the account "account/123e4567-e89b-42d3-a456-426614174000"
    And the moment 1790416800000 milliseconds after the start of 1970

  Rule: A competition with no game kept is made another kind

    Scenario: Making a block a knockout records it
      Given a stream where a tournament was created as "Spring Open"
      And the block "Block A" was added to it
      And the tournament is rebuilt from the stream
      And the update makes the competition a knockout
      And the update gives the knockout a draw of 8 places
      When the kind of the competition "Block A" is changed
      Then it has recorded 1 event
      And the first thing it recorded is a competition being made a knockout

    Scenario: A block made a knockout is a knockout
      Given a stream where a tournament was created as "Spring Open"
      And the block "Block A" was added to it
      And the tournament is rebuilt from the stream
      And the update makes the competition a knockout
      When the kind of the competition "Block A" is changed
      Then the tournament's competition "Block A" is a knockout

    Scenario: A block made a knockout has the draw it was given
      Given a stream where a tournament was created as "Spring Open"
      And the block "Block A" was added to it
      And the tournament is rebuilt from the stream
      And the update makes the competition a knockout
      And the update gives the knockout a draw of 8 places
      When the kind of the competition "Block A" is changed
      Then the tournament's competition "Block A" has a draw of 8 places

    Scenario: A block made a knockout takes the losers of nothing
      Given a stream where a tournament was created as "Spring Open"
      And the block "Block A" was added to it
      And the tournament is rebuilt from the stream
      And the update makes the competition a knockout
      When the kind of the competition "Block A" is changed
      Then the tournament's competition "Block A" takes the losers of nothing

    Scenario: A knockout made a Swiss is a Swiss
      Given a stream where a tournament was created as "Spring Open"
      And the knockout "Main Event" was added to it
      And the tournament is rebuilt from the stream
      And the update makes the competition a Swiss
      When the kind of the competition "Main Event" is changed
      Then the tournament's competition "Main Event" is a Swiss

    Scenario: Making a knockout a Swiss records it
      Given a stream where a tournament was created as "Spring Open"
      And the knockout "Main Event" was added to it
      And the tournament is rebuilt from the stream
      And the update makes the competition a Swiss
      When the kind of the competition "Main Event" is changed
      Then the first thing it recorded is a competition being made a Swiss

    Scenario: A Swiss made a block is played in the rounds it was given
      Given a stream where a tournament was created as "Spring Open"
      And the Swiss "Swiss" was added to it
      And the tournament is rebuilt from the stream
      And the update makes the competition a block
      And the update makes the competition played in 3 rounds
      When the kind of the competition "Swiss" is changed
      Then the tournament's competition "Swiss" is played in 3 rounds

    Scenario: Making a Swiss a block records it
      Given a stream where a tournament was created as "Spring Open"
      And the Swiss "Swiss" was added to it
      And the tournament is rebuilt from the stream
      And the update makes the competition a block
      When the kind of the competition "Swiss" is changed
      Then the first thing it recorded is a competition being made a block

    Scenario: A competition made another kind has the name it was given
      Given a stream where a tournament was created as "Spring Open"
      And the block "Block A" was added to it
      And the tournament is rebuilt from the stream
      And the update calls the competition "Final Stage"
      And the update makes the competition a knockout
      When the kind of the competition "Block A" is changed
      Then the tournament has the competition "Final Stage"

    Scenario: A competition made another kind keeps its slug
      Given a stream where a tournament was created as "Spring Open"
      And the block "Block A" was added to it
      And the tournament is rebuilt from the stream
      And the update makes the competition a Swiss
      When the kind of the competition "Block A" is changed
      Then the tournament's competition "Block A" has the slug "block-a"

    Scenario: A competition made another kind keeps its order
      Given a stream where a tournament was created as "Spring Open"
      And the block "Block A" was added to it
      And the block "Block B" was added to it
      And the tournament is rebuilt from the stream
      And the update makes the competition a Swiss
      When the kind of the competition "Block A" is changed
      Then the tournament's competition "Block A" has the order 10000

    Scenario: A tournament rebuilt after a change of kind has the competition as changed
      Given a stream where a tournament was created as "Spring Open"
      And the block "Block A" was added to it
      And the update makes the competition a knockout
      And the kind of the competition "Block A" was changed
      When the tournament is rebuilt from the stream
      Then the tournament's competition "Block A" is a knockout

  Rule: A competition with any game kept keeps its kind

    Scenario: A block with a game is not made a knockout
      Given a stream where a tournament was created as "Spring Open"
      And the block "Block A" was added to it
      And the tournament is rebuilt from the stream
      And the competition "Block A" has a game kept
      And the update makes the competition a knockout
      When the kind of the competition "Block A" is changed
      Then it is refused for breaking "Tournament.CompetitionHasGames"

    Scenario: A block refused for having a game is still a block
      Given a stream where a tournament was created as "Spring Open"
      And the block "Block A" was added to it
      And the tournament is rebuilt from the stream
      And the competition "Block A" has a game kept
      And the update makes the competition a knockout
      When the kind of the competition "Block A" is changed
      Then the tournament's competition "Block A" is a block

  Rule: A knockout tied to a losers knockout keeps its kind

    Scenario: A losers knockout is not made a block
      Given a stream where a tournament was created as "Spring Open"
      And the knockout is to have a draw of 8 places
      And the knockout "Main Event" was added to it
      And the losers knockout "Plate" was added for the losers of the first round of "Main Event"
      And the tournament is rebuilt from the stream
      And the update makes the competition a block
      When the kind of the competition "Plate" is changed
      Then it is refused for breaking "Tournament.LosersKnockoutKindFixed"

    Scenario: A knockout whose losers another takes is not made a block
      Given a stream where a tournament was created as "Spring Open"
      And the knockout is to have a draw of 8 places
      And the knockout "Main Event" was added to it
      And the losers knockout "Plate" was added for the losers of the first round of "Main Event"
      And the tournament is rebuilt from the stream
      And the update makes the competition a block
      When the kind of the competition "Main Event" is changed
      Then it is refused for breaking "Tournament.KnockoutHasLosersKnockouts"

    Scenario: A knockout whose losers an archived knockout takes is not made a block
      Given a stream where a tournament was created as "Spring Open"
      And the knockout is to have a draw of 8 places
      And the knockout "Main Event" was added to it
      And the losers knockout "Plate" was added for the losers of the first round of "Main Event"
      And the competition "Plate" was archived
      And the tournament is rebuilt from the stream
      And the update makes the competition a block
      When the kind of the competition "Main Event" is changed
      Then it is refused for breaking "Tournament.KnockoutHasLosersKnockouts"

  Rule: Only a block, a knockout or a Swiss is made another kind, and only another

    Scenario: A test is not made a block
      Given a stream where a tournament was created in the format "Teams"
      And the team "Australia" was added to it
      And the team "England" was added to it
      And the test between "Australia" and "England" was added to it
      And the tournament is rebuilt from the stream
      And the update makes the competition a block
      When the kind of the competition "AUS v ENG" is changed
      Then it is refused for breaking "Tournament.NotABlockKnockoutOrSwiss"

    Scenario: A block is not made a block
      Given a stream where a tournament was created as "Spring Open"
      And the block "Block A" was added to it
      And the tournament is rebuilt from the stream
      And the update makes the competition a block
      When the kind of the competition "Block A" is changed
      Then it is refused for breaking "Tournament.CompetitionAlreadyThatKind"

  Rule: What any change refuses, a change of kind refuses

    Scenario: A name another competition has is refused
      Given a stream where a tournament was created as "Spring Open"
      And the block "Block A" was added to it
      And the block "Block B" was added to it
      And the tournament is rebuilt from the stream
      And the update calls the competition "Block B"
      And the update makes the competition a Swiss
      When the kind of the competition "Block A" is changed
      Then it is refused for breaking "Tournament.CompetitionNameTaken"

    Scenario: An archived competition is not made another kind
      Given a stream where a tournament was created as "Spring Open"
      And the block "Block A" was added to it
      And the competition "Block A" was archived
      And the tournament is rebuilt from the stream
      And the update makes the competition a Swiss
      When the kind of the competition "Block A (1)" is changed
      Then it is refused for breaking "Tournament.CompetitionArchived"

    Scenario: A competition in an archived tournament is not made another kind
      Given a stream where a tournament was created as "Spring Open"
      And the block "Block A" was added to it
      And it was archived
      And the tournament is rebuilt from the stream
      And the update makes the competition a Swiss
      When the kind of the competition "Block A" is changed
      Then it is refused for breaking "Tournament.Archived"

    Scenario: How it is played and counted is held to its rules
      Given a stream where a tournament was created as "Spring Open"
      And the block "Block A" was added to it
      And the tournament is rebuilt from the stream
      And the update makes the competition a Swiss
      And the update plays the competition under handicap
      And the update says the competition counts towards the world rankings
      When the kind of the competition "Block A" is changed
      Then it is refused for breaking "Tournament.HandicapInWorldRankings"
