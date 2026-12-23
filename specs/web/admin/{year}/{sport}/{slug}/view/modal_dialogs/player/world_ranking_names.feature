@browser @postgres
Feature: A player's world ranking name is asked for, offered as it is typed and checked

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `adding_and_changing.feature`, beside it.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, with the password "correct horse battery staple"
    And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: Only a tournament of association or golf croquet asks for a world ranking name

    Scenario Outline: A tournament of association or golf croquet asks for a world ranking name
      Given the tournament "Spring Open" is for the sport "<sport>"
      And the page of "Spring Open" is open
      When "Add Player" is pressed
      Then the player dialog asks for "World Ranking Player Name"

      Examples:
        | sport |
        | ac    |
        | gc    |

    Scenario Outline: A tournament of another sport asks for none
      Given the tournament "Spring Open" is for the sport "<sport>"
      And the page of "Spring Open" is open
      When "Add Player" is pressed
      Then the player dialog does not ask for "World Ranking Player Name"

      Examples:
        | sport |
        | rc    |

    Scenario: A tournament of American 6 Wicket asks for none
      Given the tournament "Spring Open" is for the sport "a6w"
      And the page of "Spring Open" is open
      When "Add Player" is pressed
      Then the player dialog does not ask for "World Ranking Player Name"

    Scenario: A player added in American 6 Wicket has their name as their world ranking name
      Given the tournament "Spring Open" is for the sport "a6w"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      And "Sam Someone" is typed as the "Name"
      When "Add" is pressed
      Then the player "Sam Someone" of "Spring Open" has the world ranking name "Sam Someone"

    Scenario: A player renamed in American 6 Wicket has their new name as their world ranking name
      Given the tournament "Spring Open" is for the sport "a6w"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And the page of "Spring Open" is open
      And the name of the player "Sam Someone" is pressed
      And "Samantha Someone" is typed as the "Name"
      When "Save" is pressed
      Then the player "Samantha Someone" of "Spring Open" has the world ranking name "Samantha Someone"

    Scenario: A player added in a tournament of another sport has their name as their world ranking name
      Given the tournament "Spring Open" is for the sport "rc"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      And "Sam Someone" is typed as the "Name"
      When "Add" is pressed
      Then the player "Sam Someone" of "Spring Open" has the world ranking name "Sam Someone"

  Rule: While a player is added, their world ranking name follows their name until it is typed in

    Scenario: The world ranking name begins empty
      Given the page of "Spring Open" is open
      When "Add Player" is pressed
      Then "World Ranking Player Name" is empty

    Scenario: The world ranking name follows the name as it is typed
      Given the page of "Spring Open" is open
      And "Add Player" is pressed
      When "Sam Someone" is typed as the "Name"
      Then "World Ranking Player Name" says "Sam Someone"

    Scenario: A world ranking name typed in no longer follows the name
      Given the page of "Spring Open" is open
      And "Add Player" is pressed
      And "Sam Someone" is typed as the "Name"
      And "Samuel Someone" is typed as the "World Ranking Player Name"
      When "Sam Someones" is typed as the "Name"
      Then "World Ranking Player Name" says "Samuel Someone"

    Scenario: A world ranking name emptied follows the name again
      Given the page of "Spring Open" is open
      And "Add Player" is pressed
      And "Sam Someone" is typed as the "Name"
      And "" is typed as the "World Ranking Player Name"
      When "Samantha Someone" is typed as the "Name"
      Then "World Ranking Player Name" says "Samantha Someone"

    Scenario: The player added has the world ranking name typed
      Given the page of "Spring Open" is open
      And "Add Player" is pressed
      And "Sam Someone" is typed as the "Name"
      And "Samuel Someone" is typed as the "World Ranking Player Name"
      When "Add" is pressed
      Then the player "Sam Someone" of "Spring Open" has the world ranking name "Samuel Someone"

    Scenario: The player added with the world ranking name left to follow has their name
      Given the page of "Spring Open" is open
      And "Add Player" is pressed
      And "Sam Someone" is typed as the "Name"
      When "Add" is pressed
      Then the player "Sam Someone" of "Spring Open" has the world ranking name "Sam Someone"

    Scenario: Adding empties the world ranking name
      Given the page of "Spring Open" is open
      And "Add Player" is pressed
      And "Sam Someone" is typed as the "Name"
      And "Samuel Someone" is typed as the "World Ranking Player Name"
      When "Add" is pressed
      Then "World Ranking Player Name" is empty

    Scenario: The next player's world ranking name follows their name
      Given the page of "Spring Open" is open
      And "Add Player" is pressed
      And "Sam Someone" is typed as the "Name"
      And "Samuel Someone" is typed as the "World Ranking Player Name"
      And "Add" is pressed
      When "Alex Another" is typed as the "Name"
      Then "World Ranking Player Name" says "Alex Another"

  Rule: The name and the world ranking name offer the world ranking players as they are typed

    Scenario: Typing the start of a first name in the name offers the player
      Given the association croquet players include "Keith Aiton"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      When "Kei" is typed as the "Name"
      Then "Name" offers "Keith Aiton"

    Scenario: Typing the start of a surname in the name offers the player
      Given the association croquet players include "Keith Aiton"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      When "Ait" is typed as the "Name"
      Then "Name" offers "Keith Aiton"

    Scenario: Typing in the world ranking name offers the player
      Given the association croquet players include "Keith Aiton"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      When "Kei" is typed as the "World Ranking Player Name"
      Then "World Ranking Player Name" offers "Keith Aiton"

    Scenario: A player being changed is offered the world ranking players
      Given the association croquet players include "Keith Aiton"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And the page of "Spring Open" is open
      And the name of the player "Sam Someone" is pressed
      When "Kei" is typed as the "Name"
      Then "Name" offers "Keith Aiton"

    Scenario: A tournament of golf croquet offers golf croquet's players
      Given the tournament "Spring Open" is for the sport "gc"
      And the golf croquet players include "Bill Arliss"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      When "Bil" is typed as the "Name"
      Then "Name" offers "Bill Arliss"

    Scenario: A tournament of golf croquet does not offer association croquet's players
      Given the tournament "Spring Open" is for the sport "gc"
      And the association croquet players include "Keith Aiton"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      When "Kei" is typed as the "Name"
      Then "Name" does not offer "Keith Aiton"

  Rule: Each world ranking player is offered with their country, named in the reader's language

    The country is named, as a flag is, and not given as the site's code for
    it, since a manager tells two players apart by where they are from and not
    by a code. Choosing a player fills the field with their name alone: the
    country is for telling them apart, and is no part of a name.

    Scenario: A golf croquet player is offered with their country
      Given the tournament "Spring Open" is for the sport "gc"
      And the golf croquet players include "Bill Arliss" from "wales"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      When "Bil" is typed as the "Name"
      Then "Name" offers "Bill Arliss" from "Wales"

    Scenario: Two golf croquet players of one name are offered as two
      Given the tournament "Spring Open" is for the sport "gc"
      And the golf croquet players include "Bill Arliss" from "england"
      And the golf croquet players include "Bill Arliss" from "wales"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      When "Bil" is typed as the "Name"
      Then "Name" offers "Bill Arliss" from "England"
      And "Name" offers "Bill Arliss" from "Wales"

    Scenario: The world ranking name offers each player with their country
      Given the tournament "Spring Open" is for the sport "gc"
      And the golf croquet players include "Bill Arliss" from "wales"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      When "Bil" is typed as the "World Ranking Player Name"
      Then "World Ranking Player Name" offers "Bill Arliss" from "Wales"

    Scenario: An association croquet player with a country is offered with it
      Given the association croquet players include "Keith Aiton" from "england"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      When "Kei" is typed as the "Name"
      Then "Name" offers "Keith Aiton" from "England"

    Scenario: An association croquet player with no country yet is offered by their name alone
      Given the association croquet players include "Keith Aiton"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      When "Kei" is typed as the "Name"
      Then "Name" offers "Keith Aiton" with no country

    Scenario: The country is named in the reader's language
      Given a browser that asks for "es"
      And the tournament "Spring Open" is for the sport "gc"
      And the golf croquet players include "Bill Arliss" from "wales"
      And the page of "Spring Open" is open
      And the way to add a player is pressed
      When "Bil" is typed into the player's name
      Then the player's name offers "Bill Arliss" from "Gales"

    Scenario: Choosing a player fills the field with their name alone
      Given the tournament "Spring Open" is for the sport "gc"
      And the golf croquet players include "Bill Arliss" from "wales"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      And "Bil" is typed as the "Name"
      When "Bill Arliss" from "Wales" is chosen as the "Name"
      Then "Name" says "Bill Arliss"

  Rule: A world ranking name chosen from the offers is tied to the world ranking player chosen

    A name is not enough to say which world ranking player somebody is, since
    two golf croquet players may have one, and the rankings may rename a player
    later. So a world ranking name chosen from what the world ranking name
    offers is kept with the world ranking player it was chosen as, which stays
    theirs when the rankings rename them. Anything else is no world ranking
    player in particular: a world ranking name typed, even spelled as one, one
    chosen and then typed in, and one that follows the name, which nobody
    chose. A name chosen in the name is the player's name and nothing more.

    Scenario: A world ranking name chosen is tied to the player chosen
      Given the tournament "Spring Open" is for the sport "gc"
      And the golf croquet players include "Bill Arliss" from "england"
      And the golf croquet players include "Bill Arliss" from "wales"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      And "Bill Arliss" is typed as the "Name"
      And "Bil" is typed as the "World Ranking Player Name"
      And "Bill Arliss" from "Wales" is chosen as the "World Ranking Player Name"
      When "Add" is pressed
      Then the player "Bill Arliss" of "Spring Open" is tied to the world ranking player "Bill Arliss" from "wales"

    Scenario: Of two players of one name, the one chosen is the one tied
      Given the tournament "Spring Open" is for the sport "gc"
      And the golf croquet players include "Bill Arliss" from "england"
      And the golf croquet players include "Bill Arliss" from "wales"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      And "Bill Arliss" is typed as the "Name"
      And "Bil" is typed as the "World Ranking Player Name"
      And "Bill Arliss" from "England" is chosen as the "World Ranking Player Name"
      When "Add" is pressed
      Then the player "Bill Arliss" of "Spring Open" is tied to the world ranking player "Bill Arliss" from "england"

    Scenario: A name chosen in the name ties nothing
      Given the tournament "Spring Open" is for the sport "gc"
      And the golf croquet players include "Bill Arliss" from "wales"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      And "Bil" is typed as the "Name"
      And "Bill Arliss" from "Wales" is chosen as the "Name"
      When "Add" is pressed
      Then the player "Bill Arliss" of "Spring Open" is tied to no world ranking player

    Scenario: A world ranking name typed ties nothing, even spelled as a player's
      Given the association croquet players include "Keith Aiton"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      And "K. Aiton" is typed as the "Name"
      And "Keith Aiton" is typed as the "World Ranking Player Name"
      When "Add" is pressed
      Then the player "K. Aiton" of "Spring Open" is tied to no world ranking player

    Scenario: A world ranking name chosen and then typed in ties nothing
      Given the association croquet players include "Keith Aiton"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      And "K. Aiton" is typed as the "Name"
      And "Kei" is typed as the "World Ranking Player Name"
      And "Keith Aiton" with no country is chosen as the "World Ranking Player Name"
      And "Keith Aitken" is typed as the "World Ranking Player Name"
      When "Add" is pressed
      Then the player "K. Aiton" of "Spring Open" is tied to no world ranking player

    Scenario: A player whose name is corrected stays tied
      Given the association croquet players include "Samuel Someone"
      And the player is to have the world ranking name "Samuel Someone"
      And the player is to be tied to the world ranking player "Samuel Someone"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And the page of "Spring Open" is open
      And the name of the player "Sam Someone" is pressed
      And "Samantha Someone" is typed as the "Name"
      When "Save" is pressed
      Then the player "Samantha Someone" of "Spring Open" is tied to the world ranking player "Samuel Someone"

    Scenario: A player renamed as another player is tied to nobody
      Given the association croquet players include "Samuel Someone"
      And the player is to have the world ranking name "Samuel Someone"
      And the player is to be tied to the world ranking player "Samuel Someone"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And the page of "Spring Open" is open
      And the name of the player "Sam Someone" is pressed
      And "Alex Another" is typed as the "Name"
      When "Save" is pressed
      Then the player "Alex Another" of "Spring Open" is tied to no world ranking player

    Scenario: The tie comes back with the world ranking name the player was opened with
      Given the association croquet players include "Samuel Someone"
      And the player is to have the world ranking name "Samuel Someone"
      And the player is to be tied to the world ranking player "Samuel Someone"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And the page of "Spring Open" is open
      And the name of the player "Sam Someone" is pressed
      And "Alex Another" is typed as the "Name"
      And "Sam Someones" is typed as the "Name"
      When "Save" is pressed
      Then the player "Sam Someones" of "Spring Open" is tied to the world ranking player "Samuel Someone"

    Scenario: A world ranking officer's choice is tied as a manager's is
      Given the association croquet players include "Samuel Someone"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "ranker@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "ranker@example.com" has been given the role "AC World Ranking Officer"
      And the reader has signed in as "ranker@example.com" with the password "another horse battery staple"
      And the page of "Spring Open" is open
      And the name of the player "Sam Someone" is pressed
      And "Sam" is typed as the "World Ranking Player Name"
      And "Samuel Someone" with no country is chosen as the "World Ranking Player Name"
      When "Save" is pressed
      Then the player "Sam Someone" of "Spring Open" is tied to the world ranking player "Samuel Someone"

  Rule: Beside the world ranking name, a tick or a question mark says whether the world rankings know it

    Scenario: Nothing is marked before anything is typed
      Given the page of "Spring Open" is open
      When "Add Player" is pressed
      Then the world ranking name is not marked

    Scenario: A world ranking name the world rankings know is ticked
      Given the association croquet players include "Keith Aiton"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      When "Keith Aiton" is typed as the "Name"
      Then the world ranking name is ticked

    Scenario: A world ranking name the world rankings do not know is questioned
      Given the association croquet players include "Keith Aiton"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      When "Sam Someone" is typed as the "Name"
      Then the world ranking name is questioned

    Scenario: The world ranking name typed in is the one marked
      Given the association croquet players include "Keith Aiton"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      And "Keith Aiton" is typed as the "Name"
      When "K Aiton" is typed as the "World Ranking Player Name"
      Then the world ranking name is questioned

    Scenario: A world ranking name capitalised otherwise is questioned
      Given the association croquet players include "Keith Aiton"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      When "keith aiton" is typed as the "Name"
      Then the world ranking name is questioned

    Scenario: An empty world ranking name is marked for the name
      Given the association croquet players include "Keith Aiton"
      And the player is to have the world ranking name "K Aiton"
      And "organiser@example.com" has added the player "Keith Aiton" to "Spring Open"
      And the page of "Spring Open" is open
      And the name of the player "Keith Aiton" is pressed
      When "" is typed as the "World Ranking Player Name"
      Then the world ranking name is ticked

    Scenario: A player whose world ranking name the world rankings know is ticked when opened
      Given the association croquet players include "Keith Aiton"
      And the player is to have the world ranking name "Keith Aiton"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And the page of "Spring Open" is open
      When the name of the player "Sam Someone" is pressed
      Then the world ranking name is ticked

    Scenario: The question mark says why
      Given the page of "Spring Open" is open
      And "Add Player" is pressed
      When "Sam Someone" is typed as the "Name"
      Then the question mark says why on hovering over it

    Scenario: The question mark says why in the reader's language
      Given a browser that asks for "en-XA"
      And the page of "Spring Open" is open
      And the way to add a player is pressed
      When "Sam Someone" is typed into the player's name
      Then what the question mark says is in the test locale

    Scenario: A world ranking name the world rankings do not know is kept
      Given the page of "Spring Open" is open
      And "Add Player" is pressed
      And "Sam Someone" is typed as the "Name"
      When "Add" is pressed
      Then the player "Sam Someone" of "Spring Open" has the world ranking name "Sam Someone"

  Rule: A world ranking officer who does not manage the tournament changes the world ranking name alone

    A world ranking officer may change a player's world ranking name and
    nothing else (`change_world_ranking_name.feature`), so where it does not
    manage the tournament the dialog shows everything the player is, but only
    the world ranking name can be changed. Save keeps it.

    Scenario Outline: Everything but the world ranking name is shown and cannot be changed
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "ranker@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "ranker@example.com" has been given the role "AC World Ranking Officer"
      And the reader has signed in as "ranker@example.com" with the password "another horse battery staple"
      And the page of "Spring Open" is open
      When the name of the player "Sam Someone" is pressed
      Then "<field>" cannot be changed

      Examples:
        | field        |
        | Name         |
        | Representing |
        | Flag         |

    Scenario: The world ranking name can be changed
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "ranker@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "ranker@example.com" has been given the role "AC World Ranking Officer"
      And the reader has signed in as "ranker@example.com" with the password "another horse battery staple"
      And the page of "Spring Open" is open
      When the name of the player "Sam Someone" is pressed
      Then "World Ranking Player Name" can be changed

    Scenario: The world ranking name changed is kept
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "ranker@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "ranker@example.com" has been given the role "AC World Ranking Officer"
      And the reader has signed in as "ranker@example.com" with the password "another horse battery staple"
      And the page of "Spring Open" is open
      And the name of the player "Sam Someone" is pressed
      And "Samuel Someone" is typed as the "World Ranking Player Name"
      When "Save" is pressed
      Then the player "Sam Someone" of "Spring Open" has the world ranking name "Samuel Someone"

    Scenario: Saving closes the dialog
      Given "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And "ranker@example.com" has an account, confirmed, with the password "another horse battery staple"
      And "ranker@example.com" has been given the role "AC World Ranking Officer"
      And the reader has signed in as "ranker@example.com" with the password "another horse battery staple"
      And the page of "Spring Open" is open
      And the name of the player "Sam Someone" is pressed
      And "Samuel Someone" is typed as the "World Ranking Player Name"
      When "Save" is pressed
      Then no modal dialog is open
