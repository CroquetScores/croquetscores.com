Feature: Whoever finds a problem with the site is told where to report it

  Someone who finds a problem with a site looks first for its security file,
  at /.well-known/security.txt, which is where RFC 9116 says to put one.
  Without it, they have to know to look in the repository for SECURITY.md,
  and may report the problem somewhere public instead, or not at all.

  The file says where to report, as SECURITY.md does: privately on GitHub, or
  by email to the site's address. It points to SECURITY.md for the rest,
  rather than saying it again in a second place that could come to disagree.

  These scenarios ask the running site for the file, as a finder would.

  Rule: The file says where to report a problem

    Scenario: The security file is there
      When the security file is asked for
      Then the security file is found

    Scenario: The security file is plain text
      When the security file is asked for
      Then the security file is plain text

    Scenario Outline: The security file says to report to <contact>
      When the security file is asked for
      Then the security file says to report to "<contact>"

      Examples:
        | contact                                                                    |
        | https://github.com/CroquetScores/croquetscores.com/security/advisories/new |
        | mailto:croquetscores@gmail.com                                             |

    Scenario: The security file points to the policy
      When the security file is asked for
      Then the security file's policy is "https://github.com/CroquetScores/croquetscores.com/blob/main/SECURITY.md"

    Scenario: The security file says reports are read in English
      When the security file is asked for
      Then the security file's preferred language is "en"

  Rule: The file says when it stops being true

    RFC 9116 asks every security file to say when it expires, and for that to
    be less than a year away, so that a file nobody has looked at in years is
    not trusted. The date is written into the site rather than worked out
    when the file is asked for, since a date that moves on by itself would
    say the file had been looked at when it had not. So these scenarios fail
    once it is within thirty days, which is when the file is read again and
    the date moved on.

    Scenario: The security file says when it expires
      When the security file is asked for
      Then the security file says when it expires

    Scenario: The security file does not expire within thirty days
      When the security file is asked for
      Then the security file expires more than 30 days from now

    Scenario: The security file expires within a year
      When the security file is asked for
      Then the security file expires within a year from now
