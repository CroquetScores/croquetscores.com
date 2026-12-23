@browser @postgres
Feature: A game's score is corrected in the modal dialog

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `adding.feature`, beside it.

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
