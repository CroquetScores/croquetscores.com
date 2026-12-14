@browser @postgres
Feature: A game's score is added to a competition, or corrected, in a modal dialog

  A manager or a scorer adds the scores of a competition's games from its
  Scores tab, by pressing "Add Score" (`scores_tab.feature`). That opens the
  score dialog over the page. It asks for what a game is: who won and their
  score, and who lost and theirs.

  It is a modal dialog, as the player dialog is (`player.feature`): it sits
  over the page it was opened from, nothing outside it can be pressed or
  reached by the keyboard while it is open, and it has no address. It offers
  its own way out, Cancel, and Escape does what Cancel does. Cancelling keeps
  nothing that was not already kept, and the reader is back on Add Score.

  The dialog reads as the result is said aloud, a row at a time: the winner and
  their score, then "beat", then the loser and their score, then Add Game, then
  Cancel. The winner and the loser are each chosen from the competition's
  players who are playing, in the competition's order, with no one chosen to
  begin with, so that a game is never put down against a player the reader did
  not choose. In a knockout, choosing the winner chooses who they are drawn
  against as the loser, where the reader sees it and can choose another. A
  withdrawn player is not offered, since they play no more of the competition,
  and nor is a bye, which is nobody. A score is typed as the scorer wrote it
  down: its number of points, and whatever follows, which is kept, as "26tp"
  (`score.feature`). A game won on equal points says who won it by a mark after
  the winner's score, as "6w". So each score is typed on a phone's keyboard of
  letters rather than a keypad of numbers.

  Scores come in a batch, read off a board or a card at the end of a round,
  so Add Game does not close the dialog. It adds the game, says in words which
  game was added, and empties the fields for the next, with the reader back
  on the winner. A screen reader is told as well, since nothing else on the
  dialog changes where the reader is. Whenever a game is added, the Scores
  tab beneath asks for its list again.

  Everything is required. What is refused is said beneath the field it is
  about, by the refusal's code, and what was chosen and typed stays so that
  it can be put right: a winner or a loser not chosen, a score not typed, a
  score that does not begin with a digit, the same player chosen as both, a
  loser's score marked as the winner's, and a winner's score that is fewer
  than the loser's, or equal to it with no mark where the tournament does
  not allow drawn games (`score.feature`). A refusal about no one field, such
  as a knockout refusing two players who are not drawn to meet, is said above
  the fields, and so is a knockout refusing any game while a place in its
  draw is left empty. Add Score does not open the dialog on a knockout whose
  draw is not filled (`scores_tab.feature`), so that is met only where a
  place is emptied while the dialog is open. Nothing refused is kept, and the
  dialog stays open.

  A score entered wrongly is corrected from its Edit on the Scores tab, which
  opens the same dialog titled "Edit Score". It begins with the winner and
  the loser chosen as they are, and each score as it was typed. Its button
  is Save rather than Add Game.

  Whether its players can be changed is whether the score could be archived
  (`scores_tab.feature`). A score that could be archived could be taken away and
  added again with other players, so the dialog lets them be chosen again, from
  those playing, as when adding, and the reader begins on the winner. The
  score's own players are offered too, even one who has withdrawn since, so that
  the dialog begins on the score as it is. Nobody is not offered, since the
  score already has its players. A score that cannot be archived is one in a
  knockout whose winner has played on, and changing who won it would leave that
  next game played by somebody who had not got there. So its players are shown
  as they are and cannot be changed, its scores alone can be, and the reader
  begins on the winner's score. A correction is one score, not a batch, so Save
  closes the dialog, and the Scores tab beneath asks for its list again.
  Cancelling keeps the score as it was. Either way the reader is back on the
  Edit they pressed.

  What a correction refuses is said as what adding refuses is: a score left
  empty, one that does not begin with a digit, the same player chosen as
  both, a loser's score marked, and a winner's score not ahead of the
  loser's, each beside its field, and in a knockout two players not drawn to
  meet, above the fields. So is other players for a score whose winner has
  played on since the dialog was opened (`Competition.WinnerHasPlayedOn`),
  which is met only then, since the dialog does not let its players be
  chosen once they have. Scores
  that would make a game won into a drawn one, where the tournament allows
  drawn games, are about neither field alone, and are said above the fields
  (`Game.ResultChanged`). Nothing refused is kept, and the dialog stays open.

  The admin draws the dialog itself, so every scenario here runs scripts, and
  it is read on a phone's width, as the rest of the admin is.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, with the password "correct horse battery staple"
    And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"
    And "organiser@example.com" has created the tournament "Spring Open"
    And the tournament "Spring Open" starts on "2026-10-03"
    And the tournament "Spring Open" is for the sport "ac"
    And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
    And "organiser@example.com" has added the player "Alex Another" to "Spring Open"
    And "organiser@example.com" has added the player "Chris Third" to "Spring Open"
    And "organiser@example.com" has added the block "Block A" to "Spring Open"
    And "organiser@example.com" has entered the player "Sam Someone" in "Block A" of "Spring Open"
    And "organiser@example.com" has entered the player "Alex Another" in "Block A" of "Spring Open"
    And "organiser@example.com" has entered the player "Chris Third" in "Block A" of "Spring Open"

  Rule: Add Score opens the dialog

    Scenario: Add Score opens the score dialog
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then the score dialog is open

    Scenario: The dialog is titled for what it does
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then the score dialog is titled "Add Score"

    Scenario: A scorer can open the dialog
      Given "scorer@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "organiser@example.com" has made "scorer@example.com" a scorer of "Spring Open"
      And the reader has signed in as "scorer@example.com" with the password "another horse battery staple"
      And the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then the score dialog is open

    Scenario Outline: The dialog asks for what a game is
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then the score dialog asks for "<field>"

      Examples:
        | field          |
        | Winner         |
        | Winner's score |
        | Loser          |
        | Loser's score  |

    Scenario Outline: The dialog begins with nothing chosen or typed
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then "<field>" is empty

      Examples:
        | field          |
        | Winner         |
        | Winner's score |
        | Loser          |
        | Loser's score  |

    Scenario: The dialog adds with Add Game
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then the score dialog's first button is "Add Game"

  Rule: The dialog reads as the result is said aloud

    Scenario: The winner is above the loser
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then "Winner" is above "Loser"

    Scenario: The dialog says "beat" between the winner and the loser
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then the score dialog says "beat" between "Winner" and "Loser"

    Scenario: The winner's score is on the winner's row
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then "Winner's score" is beside "Winner"

    Scenario: The loser's score is on the loser's row
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then "Loser's score" is beside "Loser"

    Scenario: Add Game is below the loser
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then "Loser" is above "Add Game"

    Scenario: Cancel is below Add Game
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then "Add Game" is above "Cancel"

  Rule: The players offered are those playing, in the competition's order

    Scenario Outline: A player playing is offered as each of winner and loser
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then "Sam Someone" is offered as the "<field>"

      Examples:
        | field  |
        | Winner |
        | Loser  |

    Scenario: The players are offered in the competition's order
      Given "organiser@example.com" has moved the player "Chris Third" in "Block A" of "Spring Open" up
      And the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then "Chris Third" is offered before "Alex Another" as the "Winner"

    Scenario: A withdrawn player is not offered
      Given "organiser@example.com" has withdrawn the player "Chris Third" from "Block A" of "Spring Open"
      And the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then "Chris Third" is not offered as the "Winner"

    Scenario: A player of the tournament not in the competition is not offered
      Given "organiser@example.com" has added the player "Pat Fourth" to "Spring Open"
      And the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then "Pat Fourth" is not offered as the "Winner"

    Scenario: A bye is not offered
      Given "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      And the scores of "Final Stage" in "Spring Open" are open
      When "Add Score" is pressed
      Then "Bye" is not offered as the "Winner"

    Scenario: No player is the first choice
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then the first choice offered as the "Winner" is nobody

  Rule: In a knockout, choosing the winner chooses who they are playing as the loser

    A knockout's draw says who each player is playing now, so once the
    winner is chosen the loser is already known: it is who the winner is
    drawn against in the round they have reached. Choosing the winner chooses
    that player as the loser, in place of whoever was chosen before, and the
    reader can still choose someone else. A winner who is playing nobody yet,
    waiting on a bye or on a game still to be played, or who is out, leaves
    the loser as it was. A block or a Swiss has no draw, so nothing is chosen
    for the reader there.

    The knockout's draw is four places, each round the best of 1: Sam
    Someone plays Alex Another in the first round, and Chris Third plays
    whoever is in the fourth place. A game is added only once every place is
    filled (`add_game.feature`), and Add Score opens the dialog only then
    (`scores_tab.feature`), so a bye fills the fourth where nobody else does.

    Background:
      Given "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage" of "Spring Open"

    Scenario: Choosing the winner chooses who they are drawn against as the loser
      Given "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      And the scores of "Final Stage" in "Spring Open" are open
      And "Add Score" is pressed
      When "Sam Someone" is chosen as the "Winner"
      Then the "Loser" chosen is "Alex Another"

    Scenario: Either player of a game chosen as the winner chooses the other as the loser
      Given "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      And the scores of "Final Stage" in "Spring Open" are open
      And "Add Score" is pressed
      When "Alex Another" is chosen as the "Winner"
      Then the "Loser" chosen is "Sam Someone"

    Scenario: The loser chosen is from the winner's own game
      Given "organiser@example.com" has added the player "Pat Fourth" to "Spring Open"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Final Stage" of "Spring Open"
      And the scores of "Final Stage" in "Spring Open" are open
      And "Add Score" is pressed
      When "Chris Third" is chosen as the "Winner"
      Then the "Loser" chosen is "Pat Fourth"

    Scenario: A winner who has won their round is drawn against who they play next
      Given "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Final Stage" of "Spring Open"
      And the scores of "Final Stage" in "Spring Open" are open
      And "Add Score" is pressed
      When "Sam Someone" is chosen as the "Winner"
      Then the "Loser" chosen is "Chris Third"

    Scenario: The loser chosen before is replaced by who the winner is playing
      Given "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      And the scores of "Final Stage" in "Spring Open" are open
      And "Add Score" is pressed
      And "Chris Third" is chosen as the "Loser"
      When "Sam Someone" is chosen as the "Winner"
      Then the "Loser" chosen is "Alex Another"

    Scenario: Choosing another winner chooses who that winner is playing
      Given "organiser@example.com" has added the player "Pat Fourth" to "Spring Open"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Final Stage" of "Spring Open"
      And the scores of "Final Stage" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      When "Chris Third" is chosen as the "Winner"
      Then the "Loser" chosen is "Pat Fourth"

    Scenario: The reader can choose another loser once the winner is chosen
      Given "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      And the scores of "Final Stage" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      When "Chris Third" is chosen as the "Loser"
      Then the "Loser" chosen is "Chris Third"

    Scenario: A winner drawn against a bye leaves the loser empty
      Given "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      And the scores of "Final Stage" in "Spring Open" are open
      And "Add Score" is pressed
      When "Chris Third" is chosen as the "Winner"
      Then "Loser" is empty

    Scenario: A winner drawn against a bye leaves the loser as it was chosen
      Given "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      And the scores of "Final Stage" in "Spring Open" are open
      And "Add Score" is pressed
      And "Alex Another" is chosen as the "Loser"
      When "Chris Third" is chosen as the "Winner"
      Then the "Loser" chosen is "Alex Another"

    Scenario: A winner who is out of the knockout leaves the loser empty
      Given "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Final Stage" of "Spring Open"
      And the scores of "Final Stage" in "Spring Open" are open
      And "Add Score" is pressed
      When "Alex Another" is chosen as the "Winner"
      Then "Loser" is empty

    Scenario: A block chooses no loser for the reader
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      When "Sam Someone" is chosen as the "Winner"
      Then "Loser" is empty

  Rule: A score can be typed with what follows its number

    Scenario Outline: A score does not bring up a keypad of numbers
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then "<field>" does not bring up a keypad of numbers

      Examples:
        | field          |
        | Winner's score |
        | Loser's score  |

  Rule: The dialog sits over the page, and nothing outside it can be reached

    Scenario: Opening the dialog leaves the address as it was
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then the address is "/admin/2026/ac/spring-open/competitions/block-a"

    Scenario: The dialog is announced as a modal dialog
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then the score dialog is announced as a modal dialog

    Scenario: The dialog is named by its title
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then the score dialog is named "Add Score"

    Scenario: The reader is put on the winner when the dialog opens
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then "Winner" has the focus

    Scenario: The keyboard does not leave the dialog going forward
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      When Tab is pressed until the focus comes round again
      Then the focus never left the score dialog

    Scenario: The keyboard does not leave the dialog going back
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      When Shift and Tab are pressed until the focus comes round again
      Then the focus never left the score dialog

  Rule: Cancel closes the dialog and keeps nothing

    Scenario: The dialog has a Cancel button
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then the score dialog's second button is "Cancel"

    Scenario: Cancel closes the dialog
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      When "Cancel" is pressed
      Then the score dialog is not open

    Scenario: Escape closes the dialog
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      When Escape is pressed
      Then the score dialog is not open

    Scenario: Cancelling adds no game
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "26" is typed as the "Winner's score"
      And "Alex Another" is chosen as the "Loser"
      And "17" is typed as the "Loser's score"
      When "Cancel" is pressed
      Then "Block A" of "Spring Open" has no scores

    Scenario: Cancelling keeps the games already added
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "26" is typed as the "Winner's score"
      And "Alex Another" is chosen as the "Loser"
      And "17" is typed as the "Loser's score"
      And "Add Game" is pressed
      When "Cancel" is pressed
      Then "Block A" of "Spring Open" has the score of "Sam Someone" beating "Alex Another" 26 to 17

    Scenario: The reader is back on Add Score once the dialog is cancelled
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      When "Cancel" is pressed
      Then "Add Score" has the focus

  Rule: Add Game adds the game and empties the dialog for the next

    Background:
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "26" is typed as the "Winner's score"
      And "Alex Another" is chosen as the "Loser"
      And "17" is typed as the "Loser's score"

    Scenario: The game added is one of the competition's
      When "Add Game" is pressed
      Then "Block A" of "Spring Open" has the score of "Sam Someone" beating "Alex Another" 26 to 17

    Scenario: The game added is listed on the Scores tab beneath
      When "Add Game" is pressed
      Then the score of "Sam Someone" beating "Alex Another" is listed

    Scenario: Adding leaves the dialog open
      When "Add Game" is pressed
      Then the score dialog is open

    Scenario: Adding says which game was added
      When "Add Game" is pressed
      Then the score dialog says the game "Sam Someone" won against "Alex Another" was added

    Scenario: Which game was added is told to a screen reader
      When "Add Game" is pressed
      Then what the score dialog says about the game added is announced

    Scenario Outline: Adding empties each field
      When "Add Game" is pressed
      Then "<field>" is empty

      Examples:
        | field          |
        | Winner         |
        | Winner's score |
        | Loser          |
        | Loser's score  |

    Scenario: Adding puts the reader back on the winner
      When "Add Game" is pressed
      Then "Winner" has the focus

    Scenario: A second game is added after the first
      Given "Add Game" is pressed
      And "Chris Third" is chosen as the "Winner"
      And "26" is typed as the "Winner's score"
      And "Sam Someone" is chosen as the "Loser"
      And "3" is typed as the "Loser's score"
      When "Add Game" is pressed
      Then "Block A" of "Spring Open" has the score of "Chris Third" beating "Sam Someone" 26 to 3

    Scenario: The second game added is the one said to be added
      Given "Add Game" is pressed
      And "Chris Third" is chosen as the "Winner"
      And "26" is typed as the "Winner's score"
      And "Sam Someone" is chosen as the "Loser"
      And "3" is typed as the "Loser's score"
      When "Add Game" is pressed
      Then the score dialog says the game "Chris Third" won against "Sam Someone" was added

    Scenario: Which game was added is no longer said once the next winner is chosen
      Given "Add Game" is pressed
      When "Chris Third" is chosen as the "Winner"
      Then the score dialog says no game was added

  Rule: A score that says walkover asks first whether to withdraw the opponent instead

    A score with "w/o", "wo", "walkover" or "walk over" in it, in any case,
    says the loser did not play: a walkover. "Walk over" may be written with
    a hyphen or more than one space. Each stands as a word and not as
    letters inside one, in any alphabet, so "two", "won" and "woł" say
    nothing of the kind. A digit beside one does not stop it saying so, as
    "26w/o" is written. A
    competition has a better way to say that. A player who is
    withdrawn plays no more of it, and the games they have not played are
    decided without them (`competition_players_tab.feature`), where a walkover
    typed as a score is a game that was never played counted as one that was.
    So pressing Add Game on such a score does not add it yet. It asks, in a
    second dialog over the first, naming the loser, what to do: Withdraw
    opponent, Add score, or Cancel. Which side's score says it makes no
    difference.

    Only a new score asks. A score that was kept can be corrected without
    being asked about what it already said, and a test has no player to
    withdraw.

    Background:
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "Alex Another" is chosen as the "Loser"

    Scenario Outline: A score that says walkover asks what to do, however it is written
      Given "<winner's score>" is typed as the "Winner's score"
      And "<loser's score>" is typed as the "Loser's score"
      When the score dialog is sent and asks about a walkover
      Then the walkover question is open

      Examples:
        | winner's score | loser's score |
        | 26 w/o         | 0             |
        | 26 W/O         | 0             |
        | 26 W/o         | 0             |
        | 26w/o          | 0             |
        | 26             | 0 w/o         |
        | 26 wo          | 0             |
        | 26 WO          | 0             |
        | 26             | 0 wo          |
        | 26 walkover    | 0             |
        | 26 Walkover    | 0             |
        | 26             | 0 walkover    |
        | 26 walk over   | 0             |
        | 26 Walk Over   | 0             |
        | 26             | 0 walk over   |
        | 26 walk  over  | 0             |
        | 26 walk-over   | 0             |
        | 26             | 0 Walk-Over   |

    Scenario Outline: A score with those letters inside another word does not say walkover
      Given "<winner's score>" is typed as the "Winner's score"
      And "<loser's score>" is typed as the "Loser's score"
      When "Add Game" is pressed
      Then the walkover question is not open

      Examples:
        | winner's score | loser's score |
        | 26 two         | 0             |
        | 26 won         | 0             |
        | 26             | 0 wolf        |
        | 26             | 0 woł         |
        | 26 éwo         | 0             |

    Scenario: A score that does not say walkover is added as it always was
      Given "26" is typed as the "Winner's score"
      And "17" is typed as the "Loser's score"
      When "Add Game" is pressed
      Then "Block A" of "Spring Open" has the score of "Sam Someone" beating "Alex Another" 26 to 17

    Scenario: A score that does not say walkover asks nothing
      Given "26" is typed as the "Winner's score"
      And "17" is typed as the "Loser's score"
      When "Add Game" is pressed
      Then the walkover question is not open

    Scenario: The question names the loser, the player it would withdraw
      Given "26 w/o" is typed as the "Winner's score"
      And "0" is typed as the "Loser's score"
      When the score dialog is sent and asks about a walkover
      Then the walkover question names "Alex Another"

    Scenario Outline: The question offers its three ways in order
      Given "26 w/o" is typed as the "Winner's score"
      And "0" is typed as the "Loser's score"
      When the score dialog is sent and asks about a walkover
      Then the walkover question's <place> button is "<words>"

      Examples:
        | place  | words             |
        | first  | Withdraw opponent |
        | second | Add score         |
        | third  | Cancel            |

    Scenario: Asking adds no game
      Given "26 w/o" is typed as the "Winner's score"
      And "0" is typed as the "Loser's score"
      When the score dialog is sent and asks about a walkover
      Then "Block A" of "Spring Open" has no scores

    Scenario: Withdraw opponent withdraws the loser
      Given "26 w/o" is typed as the "Winner's score"
      And "0" is typed as the "Loser's score"
      And the score dialog is sent and asks about a walkover
      When "Withdraw opponent" is pressed in the walkover question
      Then "Alex Another" is withdrawn from "Block A" of "Spring Open"

    Scenario: Withdraw opponent withdraws nobody else
      Given "26 w/o" is typed as the "Winner's score"
      And "0" is typed as the "Loser's score"
      And the score dialog is sent and asks about a walkover
      When "Withdraw opponent" is pressed in the walkover question
      Then "Sam Someone" is not withdrawn from "Block A" of "Spring Open"

    Scenario: Withdraw opponent adds no game
      Given "26 w/o" is typed as the "Winner's score"
      And "0" is typed as the "Loser's score"
      And the score dialog is sent and asks about a walkover
      When "Withdraw opponent" is pressed in the walkover question
      Then "Block A" of "Spring Open" has no scores

    Scenario: Withdraw opponent closes the question and leaves the score dialog open
      Given "26 w/o" is typed as the "Winner's score"
      And "0" is typed as the "Loser's score"
      And the score dialog is sent and asks about a walkover
      When "Withdraw opponent" is pressed in the walkover question
      Then the walkover question is not open
      And the score dialog is open

    Scenario: Withdraw opponent empties the score dialog for the next game
      Given "26 w/o" is typed as the "Winner's score"
      And "0" is typed as the "Loser's score"
      And the score dialog is sent and asks about a walkover
      When "Withdraw opponent" is pressed in the walkover question
      Then "Winner" is empty

    Scenario: Add score adds the game as it was typed
      Given "26 w/o" is typed as the "Winner's score"
      And "0" is typed as the "Loser's score"
      And the score dialog is sent and asks about a walkover
      When "Add score" is pressed in the walkover question
      Then "Block A" of "Spring Open" has the score of "Sam Someone" beating "Alex Another" kept as "26 w/o" to "0"

    Scenario: Add score withdraws nobody
      Given "26 w/o" is typed as the "Winner's score"
      And "0" is typed as the "Loser's score"
      And the score dialog is sent and asks about a walkover
      When "Add score" is pressed in the walkover question
      Then "Alex Another" is not withdrawn from "Block A" of "Spring Open"

    Scenario: Add score closes the question and says which game was added
      Given "26 w/o" is typed as the "Winner's score"
      And "0" is typed as the "Loser's score"
      And the score dialog is sent and asks about a walkover
      When "Add score" is pressed in the walkover question
      Then the walkover question is not open
      And the score dialog says the game "Sam Someone" won against "Alex Another" was added

    Scenario: Cancel in the question adds no game
      Given "26 w/o" is typed as the "Winner's score"
      And "0" is typed as the "Loser's score"
      And the score dialog is sent and asks about a walkover
      When "Cancel" is pressed in the walkover question
      Then "Block A" of "Spring Open" has no scores

    Scenario: Cancel in the question withdraws nobody
      Given "26 w/o" is typed as the "Winner's score"
      And "0" is typed as the "Loser's score"
      And the score dialog is sent and asks about a walkover
      When "Cancel" is pressed in the walkover question
      Then "Alex Another" is not withdrawn from "Block A" of "Spring Open"

    Scenario: Cancel in the question leaves the score dialog as it was
      Given "26 w/o" is typed as the "Winner's score"
      And "0" is typed as the "Loser's score"
      And the score dialog is sent and asks about a walkover
      When "Cancel" is pressed in the walkover question
      Then the walkover question is not open
      And the score dialog is open
      And "Winner's score" says "26 w/o"

    Scenario: Escape in the question does what Cancel does
      Given "26 w/o" is typed as the "Winner's score"
      And "0" is typed as the "Loser's score"
      And the score dialog is sent and asks about a walkover
      When Escape is pressed
      Then the walkover question is not open
      And the score dialog is open

  Rule: A walkover is asked about only for a game that could be added

    The question offers to withdraw the loser, so it is asked only once there
    is a loser to withdraw and the game is otherwise one the site would take.
    A game with a player not chosen, or the same player on both sides, is
    refused beside the field it is about, as it is whatever its scores say,
    and nobody is withdrawn from a form that was not valid.

    Background:
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      And "26 w/o" is typed as the "Winner's score"
      And "0" is typed as the "Loser's score"

    Scenario Outline: A game with nobody chosen as one side is refused and not asked about
      Given "<chosen>" is chosen as the "<chosen side>"
      When "Add Game" is pressed
      Then "<missing side>" is refused with "<code>"
      And the walkover question is not open

      Examples:
        | chosen       | chosen side | missing side | code               |
        | Sam Someone  | Winner      | Loser        | Game.LoserMissing  |
        | Alex Another | Loser       | Winner       | Game.WinnerMissing |

    Scenario: A game with the same player on both sides is refused and not asked about
      Given "Sam Someone" is chosen as the "Winner"
      And "Sam Someone" is chosen as the "Loser"
      When "Add Game" is pressed
      Then "Loser" is refused with "Game.SamePlayer"
      And the walkover question is not open

    Scenario: A refused game withdraws nobody
      Given "Sam Someone" is chosen as the "Winner"
      And "Sam Someone" is chosen as the "Loser"
      When "Add Game" is pressed
      Then "Sam Someone" is not withdrawn from "Block A" of "Spring Open"

  Rule: Every word the walkover question says is in the reader's language

    Scenario: The question is in the reader's language
      Given a browser that asks for "en-XA"
      And the scores of "Block A" in "Spring Open" are open
      And the way to add a score is pressed
      And "Sam Someone" is chosen as the winner in the score dialog
      And "Alex Another" is chosen as the loser in the score dialog
      And "26 w/o" is typed as the winner's score in the score dialog
      And "0" is typed as the loser's score in the score dialog
      When the score dialog is sent and asks about a walkover
      Then every word in the walkover question but the player's name is in the test locale

  Rule: A score corrected is not asked about

    Scenario: A score corrected to say walkover is saved as it was typed
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the scores of "Block A" in "Spring Open" are open
      And the way to correct the score of "Sam Someone" beating "Alex Another" is pressed
      And "26 w/o" is typed as the "Winner's score"
      When "Save" is pressed
      Then "Block A" of "Spring Open" has the score of "Sam Someone" beating "Alex Another" kept as "26 w/o" to "17"

  Rule: What is refused is said beside the field it is about

    Each refusal is said in its own words as well as by its code. The admin
    is sent the words it says rather than every word the site has
    (`admin.feature`), and a refusal whose words it was not sent is said in
    its words for any, which are in the reader's language too, so only its
    own words show that it was sent them.

    The knockout's draw is four places, each round the best of 1, so Sam
    Someone plays Alex Another in the first round and Chris Third is drawn
    against a bye: Sam Someone and Chris Third are not drawn to meet. Without
    the bye, a place is left empty, and no game is added.

    Scenario Outline: A game with a field left empty is refused beside that field
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "26" is typed as the "Winner's score"
      And "Alex Another" is chosen as the "Loser"
      And "17" is typed as the "Loser's score"
      And "<field>" is emptied
      When "Add Game" is pressed
      Then "<field>" is refused with "<code>"
      And the modal dialog says the words for "<code>"

      Examples:
        | field          | code                    |
        | Winner         | Game.WinnerMissing      |
        | Winner's score | Game.WinnerScoreMissing |
        | Loser          | Game.LoserMissing       |
        | Loser's score  | Game.LoserScoreMissing  |

    Scenario Outline: A score that does not begin with a digit is refused beside it
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "26" is typed as the "Winner's score"
      And "Alex Another" is chosen as the "Loser"
      And "<score>" is typed as the "Loser's score"
      When "Add Game" is pressed
      Then "Loser's score" is refused with "<code>"
      And the modal dialog says the words for "<code>"

      Examples:
        | score | code           |
        | -1    | Score.NoPoints |
        | w     | Score.NoPoints |

    Scenario: The same player as winner and loser is refused beside the loser
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "26" is typed as the "Winner's score"
      And "Sam Someone" is chosen as the "Loser"
      And "17" is typed as the "Loser's score"
      When "Add Game" is pressed
      Then "Loser" is refused with "Game.SamePlayer"
      And the modal dialog says the words for "Game.SamePlayer"

    Scenario Outline: A winner's score not more than the loser's is refused beside the winner's score
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "<winner>" is typed as the "Winner's score"
      And "Alex Another" is chosen as the "Loser"
      And "<loser>" is typed as the "Loser's score"
      When "Add Game" is pressed
      Then "Winner's score" is refused with "Game.WinnerNotAhead"
      And the modal dialog says the words for "Game.WinnerNotAhead"

      Examples:
        | winner | loser |
        | 17     | 26    |
        | 17     | 17    |

    Scenario: A winner's score marked, equal to the loser's, is added
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "6w" is typed as the "Winner's score"
      And "Alex Another" is chosen as the "Loser"
      And "6" is typed as the "Loser's score"
      When "Add Game" is pressed
      Then "Block A" of "Spring Open" has the score of "Sam Someone" beating "Alex Another" 6w to 6

    Scenario: What follows a score's number is kept
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "26tp" is typed as the "Winner's score"
      And "Alex Another" is chosen as the "Loser"
      And "17" is typed as the "Loser's score"
      When "Add Game" is pressed
      Then "Block A" of "Spring Open" has the score of "Sam Someone" beating "Alex Another" 26tp to 17

    Scenario: A loser's score marked is refused beside the loser's score
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "26" is typed as the "Winner's score"
      And "Alex Another" is chosen as the "Loser"
      And "17w" is typed as the "Loser's score"
      When "Add Game" is pressed
      Then "Loser's score" is refused with "Game.LoserMarked"
      And the modal dialog says the words for "Game.LoserMarked"

    Scenario: Two players of a knockout who are not drawn to meet are refused above the fields
      Given "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      And the scores of "Final Stage" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "26" is typed as the "Winner's score"
      And "Chris Third" is chosen as the "Loser"
      And "17" is typed as the "Loser's score"
      When "Add Game" is pressed
      Then the score dialog says "Competition.NotDrawnToMeet" above the fields
      And the modal dialog says the words for "Competition.NotDrawnToMeet"

    Scenario: A game in a knockout with a place emptied while the dialog is open is refused above the fields
      Given "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered a bye in "Final Stage" of "Spring Open"
      And the scores of "Final Stage" in "Spring Open" are open
      And "Add Score" is pressed
      # Waited for, so that the place is emptied once the dialog has its players
      # and not while it is still asking for them, which it would then fail to read.
      And "Chris Third" is offered as the "Winner"
      And "organiser@example.com" has removed the player "Chris Third" from "Final Stage" of "Spring Open"
      And "Sam Someone" is chosen as the "Winner"
      And "26" is typed as the "Winner's score"
      And "Alex Another" is chosen as the "Loser"
      And "17" is typed as the "Loser's score"
      When "Add Game" is pressed
      Then the score dialog says "Competition.DrawNotFilled" above the fields
      And the modal dialog says the words for "Competition.DrawNotFilled"

    Scenario: A winner's score equal to the loser's with no mark is added where the competition allows drawn results
      Given the competition is to allow drawn results
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block B" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block B" of "Spring Open"
      And the scores of "Block B" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "6" is typed as the "Winner's score"
      And "Alex Another" is chosen as the "Loser"
      And "6" is typed as the "Loser's score"
      When "Add Game" is pressed
      Then "Block B" of "Spring Open" has the score of "Sam Someone" beating "Alex Another" 6 to 6

    Scenario: A winner's score one more than the loser's is added
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "18" is typed as the "Winner's score"
      And "Alex Another" is chosen as the "Loser"
      And "17" is typed as the "Loser's score"
      When "Add Game" is pressed
      Then "Block A" of "Spring Open" has the score of "Sam Someone" beating "Alex Another" 18 to 17

    Scenario: A loser's score of 0 is added
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "26" is typed as the "Winner's score"
      And "Alex Another" is chosen as the "Loser"
      And "0" is typed as the "Loser's score"
      When "Add Game" is pressed
      Then "Block A" of "Spring Open" has the score of "Sam Someone" beating "Alex Another" 26 to 0

    Scenario: A refused game is not added
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "26" is typed as the "Winner's score"
      And "Sam Someone" is chosen as the "Loser"
      And "17" is typed as the "Loser's score"
      When "Add Game" is pressed
      Then "Block A" of "Spring Open" has no scores

    Scenario: A refused dialog stays open
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "26" is typed as the "Winner's score"
      And "Sam Someone" is chosen as the "Loser"
      And "17" is typed as the "Loser's score"
      When "Add Game" is pressed
      Then the score dialog is open

    Scenario: A refused dialog keeps what was typed
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "26" is typed as the "Winner's score"
      And "Sam Someone" is chosen as the "Loser"
      And "17" is typed as the "Loser's score"
      When "Add Game" is pressed
      Then "Winner's score" says "26"

    Scenario: A refused dialog says no game was added
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "26" is typed as the "Winner's score"
      And "Sam Someone" is chosen as the "Loser"
      And "17" is typed as the "Loser's score"
      When "Add Game" is pressed
      Then the score dialog says no game was added

    Scenario: The reader is taken to the field refused
      Given the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "26" is typed as the "Winner's score"
      And "Sam Someone" is chosen as the "Loser"
      And "17" is typed as the "Loser's score"
      When "Add Game" is pressed
      Then "Loser" has the focus

  Rule: Players the site fails to answer are said above the fields

    A failure answered with no code of its own, as an error of the site's is,
    is said as `Unknown`, rather than the dialog offering nobody, which would
    look like a competition with no players still arriving. It says that the
    players could not be read, and not that the game could not be added, which
    the reader has not yet tried. Asking again is by closing the dialog and
    opening it again, which the words say.

    A reply that is well made but has no players in it is no more a list of
    players than an error is, and is said the same way, rather than offering
    nobody as though the competition had none. The players arrive when they
    arrive, and may fail after the reader has already tried to add a game, so
    what is said of that is kept and the failure is said as well, rather than
    put in its place.

    Scenario: Players the site fails to answer are said above the fields
      Given the scores of "Block A" in "Spring Open" are open
      And the competition's players are answered with a server error
      When "Add Score" is pressed
      Then the score dialog says "Unknown" above the fields
      And the modal dialog says the words for "admin.score.playersUnread"

    Scenario: A reply with no players in it is said the same way
      Given the scores of "Block A" in "Spring Open" are open
      And the competition's players are answered with a reply that has none
      When "Add Score" is pressed
      Then the score dialog says "Unknown" above the fields
      And the modal dialog says the words for "admin.score.playersUnread"

    Scenario: What was refused before the failure arrived is still said
      Given the scores of "Block A" in "Spring Open" are open
      And the competition's players are held back and then answered with a server error
      And "Add Score" is pressed
      And "Add Game" is pressed
      When the players held back are let through
      Then "Winner" is refused with "Game.WinnerMissing"
      And the modal dialog says the words for "admin.score.playersUnread"

  Rule: A score's Edit opens the dialog on that score, to correct it

    Background:
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the scores of "Block A" in "Spring Open" are open

    Scenario: Edit opens the score dialog
      When "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      Then the score dialog is open

    Scenario: The dialog to correct a score is titled for what it does
      When "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      Then the score dialog is titled "Edit Score"

    Scenario: The dialog to correct a score saves with Save
      When "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      Then the score dialog's first button is "Save"

    Scenario Outline: The dialog begins with the score's players chosen
      When "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      Then the "<field>" chosen is "<player>"

      Examples:
        | field  | player       |
        | Winner | Sam Someone  |
        | Loser  | Alex Another |

    Scenario Outline: The dialog begins with the score's scores
      When "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      Then "<field>" says "<score>"

      Examples:
        | field          | score |
        | Winner's score | 26    |
        | Loser's score  | 17    |

  Rule: A score that could be archived can have its players changed

    Every score in a block can be archived.

    Background:
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the scores of "Block A" in "Spring Open" are open

    Scenario Outline: The score's players can be changed
      When "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      Then "<field>" can be changed

      Examples:
        | field  |
        | Winner |
        | Loser  |

    Scenario Outline: Every player playing is offered
      When "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      Then "Chris Third" is offered as the "<field>"

      Examples:
        | field  |
        | Winner |
        | Loser  |

    Scenario: The reader begins on the winner
      When "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      Then "Winner" has the focus

    Scenario: A score given another winner is kept with them
      Given "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      And "Chris Third" is chosen as the "Winner"
      When "Save" is pressed
      Then "Block A" of "Spring Open" has the score of "Chris Third" beating "Alex Another" 26 to 17

    Scenario: A score given another winner no longer has the one it had
      Given "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      And "Chris Third" is chosen as the "Winner"
      When "Save" is pressed
      Then "Block A" of "Spring Open" does not have the score of "Sam Someone" beating "Alex Another" 26 to 17

    Scenario: A score given another loser is kept with them
      Given "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      And "Chris Third" is chosen as the "Loser"
      When "Save" is pressed
      Then "Block A" of "Spring Open" has the score of "Sam Someone" beating "Chris Third" 26 to 17

    Scenario: A score whose winner and loser are swapped is kept the other way round
      Given "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      And "Alex Another" is chosen as the "Winner"
      And "Sam Someone" is chosen as the "Loser"
      When "Save" is pressed
      Then "Block A" of "Spring Open" has the score of "Alex Another" beating "Sam Someone" 26 to 17

    Scenario: A score given another winner is listed with them
      Given "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      And "Chris Third" is chosen as the "Winner"
      When "Save" is pressed
      Then the first score listed shows "Chris Third" as its winner

    Scenario: The same player as winner and loser is refused beside the loser
      Given "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      And "Alex Another" is chosen as the "Winner"
      When "Save" is pressed
      Then "Loser" is refused with "Game.SamePlayer"
      And the modal dialog says the words for "Game.SamePlayer"

    Scenario: A refused change of players keeps the score it had
      Given "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      And "Alex Another" is chosen as the "Winner"
      When "Save" is pressed
      Then "Block A" of "Spring Open" has the score of "Sam Someone" beating "Alex Another" 26 to 17

  Rule: A score's own players are offered even once they have withdrawn

    A player who withdraws after playing keeps the games they played, and
    their scores can still be corrected. So the dialog begins on them as on
    anybody, rather than on nobody, and a correction that keeps them keeps
    them. A withdrawn player who is not one of the score's is still not
    offered, since they play no more of the competition.

    Background:
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And "organiser@example.com" has withdrawn the player "Sam Someone" from "Block A" of "Spring Open"
      And the scores of "Block A" in "Spring Open" are open

    Scenario: The score's winner who has withdrawn begins chosen
      When "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      Then the "Winner" chosen is "Sam Someone"

    Scenario Outline: The score's player who has withdrawn is offered
      When "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      Then "Sam Someone" is offered as the "<field>"

      Examples:
        | field  |
        | Winner |
        | Loser  |

    Scenario: A withdrawn player who is not one of the score's is not offered
      Given "organiser@example.com" has withdrawn the player "Chris Third" from "Block A" of "Spring Open"
      When "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      Then "Chris Third" is not offered as the "Winner"

    Scenario: The scores of a score whose winner has withdrawn can be corrected
      Given "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      And "10" is typed as the "Loser's score"
      When "Save" is pressed
      Then "Block A" of "Spring Open" has the score of "Sam Someone" beating "Alex Another" 26 to 10

  Rule: A score corrected is never given nobody as a player

    Adding begins on nobody, so that a game is never put down against a
    player the reader did not choose. A score being corrected already has
    its players, and nobody is not a player, so it is not offered.

    Background:
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the scores of "Block A" in "Spring Open" are open

    Scenario Outline: Nobody is not offered
      When "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      Then nobody is not offered as the "<field>"

      Examples:
        | field  |
        | Winner |
        | Loser  |

  Rule: In a knockout, a score that could be archived can be given players drawn to meet

    The knockout's draw is four places, each round the best of 1, so Sam
    Someone plays Alex Another and Chris Third plays Pat Fourth in the first
    round. Nobody has played on, so the score can be archived.

    Background:
      Given "organiser@example.com" has added the player "Pat Fourth" to "Spring Open"
      And the knockout's first round is to be the best of 1
      And the knockout's second round is to be the best of 1
      And "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Final Stage" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Final Stage" of "Spring Open"
      And the scores of "Final Stage" in "Spring Open" are open

    Scenario Outline: The score's players can be changed
      When "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      Then "<field>" can be changed

      Examples:
        | field  |
        | Winner |
        | Loser  |

    Scenario: A score in a knockout whose winner and loser are swapped is kept the other way round
      Given "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      And "Alex Another" is chosen as the "Winner"
      And "Sam Someone" is chosen as the "Loser"
      When "Save" is pressed
      Then "Final Stage" of "Spring Open" has the score of "Alex Another" beating "Sam Someone" 26 to 17

    Scenario: Players not drawn to meet are refused above the fields
      Given "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      And "Chris Third" is chosen as the "Loser"
      When "Save" is pressed
      Then the score dialog says "Competition.NotDrawnToMeet" above the fields
      And the modal dialog says the words for "Competition.NotDrawnToMeet"

    Scenario: A winner who has played on while the dialog is open is refused above the fields
      Given "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      And "Chris Third" has beaten "Pat Fourth" 26 to 20 in "Final Stage" of "Spring Open"
      And "Sam Someone" has beaten "Chris Third" 26 to 3 in "Final Stage" of "Spring Open"
      And "Alex Another" is chosen as the "Winner"
      And "Sam Someone" is chosen as the "Loser"
      When "Save" is pressed
      Then the score dialog says "Competition.WinnerHasPlayedOn" above the fields
      And the modal dialog says the words for "Competition.WinnerHasPlayedOn"

  Rule: A score that cannot be archived keeps its players

    The knockout is drawn as above, and Sam Someone has gone on to beat Chris
    Third in the second round, so the first round's score cannot be archived.

    Background:
      Given "organiser@example.com" has added the player "Pat Fourth" to "Spring Open"
      And the knockout's first round is to be the best of 1
      And the knockout's second round is to be the best of 1
      And "organiser@example.com" has added the knockout "Final Stage" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Chris Third" in "Final Stage" of "Spring Open"
      And "organiser@example.com" has entered the player "Pat Fourth" in "Final Stage" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Final Stage" of "Spring Open"
      And "Chris Third" has beaten "Pat Fourth" 26 to 20 in "Final Stage" of "Spring Open"
      And "Sam Someone" has beaten "Chris Third" 26 to 3 in "Final Stage" of "Spring Open"
      And the scores of "Final Stage" in "Spring Open" are open

    Scenario Outline: The score's players cannot be changed
      When "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      Then "<field>" cannot be changed

      Examples:
        | field  |
        | Winner |
        | Loser  |

    Scenario Outline: The score's players are shown as they are
      When "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      Then the "<field>" chosen is "<player>"

      Examples:
        | field  | player       |
        | Winner | Sam Someone  |
        | Loser  | Alex Another |

    Scenario: The reader begins on the winner's score
      When "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      Then "Winner's score" has the focus

    Scenario: Its scores can still be corrected
      Given "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      And "10" is typed as the "Loser's score"
      When "Save" is pressed
      Then "Final Stage" of "Spring Open" has the score of "Sam Someone" beating "Alex Another" 26 to 10

  Rule: A score begins as it was typed

    Scenario: What follows a score's number is there to correct
      Given "Sam Someone" has beaten "Alex Another" 26tp to 17 in "Block A" of "Spring Open"
      And the scores of "Block A" in "Spring Open" are open
      When "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      Then "Winner's score" says "26tp"

  Rule: Save corrects the score and closes the dialog

    Background:
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the scores of "Block A" in "Spring Open" are open
      And "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      And "10" is typed as the "Loser's score"

    Scenario: The game has its corrected score
      When "Save" is pressed
      Then "Block A" of "Spring Open" has the score of "Sam Someone" beating "Alex Another" 26 to 10

    Scenario: The game no longer has the score it had
      When "Save" is pressed
      Then "Block A" of "Spring Open" does not have the score of "Sam Someone" beating "Alex Another" 26 to 17

    Scenario: The corrected score is listed on the Scores tab beneath
      When "Save" is pressed
      Then the first score listed shows "10" as its loser's score

    Scenario: Save closes the dialog
      When "Save" is pressed
      Then the score dialog is not open

    Scenario: The reader is back on the score's Edit once it is saved
      When "Save" is pressed
      Then "Edit" on the score of "Sam Someone" beating "Alex Another" has the focus

  Rule: Cancel keeps the score as it was

    Background:
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the scores of "Block A" in "Spring Open" are open
      And "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      And "10" is typed as the "Loser's score"

    Scenario: Cancelling keeps the score it had
      When "Cancel" is pressed
      Then "Block A" of "Spring Open" has the score of "Sam Someone" beating "Alex Another" 26 to 17

    Scenario: The reader is back on the score's Edit once the dialog is cancelled
      When "Cancel" is pressed
      Then "Edit" on the score of "Sam Someone" beating "Alex Another" has the focus

  Rule: What a correction refuses is said where adding would say it

    Background:
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the scores of "Block A" in "Spring Open" are open
      And "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"

    Scenario Outline: A score emptied is refused beside it
      Given "<field>" is emptied
      When "Save" is pressed
      Then "<field>" is refused with "<code>"
      And the modal dialog says the words for "<code>"

      Examples:
        | field          | code                    |
        | Winner's score | Game.WinnerScoreMissing |
        | Loser's score  | Game.LoserScoreMissing  |

    Scenario: A score that does not begin with a digit is refused beside it
      Given "w" is typed as the "Loser's score"
      When "Save" is pressed
      Then "Loser's score" is refused with "Score.NoPoints"
      And the modal dialog says the words for "Score.NoPoints"

    Scenario Outline: A winner's score not more than the loser's is refused beside the winner's score
      Given "<winner>" is typed as the "Winner's score"
      And "<loser>" is typed as the "Loser's score"
      When "Save" is pressed
      Then "Winner's score" is refused with "Game.WinnerNotAhead"
      And the modal dialog says the words for "Game.WinnerNotAhead"

      Examples:
        | winner | loser |
        | 10     | 26    |
        | 17     | 17    |

    Scenario: A loser's score marked is refused beside the loser's score
      Given "17w" is typed as the "Loser's score"
      When "Save" is pressed
      Then "Loser's score" is refused with "Game.LoserMarked"
      And the modal dialog says the words for "Game.LoserMarked"

    Scenario: Scores that would draw a game won are refused above the fields
      Given the competition is to allow drawn results
      And "organiser@example.com" has added the block "Block B" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block B" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block B" of "Spring Open"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block B" of "Spring Open"
      And the scores of "Block B" in "Spring Open" are open
      And "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      And "17" is typed as the "Winner's score"
      And "17" is typed as the "Loser's score"
      When "Save" is pressed
      Then the score dialog says "Game.ResultChanged" above the fields
      And the modal dialog says the words for "Game.ResultChanged"

    Scenario: A refused correction keeps the score it had
      Given "w" is typed as the "Loser's score"
      When "Save" is pressed
      Then "Block A" of "Spring Open" has the score of "Sam Someone" beating "Alex Another" 26 to 17

    Scenario: A refused correction leaves the dialog open
      Given "w" is typed as the "Loser's score"
      When "Save" is pressed
      Then the score dialog is open

    Scenario: A refused correction keeps what was typed
      Given "w" is typed as the "Loser's score"
      When "Save" is pressed
      Then "Loser's score" says "w"

  Rule: Every word the dialog says is in the reader's language

    The test locale shows it (`language.feature`). The players' names are
    what the manager typed, and nobody's language, and a score is a number.

    Scenario: The dialog is in the reader's language
      Given a browser that asks for "en-XA"
      And the scores of "Block A" in "Spring Open" are open
      When the way to add a score is pressed
      Then every word in the score dialog but the players' names is in the test locale

    Scenario: A refused dialog is in the reader's language
      Given a browser that asks for "en-XA"
      And the scores of "Block A" in "Spring Open" are open
      And the way to add a score is pressed
      When the score dialog is sent as it is
      Then the score dialog says what it refused

    Scenario: What a refused dialog says is in the reader's language
      Given a browser that asks for "en-XA"
      And the scores of "Block A" in "Spring Open" are open
      And the way to add a score is pressed
      When the score dialog is sent as it is
      Then every word in the score dialog but the players' names is in the test locale

    Scenario: What the dialog says once a game is added is in the reader's language
      Given a browser that asks for "en-XA"
      And the scores of "Block A" in "Spring Open" are open
      And the way to add a score is pressed
      And "Sam Someone" is chosen as the winner in the score dialog
      And "26" is typed as the winner's score in the score dialog
      And "Alex Another" is chosen as the loser in the score dialog
      And "17" is typed as the loser's score in the score dialog
      When the score dialog is sent as it is
      Then every word in the score dialog but the players' names is in the test locale

    Scenario: The dialog to correct a score is in the reader's language
      Given a browser that asks for "en-XA"
      And "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the scores of "Block A" in "Spring Open" are open
      When the way to correct the score of "Sam Someone" beating "Alex Another" is pressed
      Then every word in the score dialog but the players' names is in the test locale

  Rule: The dialog is laid out for a phone first

    Scenario: The dialog is no wider than the window
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then the score dialog is no wider than the window

    Scenario Outline: Each field can be pressed with a thumb
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then "<field>" is at least 44 pixels tall

      Examples:
        | field          |
        | Winner         |
        | Winner's score |
        | Loser          |
        | Loser's score  |

    Scenario Outline: Each button can be pressed with a thumb
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then the button "<button>" is at least 44 pixels tall

      Examples:
        | button   |
        | Add Game |
        | Cancel   |

    Scenario: A long name does not push the score off the window
      Given "organiser@example.com" has added the player "Maximilian Alexander Fitzwilliam-Worthington" to "Spring Open"
      And "organiser@example.com" has entered the player "Maximilian Alexander Fitzwilliam-Worthington" in "Block A" of "Spring Open"
      And the scores of "Block A" in "Spring Open" are open
      And "Add Score" is pressed
      When "Maximilian Alexander Fitzwilliam-Worthington" is chosen as the "Winner"
      Then the score dialog is no wider than the window

  Rule: A help icon leads to the help for entering or correcting a score

    The help icon is in the dialog's title bar (`players.feature`), and opens
    the section of the help for what the dialog does in another tab.

    Scenario: The dialog to add a score leads to the section on entering a score
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then the help icon leads to "/help/tournament-managers/standard-tournament/scores#entering-a-score"

    Scenario: The dialog to correct a score leads to the section on correcting a score
      Given "Sam Someone" has beaten "Alex Another" 26 to 17 in "Block A" of "Spring Open"
      And the scores of "Block A" in "Spring Open" are open
      When "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      Then the help icon leads to "/help/tournament-managers/standard-tournament/scores#correcting-a-score"

  Rule: A game in an Advantage competition asks for hoops and targets

    The two players of an Advantage game have different targets, so the dialog
    asks, in place of each score, the hoops that side made and its target, and
    the site works out the scoring fractions and keeps the game as them
    (`add_game.feature`). The scorer is never asked for a percentage.

    Each side is a row of three fields on one line: the player, then "Hoops",
    then "Target", so the winner's row is "Winner", "Hoops" and "Target" and
    the loser's is "Loser", "Hoops" and "Target", as the result is said aloud.
    Both rows have the same two labels, so each row is a group named by its
    player's label, and a field is found by whose it is: the winner's "Hoops".
    The three fit on one line across a phone, each as tall as a thumb needs.
    Hoops and targets are whole numbers, followed by a "w" where the side is the
    winner on equal scoring fractions, which is typed on a phone's keyboard of
    letters and not a keypad of numbers.

    A "w" typed after the winner's hoops or after the winner's target declares
    that side the winner, as "6w" does for a score (`score.feature`), and can
    only be used where the two scoring fractions are equal (`add_game.feature`).
    It is typed in either field, whichever the scorer is in when they think of
    it. Where the winner is ahead it is refused beside the field it was typed in
    (`Game.WinnerMarkedNotLevel`), and so is a "w" after the loser's
    (`Game.LoserMarked`), as a loser's score marked is in any other competition.

    What is refused is said beside the field it is about, by the refusal's code:
    hoops that are not a whole number, below nothing or above the target
    beside the hoops (`ScoringFraction.HoopsNotWhole`,
    `ScoringFraction.HoopsNegative`, `ScoringFraction.HoopsAboveTarget`), a
    target that is not a whole number or is nothing beside the target
    (`ScoringFraction.TargetNotWhole`, `ScoringFraction.TargetTooSmall`), a part
    not typed beside it (`Game.WinnerHoopsMissing` and the rest), and a winner
    whose fraction is not higher than the loser's, or equal to it where the
    tournament does not allow drawn games, beside the winner's hoops
    (`Game.WinnerNotAhead`).

    Opened on a game to correct, the dialog begins on the hoops and targets it
    was entered as. A competition that is not Advantage is asked as it always
    was, for a score for each side.

    Background:
      Given the tournament "Spring Open" is for the sport "gc"
      And the competition is to be played as Advantage
      And "organiser@example.com" has added the block "Block G" to "Spring Open"
      And "organiser@example.com" has entered the player "Sam Someone" in "Block G" of "Spring Open"
      And "organiser@example.com" has entered the player "Alex Another" in "Block G" of "Spring Open"

    Scenario Outline: The dialog asks for each side's hoops and target
      Given the scores of "Block G" in "Spring Open" are open
      When "Add Score" is pressed
      Then the score dialog asks for the <side>'s "<field>"

      Examples:
        | side   | field  |
        | winner | Hoops  |
        | winner | Target |
        | loser  | Hoops  |
        | loser  | Target |

    Scenario Outline: The dialog does not ask for a score
      Given the scores of "Block G" in "Spring Open" are open
      When "Add Score" is pressed
      Then the score dialog does not ask for "<field>"

      Examples:
        | field          |
        | Winner's score |
        | Loser's score  |

    Scenario: The dialog reads as the result is said aloud
      Given the scores of "Block G" in "Spring Open" are open
      When "Add Score" is pressed
      Then the fields of the score dialog are, in order, "Winner", "Hoops", "Target", "Loser", "Hoops" and "Target"

    Scenario Outline: A side's player, hoops and target are on one line
      Given the scores of "Block G" in "Spring Open" are open
      When "Add Score" is pressed
      Then the <side>'s player, hoops and target are on one line

      Examples:
        | side   |
        | winner |
        | loser  |

    Scenario Outline: Each side's hoops and target can be pressed with a thumb
      Given the scores of "Block G" in "Spring Open" are open
      When "Add Score" is pressed
      Then the <side>'s "<field>" is at least 44 pixels tall

      Examples:
        | side   | field  |
        | winner | Hoops  |
        | winner | Target |
        | loser  | Hoops  |
        | loser  | Target |

    Scenario: The dialog is no wider than the window
      Given the scores of "Block G" in "Spring Open" are open
      When "Add Score" is pressed
      Then the score dialog is no wider than the window

    Scenario: A game is added from hoops and targets
      Given the scores of "Block G" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "5" is typed as the winner's "Hoops"
      And "6" is typed as the winner's "Target"
      And "Alex Another" is chosen as the "Loser"
      And "5" is typed as the loser's "Hoops"
      And "8" is typed as the loser's "Target"
      When "Add Game" is pressed
      Then "Block G" of "Spring Open" has the score of "Sam Someone" beating "Alex Another" kept as "83% (5/6)" to "63% (5/8)"

    Scenario: The game is listed on the Scores tab beneath as the fractions it makes
      Given the scores of "Block G" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "5" is typed as the winner's "Hoops"
      And "6" is typed as the winner's "Target"
      And "Alex Another" is chosen as the "Loser"
      And "5" is typed as the loser's "Hoops"
      And "8" is typed as the loser's "Target"
      When "Add Game" is pressed
      Then the first score listed shows "83% (5/6)" as its winner's score
      And the first score listed shows "63% (5/8)" as its loser's score

    Scenario Outline: What is refused is said beside the field it is about
      Given the scores of "Block G" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "<winner hoops>" is typed as the winner's "Hoops"
      And "<winner target>" is typed as the winner's "Target"
      And "Alex Another" is chosen as the "Loser"
      And "3" is typed as the loser's "Hoops"
      And "6" is typed as the loser's "Target"
      When "Add Game" is pressed
      Then the winner's "<field>" is refused with "<code>"
      And the modal dialog says the words for "<code>"

      Examples:
        | winner hoops | winner target | field  | code                             |
        | 7            | 6             | Hoops  | ScoringFraction.HoopsAboveTarget |
        | 2.5          | 6             | Hoops  | ScoringFraction.HoopsNotWhole    |
        | -1           | 6             | Hoops  | ScoringFraction.HoopsNegative    |
        | 3            | 0             | Target | ScoringFraction.TargetTooSmall   |
        | 3            | 6.5           | Target | ScoringFraction.TargetNotWhole   |
        | 3            | 6             | Hoops  | Game.WinnerNotAhead              |

    Scenario: The loser's hoops refused are said beside the loser's hoops
      Given the scores of "Block G" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "5" is typed as the winner's "Hoops"
      And "6" is typed as the winner's "Target"
      And "Alex Another" is chosen as the "Loser"
      And "7" is typed as the loser's "Hoops"
      And "6" is typed as the loser's "Target"
      When "Add Game" is pressed
      Then the loser's "Hoops" is refused with "ScoringFraction.HoopsAboveTarget"

    Scenario: A walkover typed in an Advantage game is refused as any hoops not a whole number are
      Given the scores of "Block G" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "5w/o" is typed as the winner's "Hoops"
      And "6" is typed as the winner's "Target"
      And "Alex Another" is chosen as the "Loser"
      And "3" is typed as the loser's "Hoops"
      And "6" is typed as the loser's "Target"
      When "Add Game" is pressed
      Then the winner's "Hoops" is refused with "ScoringFraction.HoopsNotWhole"
      And the walkover question is not open

    Scenario Outline: A part left empty is refused beside it
      Given the scores of "Block G" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "5" is typed as the winner's "Hoops"
      And "6" is typed as the winner's "Target"
      And "Alex Another" is chosen as the "Loser"
      And "5" is typed as the loser's "Hoops"
      And "8" is typed as the loser's "Target"
      And the <side>'s "<field>" is emptied
      When "Add Game" is pressed
      Then the <side>'s "<field>" is refused with "<code>"

      Examples:
        | side   | field  | code                     |
        | winner | Hoops  | Game.WinnerHoopsMissing  |
        | winner | Target | Game.WinnerTargetMissing |
        | loser  | Hoops  | Game.LoserHoopsMissing   |
        | loser  | Target | Game.LoserTargetMissing  |

    Scenario: A refused game is not kept
      Given the scores of "Block G" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "7" is typed as the winner's "Hoops"
      And "6" is typed as the winner's "Target"
      And "Alex Another" is chosen as the "Loser"
      And "3" is typed as the loser's "Hoops"
      And "6" is typed as the loser's "Target"
      When "Add Game" is pressed
      Then "Block G" of "Spring Open" has no scores

    Scenario: A score's Edit begins on the hoops and targets it was entered as
      Given "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in "Block G" of "Spring Open"
      And the scores of "Block G" in "Spring Open" are open
      When "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      Then the winner's "Hoops" says "5"
      And the winner's "Target" says "6"
      And the loser's "Hoops" says "5"
      And the loser's "Target" says "8"

    Scenario: A score is corrected from hoops and targets
      Given "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in "Block G" of "Spring Open"
      And the scores of "Block G" in "Spring Open" are open
      And "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      And "6" is typed as the winner's "Hoops"
      When "Save" is pressed
      Then "Block G" of "Spring Open" has the score of "Sam Someone" beating "Alex Another" kept as "100% (6/6)" to "63% (5/8)"

    Scenario: A correction refused is said beside the field it is about
      Given "Sam Someone" has beaten "Alex Another" 5 of 6 to 5 of 8 in "Block G" of "Spring Open"
      And the scores of "Block G" in "Spring Open" are open
      And "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      And "7" is typed as the winner's "Hoops"
      When "Save" is pressed
      Then the winner's "Hoops" is refused with "ScoringFraction.HoopsAboveTarget"

    Scenario Outline: A competition that is not Advantage is asked for a score for each side
      Given the scores of "Block A" in "Spring Open" are open
      When "Add Score" is pressed
      Then the score dialog asks for "<field>"

      Examples:
        | field          |
        | Winner's score |
        | Loser's score  |

    Scenario: The dialog is in the reader's language
      Given a browser that asks for "en-XA"
      And the scores of "Block G" in "Spring Open" are open
      When the way to add a score is pressed
      Then every word in the score dialog but the players' names is in the test locale

    Scenario Outline: A game on equal fractions is added as the winner's where a w is typed
      Given the scores of "Block G" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "<winner hoops>" is typed as the winner's "Hoops"
      And "<winner target>" is typed as the winner's "Target"
      And "Alex Another" is chosen as the "Loser"
      And "4" is typed as the loser's "Hoops"
      And "8" is typed as the loser's "Target"
      When "Add Game" is pressed
      Then "Block G" of "Spring Open" has the score of "Sam Someone" beating "Alex Another" kept as "50% (3/6) w" to "50% (4/8)"

      Examples:
        | winner hoops | winner target |
        | 3w           | 6             |
        | 3            | 6w            |

    Scenario: A game on equal fractions with no w is refused beside the winner's hoops
      Given the scores of "Block G" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "3" is typed as the winner's "Hoops"
      And "6" is typed as the winner's "Target"
      And "Alex Another" is chosen as the "Loser"
      And "4" is typed as the loser's "Hoops"
      And "8" is typed as the loser's "Target"
      When "Add Game" is pressed
      Then the winner's "Hoops" is refused with "Game.WinnerNotAhead"

    Scenario Outline: A w where the winner is ahead is refused beside the field it was typed in
      Given the scores of "Block G" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "<winner hoops>" is typed as the winner's "Hoops"
      And "<winner target>" is typed as the winner's "Target"
      And "Alex Another" is chosen as the "Loser"
      And "5" is typed as the loser's "Hoops"
      And "8" is typed as the loser's "Target"
      When "Add Game" is pressed
      Then the winner's "<field>" is refused with "Game.WinnerMarkedNotLevel"
      And the modal dialog says the words for "Game.WinnerMarkedNotLevel"

      Examples:
        | winner hoops | winner target | field  |
        | 5w           | 6             | Hoops  |
        | 5            | 6w            | Target |

    Scenario Outline: A w after the loser's hoops or target is refused beside the field it was typed in
      Given the scores of "Block G" in "Spring Open" are open
      And "Add Score" is pressed
      And "Sam Someone" is chosen as the "Winner"
      And "5" is typed as the winner's "Hoops"
      And "6" is typed as the winner's "Target"
      And "Alex Another" is chosen as the "Loser"
      And "<loser hoops>" is typed as the loser's "Hoops"
      And "<loser target>" is typed as the loser's "Target"
      When "Add Game" is pressed
      Then the loser's "<field>" is refused with "Game.LoserMarked"

      Examples:
        | loser hoops | loser target | field  |
        | 4w          | 8            | Hoops  |
        | 4           | 8w           | Target |

    Scenario: A game whose winner was declared begins with its w to correct
      Given "Sam Someone" has beaten "Alex Another" 3w of 6 to 4 of 8 in "Block G" of "Spring Open"
      And the scores of "Block G" in "Spring Open" are open
      When "Edit" is pressed on the score of "Sam Someone" beating "Alex Another"
      Then the winner's "Hoops" says "3w"
      And the winner's "Target" says "6"

    Scenario: A game is listed with its w
      Given "Sam Someone" has beaten "Alex Another" 3w of 6 to 4 of 8 in "Block G" of "Spring Open"
      When the scores of "Block G" in "Spring Open" are open
      Then the first score listed shows "50% (3/6) w" as its winner's score
