Feature: Claude Code is sent back while the typecheck or the lint fails

  `AI.md` §6 asks for the typecheck and the lint to pass before anything is
  called done, and a request can be forgotten where a hook cannot. This one is
  asked whenever Claude Code is about to say it has finished. Where either
  fails, it refuses with the end of what the failing one said, and Claude Code
  goes back to work with that in front of it.

  Each scenario is a project of its own, a git repository in a folder of its
  own whose typecheck and lint only say they were run and pass or fail as the
  scenario says.

  Rule: The code is checked where it has changed

    Code is a file of TypeScript or JavaScript. Nothing else that changed is
    looked at by either check.

    Scenario: Changed code that passes both lets Claude Code finish
      Given a project as it was committed
      And a file of code has changed
      When the stop check is asked
      Then Claude Code may finish
      And the typecheck was run
      And the lint was run

    Scenario: A failing typecheck sends Claude Code back
      Given a project as it was committed
      And a file of code has changed
      And the typecheck fails saying "an error in the types"
      When the stop check is asked
      Then Claude Code is sent back
      And the stop check says "npm run typecheck fails"
      And the stop check says "an error in the types"

    Scenario: A failing typecheck is enough, and the lint is not run after it
      Given a project as it was committed
      And a file of code has changed
      And the typecheck fails saying "an error in the types"
      When the stop check is asked
      Then the lint was not run

    Scenario: A failing lint sends Claude Code back
      Given a project as it was committed
      And a file of code has changed
      And the lint fails saying "an unused variable"
      When the stop check is asked
      Then Claude Code is sent back
      And the stop check says "npm run lint fails"
      And the stop check says "an unused variable"

    Scenario: A new file of code is code that changed
      Given a project as it was committed
      And a new file of code has been written
      When the stop check is asked
      Then the typecheck was run

    Scenario: Nothing changed lets Claude Code finish without checking
      Given a project as it was committed
      And the typecheck fails saying "an error in the types"
      When the stop check is asked
      Then Claude Code may finish
      And the typecheck was not run

    Scenario: Only a file that is not code changed lets Claude Code finish without checking
      Given a project as it was committed
      And a file that is not code has changed
      And the typecheck fails saying "an error in the types"
      When the stop check is asked
      Then Claude Code may finish
      And the typecheck was not run

  Rule: Code that has passed is not checked again until it changes

    Answering a question changes nothing, and both checks take most of a
    minute on the site's code. What passed is remembered in git's own folder.

    Scenario: The code as it was when both passed is not checked again
      Given a project as it was committed
      And a file of code has changed
      And the stop check has passed it
      When the stop check is asked
      Then Claude Code may finish
      And the typecheck was not run

    Scenario: Code changed again after it passed is checked again
      Given a project as it was committed
      And a file of code has changed
      And the stop check has passed it
      And the file of code has changed again
      When the stop check is asked
      Then the typecheck was run

    Scenario: Code that failed is checked again, though it has not changed
      Given a project as it was committed
      And a file of code has changed
      And the typecheck fails saying "an error in the types"
      And the stop check has been asked
      When the stop check is asked
      Then the typecheck was run

  Rule: Claude Code is sent back once only

    Claude Code says when it has already been sent back by this hook. A
    second refusal could go on for ever over something it cannot fix, such as
    a lint rule it was told to leave alone, so it is let finish.

    Scenario: Asked again after sending Claude Code back, it lets it finish
      Given a project as it was committed
      And a file of code has changed
      And the typecheck fails saying "an error in the types"
      And Claude Code has already been sent back by the stop check
      When the stop check is asked
      Then Claude Code may finish
      And the typecheck was not run

    Scenario: What it cannot read on standard input is the first time it is asked
      Given a project as it was committed
      And a file of code has changed
      And the stop check is sent "not what a hook is sent"
      When the stop check is asked
      Then the typecheck was run

  Rule: What it cannot work out lets Claude Code finish

    A check that stops work over its own trouble is worse than none.

    Scenario: A folder that is not a git repository lets Claude Code finish
      Given a project that is not a git repository
      And the typecheck fails saying "an error in the types"
      When the stop check is asked
      Then Claude Code may finish
      And the typecheck was not run
