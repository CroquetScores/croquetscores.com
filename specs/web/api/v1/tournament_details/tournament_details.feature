@postgres
Feature: A tournament's details are changed through the API

  An app changes what a tournament is, its name above all, by sending
  `PATCH /api/v1/tournaments/{id}` what is to change, with the tournament
  named by the part of its id after "tournament/". It sends the same fields
  creating a tournament takes (`create_tournament.feature`), only those it
  means to change, and whatever it leaves out stays as it was, so that an app
  need not know everything the tournament is to rename it. What it sends
  must name at least one of those fields, so that a change whose every field
  was misspelt is refused rather than answered as if it were made. It is
  answered `200` with the tournament's id and where the site shows it now.

  A tournament keeps its address when it is renamed. A tournament's address
  is made from its name when it is created, so an app that wants a given
  address creates the tournament with a name that makes it and then renames
  it: the Inter-Counties are created as "Inter County Championship" and
  renamed "AC Inter County Championship 2027" (#1645). A change of the year
  it starts or of its sport moves it, as it does on the website's own Edit
  page, and the answer says where to.

  The account that asks, by session or by key (`writer.feature`), must be
  allowed to change the tournament; what the tournament refuses, and what
  breaks a rule, is answered with its code, as the API answers any refusal
  (`errors.feature`), and nothing is kept.

  No browser is needed: these scenarios send plain requests.

  Background:
    Given a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, called "Ollie Organiser"
    And "stranger@example.com" has an account, confirmed, called "Sam Stranger"
    And "organiser@example.com" has created the tournament "Spring Open"

  Rule: A tournament is renamed by its manager, and keeps its address

    Scenario: A manager renames their tournament
      Given the caller is signed in as "organiser@example.com"
      When the tournament "Spring Open" is renamed "Spring Championship"
      Then the API answers 200

    Scenario: A renamed tournament is found where it was
      Given the caller is signed in as "organiser@example.com"
      When the tournament "Spring Open" is renamed "Spring Championship"
      Then the API says the tournament is found at "2026/ac/spring-open"

    Scenario: A renamed tournament is read with its new name
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the tournament "Spring Open" is renamed "Spring Championship"
      When the tournament "Spring Open" is read with that key
      Then the tournament read says its name is "Spring Championship"

    Scenario: A key renames the tournament for its account
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      When the tournament "Spring Open" is renamed "Spring Championship"
      Then the API answers 200

  Rule: What is not sent stays as it was

    Each scenario sees the new name as well, so that a change refused whole,
    which would leave everything as it was, is not taken for one that kept
    what it was not sent.

    Scenario: A renamed tournament keeps its country
      Given the caller is signed in as "organiser@example.com"
      And the tournament "Spring Open" is renamed "Spring Championship"
      When the form to change the tournament at "2026/ac/spring-open" is asked for
      Then the website says the name is "Spring Championship"
      And the website says the country is "au"

    Scenario: A renamed tournament keeps the day it starts
      Given the caller is signed in as "organiser@example.com"
      And the tournament "Spring Open" is renamed "Spring Championship"
      When the form to change the tournament at "2026/ac/spring-open" is asked for
      Then the website says the name is "Spring Championship"
      And the website says the starting day is "2026-10-03"

    Scenario: A renamed tournament keeps the day it finishes
      Given the caller is signed in as "organiser@example.com"
      And the tournament "Spring Open" is renamed "Spring Championship"
      When the form to change the tournament at "2026/ac/spring-open" is asked for
      Then the website says the name is "Spring Championship"
      And the website says the finishing day is "2026-10-05"

    Scenario: A renamed tournament keeps its region
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the tournament "Spring Open" is renamed "Spring Championship"
      When the tournament "Spring Open" is read with that key
      Then the tournament read says its name is "Spring Championship"
      And the tournament read says its region is "vic"

  Rule: A region goes with its country

    A region is one of its country's, so a tournament moved to another
    country is in none of that country's regions unless one is sent with it.

    Scenario: A tournament moved to another country is moved
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the tournament "Spring Open" is moved to the country "nz"
      When the tournament "Spring Open" is read with that key
      Then the tournament read says its country is "nz"

    Scenario: A tournament moved to another country with one of its regions is in that region
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the tournament "Spring Open" is moved to the country "nz" and the region "auc"
      When the tournament "Spring Open" is read with that key
      Then the tournament read says its region is "auc"

  Rule: A change of sport moves the tournament, and the answer says where

    Scenario: A tournament moved to another sport is found at an address of that sport
      Given the caller is signed in as "organiser@example.com"
      When the tournament "Spring Open" is moved to the sport "gc"
      Then the API says the tournament is found at "2026/gc/spring-open"

  Rule: Only whoever may change the tournament changes it

    Scenario: A reader who is not signed in may not rename it
      When the tournament "Spring Open" is renamed "Spring Championship"
      Then the API answers 401
      And the API's code is "ApiKey.Missing"

    Scenario: A key made only to read may not rename it
      Given "organiser@example.com" has made a key that may only read
      And the caller sends that key
      When the tournament "Spring Open" is renamed "Spring Championship"
      Then the API answers 403
      And the API's code is "ApiKey.ReadOnly"

    Scenario: A reader who has no part in it may not rename it
      Given the caller is signed in as "stranger@example.com"
      When the tournament "Spring Open" is renamed "Spring Championship"
      Then the API answers 422
      And the API's code is "Tournament.NotAManager"

    Scenario: An archived tournament may not be renamed
      Given "organiser@example.com" has archived the tournament "Spring Open"
      And the caller is signed in as "organiser@example.com"
      When the tournament "Spring Open" is renamed "Spring Championship"
      Then the API's code is "Tournament.Archived"

    Scenario: An id that is no tournament's is refused
      Given the caller is signed in as "organiser@example.com"
      When a tournament with a malformed id is renamed "Spring Championship"
      Then the API answers 422
      And the API's code is "Id.Malformed"

  Rule: What breaks a rule is refused with the field at fault, and nothing is kept

    Scenario: A tournament may not be given no name
      Given the caller is signed in as "organiser@example.com"
      When the tournament "Spring Open" is renamed ""
      Then the API answers 422
      And the API says the field at fault is "name"

    Scenario: A change that names nothing a tournament has is refused
      Given the caller is signed in as "organiser@example.com"
      When the tournament "Spring Open" is sent a change to its "title"
      Then the API answers 422
      And the API's code is "UpdateTournament.NothingSent"

    Scenario: A refused name is not kept
      Given "organiser@example.com" has made a key that may read and write
      And the caller sends that key
      And the tournament "Spring Open" is renamed ""
      When the tournament "Spring Open" is read with that key
      Then the tournament read says its name is "Spring Open"
