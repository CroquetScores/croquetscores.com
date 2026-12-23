Feature: A run that has stopped is failed, whether or not it ever began

  `scripts/test/stall-watch.mjs` is a Cucumber formatter that prints nothing and
  watches. A run that has gone quiet, with Cucumber waiting for a worker that
  will never answer, looks from outside like a slow one, and a person watching
  a progress bar that is not moving cannot tell the two apart. So a run that
  makes no progress for long enough is failed, saying which scenarios were
  still running, and the stall is a failure with a name on it.

  Until now the watch began with the first scenario, so that the time a run
  spends loading was not counted against it. That left one kind of stall
  unwatched: a run that never gets as far as a first scenario, because a worker
  or a browser did not start. One such run sat for two hours and twenty minutes
  in a job that was only ended by hand, with nothing printed after the first
  line of its second pass.

  The watch therefore begins with the run, and is given longer before the first
  scenario than between one scenario and the next, since loading is slower than
  a scenario. Both limits are in minutes, and are the settings' to change.

  Rule: A run is watched from the moment it begins

    Scenario: A run that has started no scenario is not stopped before the time to begin
      Given the time to begin is 20 minutes
      And a run has begun
      When 19 minutes pass
      Then the run is not stopped

    Scenario: A run that has started no scenario is stopped when the time to begin has passed
      Given the time to begin is 20 minutes
      And a run has begun
      When 20 minutes pass
      Then the run is stopped

    Scenario: A run stopped before its first scenario says that none had started
      Given a run has begun
      When the time to begin passes
      Then the watch says "No scenario has finished for 20 minutes, so the run is stopped as stalled."
      And the watch says "(none started)"

    Scenario: A run that is stopped fails
      Given a run has begun
      When the time to begin passes
      Then the run fails

  Rule: Once scenarios are finishing, the shorter limit between them applies

    The time to begin is for loading, and a scenario that has started has
    finished loading. The ten minutes between scenarios is what no scenario
    here comes near, since a step is given three minutes at the most.

    Scenario: The first scenario starting does not give the run the time to begin again
      Given the time to begin is 20 minutes
      And the time between scenarios is 10 minutes
      And a run has begun
      And 15 minutes pass
      And the scenario "Opening a tournament" starts
      When 10 minutes pass
      Then the run is stopped

    Scenario: A scenario finishing gives the run another time between scenarios
      Given the time between scenarios is 10 minutes
      And a run has begun
      And the scenario "Opening a tournament" starts
      And 9 minutes pass
      And the scenario "Opening a tournament" finishes
      When 9 minutes pass
      Then the run is not stopped

    Scenario: A stalled run names the scenarios that were still running
      Given the time between scenarios is 10 minutes
      And a run has begun
      And the scenario "Opening a tournament" starts
      And the scenario "Closing a tournament" starts
      And the scenario "Closing a tournament" finishes
      When the time between scenarios passes
      Then the watch says "No scenario has finished for 10 minutes, so the run is stopped as stalled."
      And the watch says "Opening a tournament"
      And the watch does not say "Closing a tournament"

  Rule: A run that is over is no longer watched

    A run that has finished must not be failed for the quiet that follows it,
    nor kept from ending by the watch itself.

    Scenario: A run that finishes is not stopped afterwards
      Given a run has begun
      And the scenario "Opening a tournament" starts
      And the scenario "Opening a tournament" finishes
      And the run finishes
      When an hour passes
      Then the run is not stopped

    Scenario: A run that finishes before any scenario has started is not stopped afterwards
      Given a run has begun
      And the run finishes
      When an hour passes
      Then the run is not stopped

  Rule: The limits are the settings' to change, and a wrong one is refused

    A limit that is not a number above zero would be read as one, and either
    call every run stalled at once or never call one stalled, with nothing said
    about why. It is refused, naming the setting, before anything is started.

    Scenario Outline: A limit that is not a number of minutes above zero is refused
      Given the setting "<setting>" is "<written>"
      When the runner is asked for "default"
      Then the runner fails
      And the runner says "<setting> must be a number of minutes above zero"

      Examples:
        | setting                      | written |
        | CUCUMBER_STALL_MINUTES       | 10m     |
        | CUCUMBER_STALL_MINUTES       |         |
        | CUCUMBER_STALL_MINUTES       | 0       |
        | CUCUMBER_START_STALL_MINUTES | 10m     |
        | CUCUMBER_START_STALL_MINUTES |         |
        | CUCUMBER_START_STALL_MINUTES | 0       |

    Scenario: The limits are twenty minutes to begin and ten between scenarios when nothing is set
      Given no limit is set
      When the limits are asked for
      Then the time to begin is read as 20 minutes
      And the time between scenarios is read as 10 minutes
