Feature: Refusing, by a code

  Whatever will not do what it was asked says so by a refusal: an account asked
  to sign in when it is forgotten, a handler sent a link that has been spent, a
  store asked to read an event nobody named. Every refusal is the same kind of
  value, so that none of them can say its code, its message or its cause
  differently from the rest.

  The code is the contract. It is what whoever asked decides by, what a page
  turns into words, and what a scenario says it expects. The message is only
  for whoever reads the log, and a refusal that happened because something
  else failed carries that as its cause, so the log can say both.

  This feature is written with an example refusal, which exists only to exercise
  what every refusal shares.

  Rule: A refusal says what was refused, and why

    Scenario: A refusal says its code
      Given the message "It would not."
      When the example is refused with "Example.Refused"
      Then the refusal's code is "Example.Refused"

    Scenario: A refusal says its message
      Given the message "It would not."
      When the example is refused with "Example.Refused"
      Then the refusal's message is "It would not."

  Rule: A refusal caused by another failure carries it

    Scenario: A refusal carries the failure that caused it
      Given the message "It would not."
      And the store failed
      When the example is refused with "Example.Refused" because of it
      Then the refusal's cause is the store's failure

    Scenario: A refusal with no cause carries none
      Given the message "It would not."
      When the example is refused with "Example.Refused"
      Then the refusal has no cause
