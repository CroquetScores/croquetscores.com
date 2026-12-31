@browser @postgres
Feature: Players are entered in a competition from its players tab

  The Players tab is where a manager enters a tournament's players into one of
  its competitions, puts them in order, says what each carries forward into it,
  removes the ones entered by mistake, and withdraws the ones who will play no
  more of it (`view.feature` beneath the competition). A player in a
  competition is one of the tournament's players (`competition/player.feature`),
  so they are added by choosing them rather than by typing them, and everything
  about them but their place in the competition and what they carry forward
  into it is changed on the tournament's Players tab (`players_tab.feature`).

  Above the list, a drop-down offers every player of the tournament who is not
  already in the competition, in the tournament's order, with Add Player beside
  it. Archived players of the tournament are not offered, since they are set
  aside. A player added is put in the tournament's order, just after whoever
  already has their order where somebody does (`enter_player.feature`), and is
  no longer offered in the drop-down. Once a player is added, the focus goes
  back to the drop-down, so that the next can be chosen and added from the
  keyboard without going back up to find it. Where every player of the
  tournament is in the competition, the drop-down and Add Player are not shown,
  and the tab says so.

  A knockout is played only once its draw is filled (`add_game.feature`), and
  the places its players leave over are filled with byes
  (`enter_player.feature`). So in a knockout the drop-down offers Bye first,
  before the players, and goes on offering it however many byes are added,
  since a draw can need several; a block or a Swiss has no draw, and does not
  offer it. A bye added is listed among the players, in its place in the draw,
  called Bye, in the reader's language. It is nobody, so it says nothing of
  what it represents or the flag it flies. In a knockout with every player of
  the tournament in it, the drop-down is still shown while a place is left,
  offering Bye alone.

  A bye is put in its place in the draw as a player is: it offers Up, Down and
  Remove, it can be dragged into another place, and Remove asks first, as it
  does for a player. It does not offer Withdraw, since it plays nothing to
  withdraw from. Every bye has the same id, so what is pressed on a bye, or
  done by dragging it, acts on that bye by its place in the order
  (`move_player.feature`, `remove_player.feature`), and the other byes stay
  where they are.

  A player Add Player cannot enter is not entered, and the tab says why beneath
  the drop-down, by the refusal's code, in the reader's language: a knockout
  whose every place is filled is refused with `Competition.DrawFull`
  (`enter_player.feature`). What it says is tied to the drop-down, so that a
  screen reader reads it with it, and it goes once another player is chosen,
  since it was about the one chosen before. So whoever was refused stays chosen,
  and is chosen again where another was while the site was answering, or it
  would be read as being about them. A refusal with no words of its own
  is still said, in the words for one the tab cannot name, rather than the tab
  going on as though nothing were wrong.

  The players playing come first, in the competition's order, which is the
  order a knockout is drawn in and a block is listed in. Each says their name,
  what they represent and the flag they fly, where they have either, and offers
  Carry Forward, Remove, Withdraw, Up and Down. Up and Down move a player one
  place among those playing; the first is not offered Up and the last is not
  offered Down, since there is nowhere for it to go. Up and Down are shown as
  arrows pointing up and down, and are named "Up" and "Down" for a reader who
  cannot see them. They come last of what a row offers, so that they are in the
  same place on every row. A player's name, what they represent and their flag
  are said in that order, as "Sam Someone (Canterbury Croquet Club)" and then
  the flag.

  Moving a player several places with Up and Down is a press for each place,
  so a player playing can also be dragged into another place among those
  playing, with a mouse or a finger, by a handle at the start of their row.
  Letting go puts them in the place of the row they were let go on, in one
  move, made as Up and Down are made (`competition_player_actions.feature`),
  and the list is asked for again. Only the handle drags, since the rest of a
  row is pressed for what it offers and, on a phone, swiped to scroll the
  page. A drag let go where it began, or given up with Escape, moves nobody.
  The withdrawn players are not places to be put in, so a player dragged past
  the last of those playing is put last of them. The handle is offered where
  Up and Down are, on every row of those playing, the first and the last
  included, so that it is in the same place on every row.

  Carry Forward opens the carry forward dialog over the page
  (`carry_forward.feature`), to say what the player brings into the competition
  from play it did not score (`competition/player.feature`). It comes first of
  what a row offers, before Remove, and is offered whether or not the player has
  played, since what they brought is what it was whatever has been played since.
  Only a block and a Swiss have standings for it to count in, so a knockout
  offers it on no row (`change_carry_forward.feature`), and a bye, which is only
  ever in a knockout, never offers it. A withdrawn player offers Unwithdraw
  alone, so not Carry Forward either. Once a carry forward is saved, the list is
  asked for again, as it is after anything else is done.

  Remove takes out a player entered by mistake. They are not kept or set aside,
  so there is nothing to restore (`competition/player.feature`). A player who
  has any games in use in the competition cannot be removed, since the games
  would then be against somebody who is no longer there, so such a player is
  not offered Remove. An archived game counts for nothing, so a player whose
  only games are archived is offered Remove, and their archived scores go with
  them (`remove_player.feature`). A player removed is still one of the
  tournament's players, so they are offered again in the drop-down, and adding
  them again enters them as anybody new is, in the tournament's order.

  Withdraw is for a player who will play no more of the competition: they stay
  in it, with their games. A player who withdraws is put last
  (`withdraw_player.feature`), so the withdrawn players come after those
  playing, under a heading of their own, in the order they withdrew. Each says
  their name, what they represent and the flag they fly, and offers Unwithdraw
  alone, since a withdrawn player can only have their withdrawal reversed. A
  player unwithdrawn keeps the order they were given when they withdrew, so
  they come back after those who stayed playing.

  In a knockout, the competition's order is its draw, so once it has a game in
  use its players are fixed (`add_game.feature`): the drop-down and Add Player
  are not shown, no player offers Up, Down or Remove, and none can be dragged.
  An archived game fixes nothing, so a knockout whose only games are archived
  offers them as one with no games does. Withdraw is still offered, since a
  player can stop playing at any time, and their opponent in a match not yet
  decided goes through.

  Remove and Withdraw ask first, where Archive elsewhere in the admin does not.
  Remove cannot be undone: the player's place goes with them, and adding them
  again is not the same as having kept them. Withdraw can be reversed, but it
  changes the outcome of the competition — the games the player has not played
  are decided without them, and who goes through or wins may change with it —
  so it is not something to do by a slip of the thumb. Unwithdraw, Up, Down and
  a drag do not ask: each is undone by pressing the other way, or by dragging
  back. Whatever is done, the list is asked for again, so that it says who the
  players are now.

  The tab has no address of its own, so a scenario opens the competition's
  page, whose first tab this is, which is what opening the players of a
  competition does.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, with the password "correct horse battery staple"
    And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"
    And "organiser@example.com" has created the tournament "Spring Open"
    And the tournament "Spring Open" starts on "2026-10-03"
    And the tournament "Spring Open" is for the sport "ac"
    And "organiser@example.com" has added the block "Block A" to "Spring Open"
    And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
    And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
    And "organiser@example.com" has added the player "Chris Third" to "Spring Open"

  Rule: The drop-down offers the tournament's players not already in the competition

    Scenario: A player of the tournament not in the competition is offered
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Sam Someone" is offered to add

    Scenario: The players offered are in the tournament's order
      When the players of "Block A" in "Spring Open" are opened
      Then the first player offered to add is "Sam Someone"

    Scenario: A player already in the competition is not offered
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Sam Someone" is not offered to add

    Scenario: A withdrawn player is not offered
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Sam Someone" is not offered to add

    Scenario: An archived player of the tournament is not offered
      Given "organiser@example.com" has archived the player "Sam Someone" in "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Sam Someone" is not offered to add

    Scenario: The tab offers Add Player
      When the players of "Block A" in "Spring Open" are opened
      Then the tab offers "Add Player"

    Scenario: Add Player is above the players
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then "Add Player" is above the players

    Scenario: A competition with every player in it offers nobody to add
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the tab does not offer "Add Player"

    Scenario: A competition with every player in it says so
      Given "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"
      When the players of "Block A" in "Spring Open" are opened
      Then the tab says every player is in the competition

  Rule: In a knockout, Bye is offered first, and as often as it is wanted

    The knockout's draw is four places, each round the best of 1.

    Background:
      Given "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"

    Scenario: A knockout offers Bye
      When the players of "Final Stage" in "Spring Open" are opened
      Then the player "Bye" is offered to add

    Scenario: Bye is offered before the players
      When the players of "Final Stage" in "Spring Open" are opened
      Then the first player offered to add is "Bye"

    Scenario: A block does not offer Bye
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Bye" is not offered to add

    Scenario: A bye added is listed among the players
      Given the players of "Final Stage" in "Spring Open" are open
      And "Bye" is chosen to add
      When "Add Player" is pressed
      Then the player "Bye" is listed

    Scenario: A bye added is kept
      Given the players of "Final Stage" in "Spring Open" are open
      And "Bye" is chosen to add
      When "Add Player" is pressed
      Then the competition "Final Stage" of "Spring Open" has 1 bye

    Scenario: Bye is still offered once a bye is added
      Given the players of "Final Stage" in "Spring Open" are open
      And "Bye" is chosen to add
      When "Add Player" is pressed
      Then the player "Bye" is offered to add

    Scenario: The drop-down has the focus once a bye is added
      Given the players of "Final Stage" in "Spring Open" are open
      And "Bye" is chosen to add
      When "Add Player" is pressed
      Then the drop-down of players to add has the focus

    Scenario: A second bye is added
      Given "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      And the players of "Final Stage" in "Spring Open" are open
      And "Bye" is chosen to add
      When "Add Player" is pressed
      Then the competition "Final Stage" of "Spring Open" has 2 byes

    Scenario: A bye is listed after the players entered before it
      Given "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      When the players of "Final Stage" in "Spring Open" are opened
      Then the player "Bye" is listed after "Sam Someone"

    Scenario: A knockout with every player of the tournament in it still offers Bye
      Given "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage" of "Spring Open"
      When the players of "Final Stage" in "Spring Open" are opened
      Then the player "Bye" is offered to add

    Scenario: A bye added to a full knockout is refused beneath the drop-down
      Given "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      And the players of "Final Stage" in "Spring Open" are open
      And "Bye" is chosen to add
      When "Add Player" is pressed
      Then the drop-down of players to add is refused with "Competition.DrawFull"

    Scenario: Bye is offered in the reader's language
      Given a browser that asks for "en-XA"
      When the players of "Final Stage" in "Spring Open" are opened
      Then the first player offered to add is in the test locale

    Scenario: A bye listed is in the reader's language
      Given a browser that asks for "en-XA"
      And "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      When the players of "Final Stage" in "Spring Open" are opened
      Then the first player listed is in the test locale

  Rule: A bye is put in its place and taken out as a player is

    The knockout's draw is four places. Sam Someone is entered, then a bye,
    then Alex Another, then another bye.

    Background:
      Given "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"

    Scenario Outline: A bye offers what can be done to it
      When the players of "Final Stage" in "Spring Open" are opened
      Then the second player listed offers "<option>"

      Examples:
        | option |
        | Up     |
        | Down   |
        | Remove |

    Scenario: A bye does not offer Withdraw
      When the players of "Final Stage" in "Spring Open" are opened
      Then the second player listed does not offer "Withdraw"

    Scenario: Up moves a bye before the one above it
      Given the players of "Final Stage" in "Spring Open" are open
      When "Up" is pressed on the second player listed
      Then the first player listed is "Bye"

    Scenario: Down moves a bye after the one below it
      Given the players of "Final Stage" in "Spring Open" are open
      When "Down" is pressed on the second player listed
      Then the third player listed is "Bye"

    Scenario: Only the bye moved moves
      Given the players of "Final Stage" in "Spring Open" are open
      When "Up" is pressed on the fourth player listed
      Then the second player listed is "Bye"

    Scenario: A bye moved is kept in its new place
      Given the players of "Final Stage" in "Spring Open" are open
      When "Up" is pressed on the second player listed
      Then the first player of "Final Stage" of "Spring Open" is a bye

    Scenario: A bye can be dragged
      When the players of "Final Stage" in "Spring Open" are opened
      Then the second player listed can be dragged

    Scenario: A bye dragged comes where it was let go
      Given the players of "Final Stage" in "Spring Open" are open
      When the second player listed is dragged into the place of the first player listed
      Then the first player listed is "Bye"

    Scenario: Only the bye dragged moves
      Given the players of "Final Stage" in "Spring Open" are open
      When the fourth player listed is dragged into the place of the first player listed
      Then the fourth player listed is "Alex Another"

    Scenario: A bye dragged is kept in its new place
      Given the players of "Final Stage" in "Spring Open" are open
      When the second player listed is dragged into the place of the first player listed
      Then the first player of "Final Stage" of "Spring Open" is a bye

    Scenario: Remove on a bye asks first
      Given the players of "Final Stage" in "Spring Open" are open
      When "Remove" is pressed on the second player listed
      Then a modal dialog asks to confirm

    Scenario: The question names the bye
      Given the players of "Final Stage" in "Spring Open" are open
      When "Remove" is pressed on the second player listed
      Then the question names "Bye"

    Scenario: A bye removed is kept removed
      Given the players of "Final Stage" in "Spring Open" are open
      And "Remove" is pressed on the second player listed
      When the question is confirmed
      Then the competition "Final Stage" of "Spring Open" has 1 bye

    Scenario: Only the bye removed goes
      Given the players of "Final Stage" in "Spring Open" are open
      And "Remove" is pressed on the fourth player listed
      When the question is confirmed
      Then the second player listed is "Bye"

  Rule: Add Player enters the player chosen, in the tournament's order

    Scenario: A player added is listed among those playing
      Given the players of "Block A" in "Spring Open" are open
      And "Sam Someone" is chosen to add
      When "Add Player" is pressed
      Then the player "Sam Someone" is listed among those playing

    Scenario: A player added is no longer offered
      Given the players of "Block A" in "Spring Open" are open
      And "Sam Someone" is chosen to add
      When "Add Player" is pressed
      Then the player "Sam Someone" is not offered to add

    Scenario: The drop-down has the focus once a player is added
      Given the players of "Block A" in "Spring Open" are open
      And "Sam Someone" is chosen to add
      When "Add Player" is pressed
      Then the drop-down of players to add has the focus

    Scenario: A player added comes where the tournament's order puts them
      Given "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
      And the players of "Block A" in "Spring Open" are open
      And "Sam Someone" is chosen to add
      When "Add Player" is pressed
      Then the player "Sam Someone" is listed before "Alex Another"

    Scenario: A player added from the tab is kept
      Given the players of "Block A" in "Spring Open" are open
      And "Sam Someone" is chosen to add
      And "Add Player" is pressed
      When the players of "Block A" in "Spring Open" are opened
      Then the player "Sam Someone" is listed among those playing

    Scenario: A player added no longer leaves the tab saying there are none
      Given the players of "Block A" in "Spring Open" are open
      And "Sam Someone" is chosen to add
      When "Add Player" is pressed
      Then the tab does not say there are no players

    Scenario: A competition with no players says so
      When the players of "Block A" in "Spring Open" are opened
      Then the tab says there are no players

  Rule: What Add Player refuses is said beneath the drop-down

    The knockout's draw is four places, and Sam Someone, Alex Another, Chris
    Third and Pat Fourth fill them. Jo Fifth is a player of the tournament who
    is not in it.

    Scenario: A player added to a full knockout is refused beneath the drop-down
      Given "organiser@example.com" has added the player "Pat Fourth" to "Spring Open"
      And "organiser@example.com" has added the player "Jo Fifth" to "Spring Open"
      And "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Final Stage" of "Spring Open"
      And the players of "Final Stage" in "Spring Open" are open
      And "Jo Fifth" is chosen to add
      When "Add Player" is pressed
      Then the drop-down of players to add is refused with "Competition.DrawFull"
      And the drop-down of players to add says the words for "Competition.DrawFull"

    Scenario: A player refused is not listed
      Given "organiser@example.com" has added the player "Pat Fourth" to "Spring Open"
      And "organiser@example.com" has added the player "Jo Fifth" to "Spring Open"
      And "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Final Stage" of "Spring Open"
      And the players of "Final Stage" in "Spring Open" are open
      And "Jo Fifth" is chosen to add
      When "Add Player" is pressed
      Then the player "Jo Fifth" is not listed

    Scenario: What is refused is read out with the drop-down
      Given "organiser@example.com" has added the player "Pat Fourth" to "Spring Open"
      And "organiser@example.com" has added the player "Jo Fifth" to "Spring Open"
      And "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Final Stage" of "Spring Open"
      And the players of "Final Stage" in "Spring Open" are open
      And "Jo Fifth" is chosen to add
      When "Add Player" is pressed
      Then what is refused is read out with the drop-down of players to add

    Scenario: Choosing another player takes away what was refused
      Given "organiser@example.com" has added the player "Pat Fourth" to "Spring Open"
      And "organiser@example.com" has added the player "Jo Fifth" to "Spring Open"
      And "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Final Stage" of "Spring Open"
      And the players of "Final Stage" in "Spring Open" are open
      And "Jo Fifth" is chosen to add
      And "Add Player" is pressed
      When nobody is chosen to add
      Then nothing is said beneath the drop-down of players to add

    Scenario: The player refused is chosen again where another was chosen meanwhile
      Given "organiser@example.com" has added the player "Pat Fourth" to "Spring Open"
      And "organiser@example.com" has added the player "Jo Fifth" to "Spring Open"
      And "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Final Stage" of "Spring Open"
      And the players of "Final Stage" in "Spring Open" are open
      And "Jo Fifth" is chosen to add
      And the answer to the next change is held back
      And "Add Player" is pressed twice at once
      And "Bye" is chosen to add
      When the answer held back is let through
      Then "Jo Fifth" is still chosen to add

    Scenario: A player entered says nothing beneath the drop-down
      Given the players of "Block A" in "Spring Open" are open
      And "Sam Someone" is chosen to add
      When "Add Player" is pressed
      Then nothing is said beneath the drop-down of players to add

  Rule: Add Player pressed twice asks once

    Bye most of all, which can be added as often as it is wanted, so a second
    press by mistake would put a second in the draw. It is passed over until
    the first is done (`moving.feature`).

    Scenario: Add Player pressed twice adds one bye
      Given "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And the players of "Final Stage" in "Spring Open" are open
      And "Bye" is chosen to add
      When "Add Player" is pressed twice at once
      Then the player "Bye" is listed
      And the site was asked for one change

  Rule: A player chosen while the list is being asked for again stays chosen

    The next player can be chosen as soon as the last has been entered, before
    the list says so. Add Player is passed over until it does, so the choice
    is kept for it, and nobody is left out who was thought to be entered.

    Scenario: A player chosen before the list comes back is still chosen
      Given the players of "Block A" in "Spring Open" are open
      And "Sam Someone" is chosen to add
      And the next list of the competition's players is held back
      And "Add Player" is pressed twice at once
      And "Alex Another" is chosen to add
      When the answer held back is let through
      Then "Alex Another" is still chosen to add
