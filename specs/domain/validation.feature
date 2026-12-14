Feature: Holding the rules for a kind of value in one place

  The rules for a kind of value are asked two different questions. Somebody who
  typed a candidate is owed everything wrong with it at once, rather than one
  fault per attempt. A value about to be made from a candidate needs only to know
  whether it may be, and a candidate that breaks a rule by then is a mistake in
  the code that got it there, so the first rule broken is reason enough to refuse.

  A validator holds the rules once and answers both, so the two answers can never
  disagree about what is valid.

  Broken rules are reported as codes. A code is the contract; the words somebody reads
  are the caller's business. Which codes there are belongs to whoever declares
  the rules, not to the validator.

  A rule broken is reported with the fields it reads, as well as its code,
  because which field a rule is about is part of the rule. Whoever shows it to
  somebody — beneath the field they typed in, or above them all when it is
  about more than one — takes that from here, rather than writing it down a
  second time where it could come to disagree.

  This is the old site's validator, and the port has to say the same rules are
  broken, in the same order, for the same candidate. It is held to the same
  scenarios, in the same words. Two things are put differently because the
  language is: a field is one of an enum that the candidate's kind declares, and
  not a name written as text, so that a rule naming a field its candidate does not
  have does not compile; and a refusal is a value returned, whose message is the
  code, and not a kind of error thrown.

  This feature is written with an example range, which exists only to exercise
  the validator. A range has a start, an end and a step, any of which may be
  missing. Its rules, in the order they are declared:

    Range.StartMissing     the start is missing
    Range.EndMissing       the end is missing
    Range.StartNegative    the start is below zero
    Range.StepNotPositive  a step is given and is not above zero
    Range.StepNotRound     a step is given and is not a multiple of 5
    Range.EndBeforeStart   the end is below the start

  The last reads two fields, the start and the end. The others read one each.

  Rule: Checking reports every rule broken, in the order the rules are declared

    Every rule is asked about every candidate, including the rest of a field's
    rules once one of them is broken, so that a field wrong in two ways is told
    both at once. A rule is therefore handed whatever the candidate holds, and
    must answer for anything it might hold — a field that is missing included.

    Scenario: A candidate that breaks no rule is valid
      Given an example range
      And it starts at 1
      And it ends at 5
      When the example range is checked
      Then no rule is broken

    Scenario: A candidate that breaks one rule is told which
      Given an example range
      And it starts at 1
      When the example range is checked
      Then the first rule broken is "Range.EndMissing"
      And no other rule is broken

    Scenario: A candidate that breaks several rules is told each, in the order they were declared
      Given an example range
      And it starts at -1
      When the example range is checked
      Then the first rule broken is "Range.EndMissing"
      And the next rule broken is "Range.StartNegative"
      And no other rule is broken

    Scenario: A field that breaks one rule is still judged by the rest of its rules
      Given an example range
      And it starts at 1
      And it ends at 5
      And it steps by -1
      When the example range is checked
      Then the first rule broken is "Range.StepNotPositive"
      And the next rule broken is "Range.StepNotRound"
      And no other rule is broken

  Rule: Checking says which fields each rule broken reads

    Scenario: A rule reading one field says which
      Given an example range
      And it starts at 1
      When the example range is checked
      Then the first rule broken is "Range.EndMissing"
      And it reads the field "end"
      And it reads no other field

    Scenario: A rule reading several fields says each of them
      Given an example range
      And it starts at 5
      And it ends at 3
      When the example range is checked
      Then the first rule broken is "Range.EndBeforeStart"
      And it reads the field "start"
      And it reads the field "end"
      And it reads no other field

    Scenario: Each rule broken says its own fields
      Given an example range
      And it starts at -1
      When the example range is checked
      Then the first rule broken is "Range.EndMissing"
      And it reads the field "end"
      And the next rule broken is "Range.StartNegative"
      And it reads the field "start"

  Rule: A rule that reads several fields says nothing while any of them is broken

    Comparing a field that is already wrong can only produce a second complaint
    about the same mistake, and one that would send whoever reads it looking in
    the wrong place. So a rule reading several fields waits until each of them is
    valid, and is considered after every rule that reads one.

    Scenario: A rule reading several fields is reported when they are all valid
      Given an example range
      And it starts at 5
      And it ends at 3
      When the example range is checked
      Then the first rule broken is "Range.EndBeforeStart"
      And no other rule is broken

    Scenario: A rule reading several fields says nothing when one of them is missing
      Given an example range
      And it ends at 3
      When the example range is checked
      Then the first rule broken is "Range.StartMissing"
      And no other rule is broken

    Scenario: A rule reading several fields says nothing when one of them breaks a rule
      Given an example range
      And it starts at -5
      And it ends at -7
      When the example range is checked
      Then the first rule broken is "Range.StartNegative"
      And no other rule is broken

    Scenario: A broken field the rule does not read leaves it to be reported, after every rule reading one field
      Given an example range
      And it starts at 5
      And it ends at 3
      And it steps by 0
      When the example range is checked
      Then the first rule broken is "Range.StepNotPositive"
      And the next rule broken is "Range.EndBeforeStart"
      And no other rule is broken

  Rule: Requiring a candidate to be valid refuses it on the first rule broken

    Scenario: A valid candidate is not refused
      Given an example range
      And it starts at 1
      And it ends at 5
      When the example range is required to be valid
      Then it is not refused

    Scenario: A candidate that breaks several rules is refused for the first
      Given an example range
      And it starts at -1
      When the example range is required to be valid
      Then it is refused for breaking "Range.EndMissing"

    Scenario: A candidate that breaks only a rule reading several fields is refused for it
      Given an example range
      And it starts at 5
      And it ends at 3
      When the example range is required to be valid
      Then it is refused for breaking "Range.EndBeforeStart"

  Rule: Checking and requiring answer alike, for every candidate

    The two are written apart, so that requiring a candidate to be valid does not
    build the whole list to throw most of it away. What keeps them from
    disagreeing about what is valid is this: for every candidate, requiring it to
    be valid refuses it for the first rule checking reports, and does not refuse
    it when checking reports none.

    Scenario: Every example range is given the same answer by both
      When every example range is checked and required to be valid
      Then each is refused for the first rule checking reports
      And each that checking reports no rule for is not refused

  Rule: A refusal names the rule broken and nothing else

    A refusal is a defect in the calling code, and is likely to be logged. It
    carries the code so that whoever catches it can tell which rule, and says
    nothing about the candidate, which may be something somebody typed.

    Scenario: A refusal's message is only the code
      Given an example range
      And it starts at -1
      When the example range is required to be valid
      Then the refusal's message is only "Range.EndMissing"

    Scenario: A refusal can be told apart from any other failure
      Given an example range
      And it starts at -1
      When the example range is required to be valid
      Then the refusal is a validation refusal, even when it is reported as any error
