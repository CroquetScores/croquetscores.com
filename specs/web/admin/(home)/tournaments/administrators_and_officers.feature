@browser @postgres
Feature: An administrator and a world ranking officer are listed more than the tournaments they manage

  One of the features this folder splits its rules among. Why they are as
  they are, and what they stand on, is said in `the_list.feature`, beside it.

  Background:
    Given a viewport 375 pixels wide
    And a browser that runs scripts
    And the reader's clock says "2026-09-26"
    And a site served as "croquetscores.com"
    And "organiser@example.com" has an account, confirmed, with the password "correct horse battery staple"
    And the reader has signed in as "organiser@example.com" with the password "correct horse battery staple"

  Rule: An administrator's list is of every tournament on the website

    Scenario: A tournament an administrator has no part in is listed
      Given "organiser@example.com" has been given the role "Administrator"
      And "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      When the admin is opened
      Then the tournament "Autumn Open" is listed

    Scenario: A tournament an administrator has no part in offers what a manager does
      Given "organiser@example.com" has been given the role "Administrator"
      And "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      When the admin is opened
      Then the tournament "Autumn Open" offers "Manage"

    Scenario: A tournament on another website is not listed for an administrator
      Given "organiser@example.com" has been given the role "Administrator"
      And "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open" on the website "gateballscores.com"
      When the admin is opened
      Then the tournament "Autumn Open" is not listed

    Scenario: A year an administrator has no tournament of their own in is offered
      Given "organiser@example.com" has been given the role "Administrator"
      And "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2024-10-03"
      When the admin is opened
      Then the year 2024 is offered

    Scenario: A year's address lists every tournament in it for an administrator
      Given "organiser@example.com" has been given the role "Administrator"
      And "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2024-10-03"
      When the admin for 2024 is opened
      Then the tournament "Autumn Open" is listed

    Scenario: An account the role was taken from is listed only its own tournaments
      Given "organiser@example.com" has been given the role "Administrator"
      And "organiser@example.com" has had the role "Administrator" taken away
      And "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      When the admin is opened
      Then the tournament "Autumn Open" is not listed

  Rule: An administrator is offered the tournament's events

    Events is beside the trash can, and goes to the page that lists everything
    that was kept of the tournament (`events.feature`). It is for an
    administrator alone, who is looking into how a tournament came to be as it
    is, so a manager of a tournament is not offered it, nor is a reader who
    only scores it.

    Scenario: An administrator is offered the events of a tournament they manage
      Given "organiser@example.com" has been given the role "Administrator"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the admin is opened
      Then the tournament "Spring Open" offers "Events"

    Scenario: An administrator is offered the events of a tournament they have no part in
      Given "organiser@example.com" has been given the role "Administrator"
      And "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      When the admin is opened
      Then the tournament "Autumn Open" offers "Events"

    Scenario: An administrator is offered the events of an archived tournament
      Given "organiser@example.com" has been given the role "Administrator"
      And "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has archived the tournament "Spring Open"
      When the admin is opened
      Then the tournament "Spring Open" offers "Events"

    Scenario: Events follows the tournament's name to its page
      Given "organiser@example.com" has been given the role "Administrator"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the admin is opened
      And "Events" is pressed for the tournament "Spring Open"
      Then the page is the events of "Spring Open"

    Scenario: A manager who is not an administrator is not offered the events
      Given "organiser@example.com" has created the tournament "Spring Open"
      When the admin is opened
      Then the tournament "Spring Open" does not offer "Events"

    Scenario: A scorer who is not an administrator is not offered the events
      Given "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And "other@example.com" has made "organiser@example.com" a scorer of "Autumn Open"
      When the admin is opened
      Then the tournament "Autumn Open" does not offer "Events"

    Scenario: An account the role was taken from is not offered the events
      Given "organiser@example.com" has been given the role "Administrator"
      And "organiser@example.com" has created the tournament "Spring Open"
      And "organiser@example.com" has had the role "Administrator" taken away
      When the admin is opened
      Then the tournament "Spring Open" does not offer "Events"

  Rule: A world ranking officer's list adds every tournament of a sport it looks after

    An account that holds the AC World Ranking Officer or the GC World Ranking
    Officer role may change the world ranking name of any player in a
    tournament of that role's sport (`change_world_ranking_name.feature`), and
    only association croquet and golf croquet have players known by name to
    the world rankings (`sport.feature`). So its list is of the tournaments it
    manages or scores, of any sport, offering what its part allows, and every
    tournament of the sport or sports it holds a role for on the website
    besides, each
    offering its players, which is what the officer is there for. A
    tournament of the other of the two is not in it, since the officers of one
    sport are not those of the other. Whether any of a tournament's
    competitions counts towards the world rankings is each competition's to
    say (`competition_rules.feature`), and the officer narrows the list by it
    (the rule below). The years are those any of them is in.

    Scenario: A tournament of a sport with world rankings is listed for a world ranking officer
      Given "organiser@example.com" has been given the role "AC World Ranking Officer"
      And "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" has a block that counts towards the world rankings
      When the admin is opened
      Then the tournament "Autumn Open" is listed

    Scenario: A tournament a world ranking officer has no part in offers its players
      Given "organiser@example.com" has been given the role "AC World Ranking Officer"
      And "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" has a block that counts towards the world rankings
      When the admin is opened
      Then the tournament "Autumn Open" offers "Players"

    Scenario: A tournament a world ranking officer has no part in offers nothing a manager is offered
      Given "organiser@example.com" has been given the role "AC World Ranking Officer"
      And "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" has a block that counts towards the world rankings
      When the admin is opened
      Then the tournament "Autumn Open" does not offer "Manage"

    Scenario: Players leads to the tournament in the admin
      Given "organiser@example.com" has been given the role "AC World Ranking Officer"
      And "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" has a block that counts towards the world rankings
      And the tournament "Autumn Open" starts on "2026-10-03"
      And the tournament "Autumn Open" is for the sport "ac"
      And the admin is open
      When "Players" is pressed for the tournament "Autumn Open"
      Then the address is "/admin/2026/ac/autumn-open"

    Scenario: A tournament a world ranking officer manages offers what a manager does
      Given "organiser@example.com" has been given the role "AC World Ranking Officer"
      And "organiser@example.com" has created the tournament "Spring Open"
      When the admin is opened
      Then the tournament "Spring Open" offers "Manage"

    Scenario: A Golf Croquet tournament is not listed for an AC world ranking officer
      Given "organiser@example.com" has been given the role "AC World Ranking Officer"
      And "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" is for the sport "gc"
      When the admin is opened
      Then the tournament "Autumn Open" is not listed

    Scenario: An Association Croquet tournament is not listed for a GC world ranking officer
      Given "organiser@example.com" has been given the role "GC World Ranking Officer"
      And "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" is for the sport "ac"
      When the admin is opened
      Then the tournament "Autumn Open" is not listed

    Scenario: A Golf Croquet tournament is listed for a GC world ranking officer
      Given "organiser@example.com" has been given the role "GC World Ranking Officer"
      And "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" has a block that counts towards the world rankings
      And the tournament "Autumn Open" is for the sport "gc"
      When the admin is opened
      Then the tournament "Autumn Open" is listed

    Scenario: Both sports' tournaments are listed for an officer of both
      Given "organiser@example.com" has been given the role "AC World Ranking Officer"
      And "organiser@example.com" has been given the role "GC World Ranking Officer"
      And "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" has a block that counts towards the world rankings
      And "other@example.com" has created the tournament "Winter Open"
      And the tournament "Winter Open" has a block that counts towards the world rankings
      And the tournament "Autumn Open" is for the sport "ac"
      And the tournament "Winter Open" is for the sport "gc"
      When the admin is opened
      Then the tournament "Autumn Open" is listed
      And the tournament "Winter Open" is listed

    Scenario: A Golf Croquet tournament an AC world ranking officer manages is still listed
      Given "organiser@example.com" has been given the role "AC World Ranking Officer"
      And "organiser@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" is for the sport "gc"
      When the admin is opened
      Then the tournament "Autumn Open" offers "Manage"

    Scenario: A Golf Croquet tournament an AC world ranking officer scores is still listed
      Given "organiser@example.com" has been given the role "AC World Ranking Officer"
      And "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" is for the sport "gc"
      And "other@example.com" has made "organiser@example.com" a scorer of "Autumn Open"
      When the admin is opened
      Then the tournament "Autumn Open" is listed

    Scenario: A tournament of a sport without world rankings is not listed for a world ranking officer
      Given "organiser@example.com" has been given the role "AC World Ranking Officer"
      And "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" is for the sport "rc"
      When the admin is opened
      Then the tournament "Autumn Open" is not listed

    Scenario: A year of a tournament of the other sport is not offered to a world ranking officer
      Given "organiser@example.com" has been given the role "AC World Ranking Officer"
      And "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2024-10-03"
      And the tournament "Autumn Open" is for the sport "gc"
      When the admin is opened
      Then the year 2024 is not offered

    Scenario: A year of a tournament of a sport with world rankings is offered to a world ranking officer
      Given "organiser@example.com" has been given the role "AC World Ranking Officer"
      And "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2024-10-03"
      When the admin is opened
      Then the year 2024 is offered

  Rule: A world ranking officer narrows its list by what the tournaments count towards

    Every tournament of the sports an officer looks after is more than it
    wants to read down, so its list has three toggles. "Manager/Scorer" lists
    the tournaments it manages or scores. "World Ranking" lists those with a
    competition in use that counts towards the world rankings, and "Not World
    Ranking" those with none. A tournament is listed when any toggle that
    applies to it is on, so each one adds tournaments rather than taking them
    away. To begin with "Manager/Scorer" and "World Ranking" are on, which is
    its own tournaments and the ones it is there to look after.

    Only an officer is offered them: a manager or a scorer has nothing in
    their list that is not theirs to narrow it by. Like the other choices
    they are kept in the address, so that the back button undoes one, and
    belong to nobody but the reader who made them.

    Background:
      Given "organiser@example.com" has been given the role "AC World Ranking Officer"
      And "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Ranked Open"
      And the tournament "Ranked Open" has a block that counts towards the world rankings
      And "other@example.com" has created the tournament "Social Open"
      And the tournament "Social Open" has a block that does not count towards the world rankings
      And "organiser@example.com" has created the tournament "Own Open"
      And the tournament "Own Open" has a block that does not count towards the world rankings

    Scenario: The toggles are offered to an officer
      When the admin is opened
      Then the toggle "Manager/Scorer" is offered

    Scenario: The toggles are on the row of New Tournament where the screen is wide enough
      Given a viewport 1200 pixels wide
      When the admin is opened
      Then the toggle "Manager/Scorer" is on the row of "New Tournament"

    Scenario: The toggles are on the row of New Tournament for each toggle
      Given a viewport 1200 pixels wide
      When the admin is opened
      Then the toggle "Not World Ranking" is on the row of "New Tournament"

    Scenario: A toggle that is on shows a tick
      When the admin is opened
      Then the toggle "Manager/Scorer" shows a tick

    Scenario: A toggle that is off shows no tick
      When the admin is opened
      Then the toggle "Not World Ranking" shows no tick

    Scenario: A toggle pressed on shows a tick
      Given the admin is opened
      When the toggle "Not World Ranking" is pressed
      Then the toggle "Not World Ranking" shows a tick

    Scenario: A toggle pressed off shows no tick
      Given the admin is opened
      When the toggle "Manager/Scorer" is pressed
      Then the toggle "Manager/Scorer" shows no tick

    Scenario: A toggle that is off looks as New Tournament does
      When the admin is opened
      Then the toggle "Not World Ranking" looks as "New Tournament" does

    Scenario: A toggle that is on looks as New Tournament does
      When the admin is opened
      Then the toggle "Manager/Scorer" looks as "New Tournament" does

    Scenario: Manager/Scorer is on to begin with
      When the admin is opened
      Then the toggle "Manager/Scorer" is on

    Scenario: World Ranking is on to begin with
      When the admin is opened
      Then the toggle "World Ranking" is on

    Scenario: Not World Ranking is off to begin with
      When the admin is opened
      Then the toggle "Not World Ranking" is off

    Scenario: A tournament that counts is listed to begin with
      When the admin is opened
      Then the tournament "Ranked Open" is listed

    Scenario: A tournament the officer manages is listed to begin with
      When the admin is opened
      Then the tournament "Own Open" is listed

    Scenario: A tournament that does not count and is not the officer's is not listed to begin with
      When the admin is opened
      Then the tournament "Social Open" is not listed

    Scenario: Not World Ranking lists a tournament that does not count
      Given the admin is open
      When the toggle "Not World Ranking" is pressed
      Then the tournament "Social Open" is listed

    Scenario: World Ranking turned off does not list a tournament that counts
      Given the admin is open
      When the toggle "World Ranking" is pressed
      Then the tournament "Ranked Open" is not listed

    Scenario: Manager/Scorer turned off does not list a tournament the officer manages
      Given the admin is open
      When the toggle "Manager/Scorer" is pressed
      Then the tournament "Own Open" is not listed

    Scenario: A toggle pressed is on
      Given the admin is open
      When the toggle "Not World Ranking" is pressed
      Then the toggle "Not World Ranking" is on

    Scenario: A toggle pressed is kept when the page is loaded again
      Given the admin is open
      When the toggle "Not World Ranking" is pressed
      And the page is loaded again
      Then the toggle "Not World Ranking" is on

    Scenario: The back button undoes a toggle
      Given the admin is open
      And the toggle "Not World Ranking" is pressed
      When the browser goes back
      Then the toggle "Not World Ranking" is off

  Rule: A world ranking officer is offered what the tournaments it looks after hold

    The same list is narrowed, so the choices are those of the tournaments of
    the sports it holds a role for, besides its own, and never those of a
    sport it does not.

    Background:
      Given "other@example.com" has an account, confirmed
      And "other@example.com" has created the tournament "Spring Open"
      And the tournament "Spring Open" starts on "2026-10-10"
      And the tournament "Spring Open" is played in the country "nz"
      And the tournament "Spring Open" is for the sport "ac"
      And the tournament "Spring Open" has a block that counts towards the world rankings
      And "other@example.com" has created the tournament "Autumn Open"
      And the tournament "Autumn Open" starts on "2026-10-17"
      And the tournament "Autumn Open" is played in the country "jp"
      And the tournament "Autumn Open" is for the sport "gc"
      And the tournament "Autumn Open" has a block that counts towards the world rankings
      And "other@example.com" has created the tournament "Summer Open"
      And the tournament "Summer Open" starts on "2026-10-24"
      And the tournament "Summer Open" is played in the country "au"
      And the tournament "Summer Open" is for the sport "ac"
      And the tournament "Summer Open" has a block that counts towards the world rankings
      And "organiser@example.com" has been given the role "GC World Ranking Officer"

    Scenario: A country of a tournament it looks after is offered
      When the admin is opened
      Then the filter offers "Japan" as a country

    Scenario: A country of a tournament of a sport it does not look after is not offered
      When the admin is opened
      Then the filter does not offer "New Zealand" as a country

    Scenario: The sport it looks after is offered
      When the admin is opened
      Then the filter offers "Golf Croquet" as a sport

    Scenario: A sport it does not look after is not offered
      When the admin is opened
      Then the filter does not offer "Association Croquet" as a sport

    Scenario: A country chosen narrows the tournaments it looks after
      Given "organiser@example.com" has been given the role "AC World Ranking Officer"
      And the admin is open
      When "Australia" is chosen as the country
      Then the tournament "Spring Open" is not listed
