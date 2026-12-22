Feature: Writes made while batching are sent together

  Making the read models again is millions of writes, one after another, and
  what each costs is not the writing but the asking: a round trip to the
  database for every statement, when the database has nothing to wait for. So
  while a unit of work is told to batch, a write that has nothing to say in
  answer is kept back and sent with the writes that follow it as one message,
  and the work goes on as if each had been sent.

  Nothing is reordered for it. A statement that reads, or that answers with
  rows, sends everything kept back first, so it finds what was written before
  it as it would have if each write had been sent when it was made. What was
  kept back is sent before the work is finished, and so before it is committed;
  a write that fails fails the work, which is rolled back as any is, though it
  is said later than the call that made it.

  Work that reads asks for its connection once what was kept back has been
  sent. The connection asked for as work that is not batching asks for it
  cannot send anything first, so it is refused while writes are kept back, and
  never handed over to read what is not there yet.

  A write is sent with what it was given written into it, since the message is
  one string and carries no values beside it. So what a value says is written
  as what it is: a quotation mark, a backslash and a dollar sign in a name are
  a name, and not part of the statement. A write that is not kept back is
  written the same way and sent on its own, so that a statement means the same
  whether or not the work is batching.

  A statement is prepared once, the first time the work keeps back a write of
  it, and each write of it is kept back as that statement carried out with its
  values. Sent as its text, every write would be read and planned afresh, and
  making the read models again spent as long on that as on the round trips the
  batching saved. What was prepared is let go when the batching ends. Work
  that failed may have failed its transaction, in which nothing more can be
  done, so what it prepared is left on its connection, under names never used
  again, until the connection is closed.

  These scenarios run against Postgres, since what is sent and what is found
  is the whole of what is worth knowing here.

  Background:
    Given a place to keep values
    And a unit of work

  Rule: Writes are kept back and sent together

    Scenario: Ten writes are sent as one
      When 10 values are written while batching
      Then 1 statement was sent for them

    Scenario: Writes that are not batched are sent one at a time
      When 10 values are written without batching
      Then 10 statements were sent for them

    Scenario: A great many are sent in several, not held without end
      When 2500 values are written while batching
      Then 3 statements were sent for them

    Scenario: What was kept back is there once the work is done
      When 10 values are written while batching
      Then 10 values are kept

  Rule: A read finds what was written before it

    Scenario: A read sends what was kept back first
      When the value "first" is written while batching
      And the values are read while batching
      Then the values read are "first"

    Scenario: A write that answers with rows is answered at once
      When the value "first" is written, answering with its place, while batching
      Then the place answered is 1

    Scenario: A write that answers with rows sends what was kept back first
      When the value "first" is written while batching
      And the value "second" is written, answering with its place, while batching
      Then the place answered is 2

    Scenario: The connection is not handed over while writes are kept back
      When the value "first" is written while batching
      And the connection is asked for without sending what was kept back
      Then the work failed with "UnitOfWork.WritesKeptBack"

    Scenario: The connection is handed over while nothing is kept back
      When the connection is asked for without sending what was kept back
      Then the work did not fail

    Scenario: An update finds the row an insert before it made
      When the value "first" is written while batching
      And the value "first" is changed to "second" while batching
      Then the values kept are "second"

    Scenario: Whatever order it is written in is the order it is kept in
      When the value "first" is written while batching
      And the value "first" is deleted while batching
      And the value "first" is written while batching
      Then the values kept are "first"

  Rule: What is written is as it was given

    Scenario: Text with a quotation mark
      When the text "it's" is written while batching
      Then the text kept is "it's"

    Scenario: Text with a backslash
      When the text "a\b" is written while batching
      Then the text kept is "a\b"

    Scenario: Text that looks like a place for a value
      When the text "costs $1 or $2" is written while batching
      Then the text kept is "costs $1 or $2"

    Scenario: Text with a line break
      When the text with a line break is written while batching
      Then the text kept has a line break

    Scenario: Nothing
      When no text is written while batching
      Then no text is kept

    Scenario: A number
      When the number 42 is written while batching
      Then the number kept is 42

    Scenario: A negative number written straight after a minus
      When the number 10 less -5 is written while batching
      Then the number kept is 15

    Scenario: A number compared with text as it is when it is not batched
      When the text "5" is written while batching
      And the text "5" is deleted by the number 5 while batching
      Then the work did not fail
      And no value is kept

    Scenario: A moment
      When the moment "2026-09-26T10:00:00.123Z" is written while batching
      Then the moment kept is "2026-09-26T10:00:00.123Z"

    Scenario: A list
      When the list 1, 2, 3 is written while batching
      Then the list kept is 1, 2, 3

    Scenario: A list of text with a quotation mark and a comma
      When the list of text "a, b" and "c\"d" is written while batching
      Then the list of text kept is "a, b" and "c\"d"

    Scenario: Something with parts
      When the object with the part "x" being 7 is written while batching
      Then the object kept has the part "x" being 7

    Scenario: A value used twice in a statement
      When the value "twice" is written as both its name and its text while batching
      Then the values kept are "twice"

  Rule: What is a place for a value is only what is outside quotations and comments

    Scenario: A place for a value inside a quotation or a comment is left as it is
      When the text "!" is written after a quotation holding a place for a value while batching
      Then the text kept is "costs $1!"

    Scenario: A quotation mark written twice does not end a quotation
      When the text "!" is written after a quotation holding a quotation mark and a place for a value while batching
      Then the text kept is "it's $1!"

    Scenario: A place for a value inside a quotation between dollar signs is left as it is
      When the text "!" is written after a quotation between dollar signs holding a place for a value while batching
      Then the text kept is "costs $1!"

    Scenario: A place for a value that was not given fails the work
      When a write naming a second value is given one while batching
      Then the work failed with "BatchingConnection.ValueNotGiven"

  Rule: Writes are kept back only for work that is underway

    Scenario: Work that batches with nothing underway is refused
      When work batches with nothing underway
      Then the work failed with "UnitOfWork.NothingUnderway"

    Scenario: A write with nothing underway is refused
      When a value is written with nothing underway
      Then the work failed with "UnitOfWork.NothingUnderway"

  Rule: A write that fails fails the work

    By the time what was kept back is sent, the call that made the write is
    long over, so the failure says which write it was. The database says where
    in the message it failed only of a statement it could not read, so the
    write is otherwise told by how many of the statements before it were
    answered.

    Scenario: A write that breaks a rule fails the work
      When the value "first" is written while batching
      And the value "first" is written again while batching
      Then the work failed

    Scenario: A failure names the write that caused it
      When a write naming a column there is not, "nme", is written while batching
      Then the work failed naming "values ('x')"

    Scenario: A failure the database says is nowhere in the message names the write that caused it
      When the value "first" is written while batching
      And the value "second" is written while batching
      And the value "first" is changed to "second" while batching
      Then the work failed naming "where name = 'first'"

    Scenario: What the work did is rolled back
      When the value "first" is written while batching
      And the value "first" is written again while batching
      Then no value is kept

    Scenario: Batching that fails sends nothing it kept back
      When the value "first" is written while batching
      And the batching then fails, and the work goes on without it
      Then no value is kept

  Rule: A statement written many times is prepared once

    Scenario: Ten writes of one statement are prepared once
      When 10 values are written while batching
      Then 1 statement was prepared for them

    Scenario: Writes of two statements are prepared one each
      When the value "first" is written while batching
      And the value "first" is changed to "second" while batching
      Then 2 statements were prepared for them

    Scenario: Writes that are not batched are not prepared
      When 10 values are written without batching
      Then no statement was prepared for them

    Scenario: What was prepared is let go once the batching ends
      When 10 values are written while batching
      Then no statement prepared for them is left

  Rule: A write that must change one row says when it does not

    Scenario: A write that changes one row is let by
      When the value "first" is written while batching
      And the value "first" is changed to "second" expecting one row while batching
      Then the work did not fail

    Scenario: A write that ends in a semicolon does not move which row is expected
      When the value "first" is written while batching
      And a write that ends in a semicolon is written while batching
      And the value "first" is changed to "second" expecting one row while batching
      Then the work did not fail

    Scenario: A write that changes none fails the work
      When the value "first" is changed to "second" expecting one row while batching
      Then the work failed as the write said it would

    Scenario: A write that changes none fails at once when it is not batched
      When the value "first" is changed to "second" expecting one row without batching
      Then the work failed as the write said it would

    Scenario: A write that changes one row is let by when it is not batched
      When the value "first" is written without batching
      And the value "first" is changed to "second" expecting one row without batching
      Then the work did not fail

  Rule: A null character is left out of what is written

    Postgres keeps a null character neither in text nor in something with
    parts, and refuses the write instead, which fails the work and everything
    it wrote with it. It is left out, as the event store leaves it out of what
    it keeps (`postgres/event_store.feature`), so that what the site let in
    is kept without it rather than lost. Everything else is written as it was
    given.

    Scenario: Text with a null character is kept without it
      When text with a null character between "a" and "b" is written while batching
      Then the text kept is "ab"

    Scenario: Text with a null character is kept without it when it is not batched
      When text with a null character between "a" and "b" is written without batching
      Then the text kept is "ab"

    Scenario: Something with parts with a null character in a part is kept without it
      When the object with the part "x" being text with a null character between "a" and "b" is written while batching
      Then the object kept has the part "x" being "ab"

    Scenario: A list of text with a null character is kept without it
      When a list of text with a null character between "a" and "b" is written while batching
      Then the list of text kept is "ab"
