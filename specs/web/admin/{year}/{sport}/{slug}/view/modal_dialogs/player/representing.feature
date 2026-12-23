@browser @postgres
Feature: What a player represents, and the flag they fly

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `adding_and_changing.feature`, beside it.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, with the password "correct horse battery staple"
    And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: The flags are named in the reader's language, in the order the countries are offered in

    The groups and their order are `country_order.feature`'s, as they are for
    the countries a tournament is played in. A line is drawn between the groups.

    Scenario: No flag is the first choice
      Given the page of "Spring Open" is open
      When "Add Player" is pressed
      Then the first flag offered is none

    Scenario: A flag is offered by the name of the place it is the flag of
      Given the page of "Spring Open" is open
      When "Add Player" is pressed
      Then the flag "New Zealand" is offered

    Scenario: The flags most played in are offered first
      Given the page of "Spring Open" is open
      When "Add Player" is pressed
      Then the flag "New Zealand" is offered before the flag "Austria"

    Scenario: The flags of the other countries played in since 2025 come before the rest
      Given the page of "Spring Open" is open
      When "Add Player" is pressed
      Then the flag "Germany" is offered before the flag "Argentina"

    Scenario: The flags of a group are in order of their names
      Given the page of "Spring Open" is open
      When "Add Player" is pressed
      Then the flag "Austria" is offered before the flag "Germany"

    Scenario: A line is drawn between the groups of flags
      Given the page of "Spring Open" is open
      When "Add Player" is pressed
      Then the list of flags has 2 lines drawn in it

    Scenario: A line is drawn after the United States
      Given the page of "Spring Open" is open
      When "Add Player" is pressed
      Then a line is drawn in the list of flags after "United States"

    Scenario: A line is drawn after Wales
      Given the page of "Spring Open" is open
      When "Add Player" is pressed
      Then a line is drawn in the list of flags after "Wales"

    Scenario: The flags are in order of their names in the reader's language
      Given a browser that asks for "es"
      And the page of "Spring Open" is open
      When "Añadir jugador" is pressed
      Then the flag "Alemania" is offered before the flag "Argentina"

  Rule: What the player represents offers what players have been added representing as it is typed

    Whatever the sport: what players represent is not the world rankings'
    to know, so unlike the name it is offered in every tournament, from every
    tournament (`representing_matching.feature`). Choosing one fills the field
    as typing it would.

    Scenario: Typing the start of a word in what the player represents offers it
      Given a player of "Autumn Open" represents "Canterbury Croquet Club"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      When "Cant" is typed as the "Representing"
      Then "Representing" offers "Canterbury Croquet Club"

    Scenario: A tournament of another sport is offered it too
      Given the tournament "Spring Open" is for the sport "rc"
      And a player of "Autumn Open" represents "Canterbury Croquet Club"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      When "Cant" is typed as the "Representing"
      Then "Representing" offers "Canterbury Croquet Club"

    Scenario: A player being changed is offered it
      Given a player of "Autumn Open" represents "Canterbury Croquet Club"
      And "organiser@example.com" has added the player "Sam Someone" to "Spring Open"
      And the page of "Spring Open" is open
      And the name of the player "Sam Someone" is pressed
      When "Cant" is typed as the "Representing"
      Then "Representing" offers "Canterbury Croquet Club"

    Scenario: Nothing is offered that the typing does not begin
      Given a player of "Autumn Open" represents "Canterbury Croquet Club"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      When "Auck" is typed as the "Representing"
      Then "Representing" does not offer "Canterbury Croquet Club"

  Rule: What the player represents shows the rest of what has been offered, and the tab key accepts it

    The first of what is offered that begins with what has been typed, in any
    case, is shown after the typing in a lighter colour, as the rest of it. The
    tab key makes it what is typed, as the offer is spelled. A name that only
    has a word beginning with the typing is offered but not shown, since
    typing more would not make it.

    Scenario: The rest of what is offered is shown after what is typed
      Given a player of "Autumn Open" represents "Canterbury Croquet Club"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      When "Canterbury Cr" is typed as the "Representing"
      Then "Representing" is completed with "oquet Club"

    Scenario: The rest is shown whatever the case of what is typed
      Given a player of "Autumn Open" represents "Canterbury Croquet Club"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      When "canterbury cr" is typed as the "Representing"
      Then "Representing" is completed with "oquet Club"

    Scenario: The tab key makes the rest what is typed
      Given a player of "Autumn Open" represents "Canterbury Croquet Club"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      And "Canterbury Cr" is typed as the "Representing"
      And "Representing" is completed with "oquet Club"
      When the tab key is pressed in "Representing"
      Then "Representing" says "Canterbury Croquet Club"

    Scenario: What is accepted is spelled as it was offered
      Given a player of "Autumn Open" represents "Canterbury Croquet Club"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      And "canterbury cr" is typed as the "Representing"
      And "Representing" is completed with "oquet Club"
      When the tab key is pressed in "Representing"
      Then "Representing" says "Canterbury Croquet Club"

    Scenario: Nothing is left to show once it is accepted
      Given a player of "Autumn Open" represents "Canterbury Croquet Club"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      And "Canterbury Cr" is typed as the "Representing"
      And "Representing" is completed with "oquet Club"
      When the tab key is pressed in "Representing"
      Then "Representing" is completed with nothing

    Scenario: A word that only begins with what is typed is not shown
      Given a player of "Autumn Open" represents "Canterbury Croquet Club"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      When "Croq" is typed as the "Representing"
      Then "Representing" offers "Canterbury Croquet Club"
      And "Representing" is completed with nothing

    Scenario: The tab key leaves what is typed as it is where nothing is shown
      Given a player of "Autumn Open" represents "Canterbury Croquet Club"
      And the page of "Spring Open" is open
      And "Add Player" is pressed
      And "Croq" is typed as the "Representing"
      When the tab key is pressed in "Representing"
      Then "Representing" says "Croq"
