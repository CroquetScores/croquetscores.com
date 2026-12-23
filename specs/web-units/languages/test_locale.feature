Feature: The test locale marks every phrase where it begins and ends

  The test locale is how a scenario finds a word that did not come from a
  catalogue: it is English with every phrase marked, so a word on a page in it
  that is not marked was written somewhere else. It is made from the English
  catalogue rather than written by hand, so a word with no English entry cannot
  be in it either. A site offers it only where it has the test control, which
  the scenarios of the website alone read pages in it through.

  Rule: The test locale is English, marked

    Scenario: It is offered as en-XA
      When the test locale is looked at
      Then its tag is "en-XA"

    Scenario: Its name is English's, marked
      When the test locale is looked at
      Then its name is "⟦English⟧"

    Scenario: It has every phrase English has, marked
      When the test locale is looked at
      Then it has every phrase English has
      And each of its phrases is English's, marked

  Rule: A phrase is marked around it, and markup inside its tags

    What a reader sees is marked, and markup stays markup. Marking a value of
    markup whole would put the marks outside its paragraphs, where no reader
    sees them, and leave every paragraph looking as though it came from
    somewhere other than a catalogue.

    Scenario Outline: A value is marked where a reader sees it
      When "<written>" is marked
      Then it reads "<marked>"

      Examples:
        | written                 | marked                        |
        | Check your email        | ⟦Check your email⟧            |
        | <p>Hello</p>            | <p>⟦Hello⟧</p>                |
        | <p>  Hello  </p>        | <p>  ⟦Hello⟧  </p>            |
        | <p></p><p>Hi</p>        | <p></p><p>⟦Hi⟧</p>            |
        | <p>One</p> <p>Two</p>   | <p>⟦One⟧</p> <p>⟦Two⟧</p>     |
        | Hi <b>there</b>!        | Hi <b>⟦there⟧</b>!            |
        | <a href="/">Home</a>    | <a href="/">⟦Home⟧</a>        |
