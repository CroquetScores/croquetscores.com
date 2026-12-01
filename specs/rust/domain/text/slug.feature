Feature: The part of an address that names a thing

  A tournament and each of its competitions are found at an address a reader
  can read, such as "/2026/ac/spring-open/competitions/block-a", rather than
  at an id. The part of the address that names one thing is its slug, and a
  slug is made from the thing's name.

  A slug keeps the letters and digits of the name, in lower case, and turns
  every run of anything else into a single hyphen, with none left at either
  end. An accent is taken off the letter it is on, so that nobody has to know
  how to type "ö" to type the address. A letter with no plainer form, such as
  one written in Chinese, is kept as it is: dropping it would leave a name in
  another script with no slug at all.

  A name with no letter or digit in it makes no slug, and is refused rather
  than given one that means nothing.

  A slug is kept once it is made, not made again from the name each time it
  is wanted, so that a thing whose name is corrected is still found where it
  was. So a slug is also read back from where it was kept, and only a writing
  that making a slug would have given is read as one. Whether a slug is taken
  already is not the slug's to know, and is asked by whatever it names.

  This is the old site's behaviour, and the port has to give the same slug for a
  name and refuse the same writings, since what it makes is read by the old site
  after a rollback. The names after
  the first six are the ones that were not obvious, taken from what the old site
  made of them.

  The port is on a newer Unicode than the old site, which knows 17.0 and no more.
  A character added to Unicode since is nothing to the old site, not a letter, a
  mark or a number, so it is where a name is broken, as a space is. The port is held
  to the same: it takes such a character for what the old site does, before it takes
  a name apart, and not for the letter that its own, newer, tables make of it. Which
  characters are part of a word is taken from the old site's own runtime and not
  from a library's table, for the same reason: a library a version behind would
  have refused a slug the old site made, and one ahead would have made one the old
  site refuses. When the old site's runtime moves to a newer Unicode, what it does
  not know moves with it, and the tables are made again, and the characters named in
  the examples below are found again by making a slug of every code point there is on
  both and listing those that differ.

  Rule: A slug is made from a name

    Scenario Outline: A slug made from a name
      When a slug is made from the name "<name>"
      Then the slug is written "<slug>"

      Examples:
        | name             | slug |
        | Block A          | block-a |
        | Spring Open 2026 | spring-open-2026 |
        | Plate — Doubles! | plate-doubles |
        | Böck Cup         | bock-cup |
        | 李小龍 Cup          | 李小龍-cup |
        | --Knockout--     | knockout |
        | ﬁne Open         | fine-open |
        | ＡＢＣ Cup          | abc-cup |
        | 한국 Open          | 한국-open |
        | हिन्दी Cup       | हिन्दी-cup |
        | İstanbul Cup     | istanbul-cup |
        | ΟΔΥΣΣΕΥΣ Cup     | οδυσσευς-cup |
        | Ærø Cup          | ærø-cup |
        | Straße Open      | straße-open |
        | Łódź Open        | łodz-open |
        | Ñandú Cup        | nandu-cup |
        | x² Cup           | x2-cup |
        | ½ Cup            | 1-2-cup |
        | ① Cup            | 1-cup |
        | Cup №5           | cup-no5 |
        | Café du Monde    | cafe-du-monde |
        | Open  ·  2026    | open-2026 |
        | Zoë's Cup        | zoe-s-cup |
        | école Cup       | ecole-cup |
        | Ǆ Cup            | dz-cup |

    Scenario: A name with no letter or digit in it makes no slug
      When a slug is made from the name "— !! —"
      Then it is refused for breaking "Slug.Empty"

    Scenario: A name with nothing in it makes no slug
      When a slug is made from the name ""
      Then it is refused for breaking "Slug.Empty"

    Scenario Outline: A character Unicode 17.0 does not know is where a name is broken
      When a slug is made from the name "<name>"
      Then the slug is written "<slug>"

      Examples:
        | name         | slug     | because                                            |
        | a՘b       | a-b      | Armenian, and a letter to the port's own tables    |
        | a₝b       | a-b      | a subscript, and a letter to the port's own tables |
        | a꟝b       | a-b      | Latin, and a letter to the port's own tables       |
        | a𝚦b      | a-b      | mathematical, and a letter to the port's own tables |
        | a𝿟b      | a-b      | in a block of them, and one the port's own tables decompose |
        | a𝿿b      | a-b      | the last of that block                             |
        | Cup ꟝      | cup      | one at the end leaves no hyphen                    |
        | Zoë ֋ Open | zoe-open | one between words is a break                       |

    Scenario: A name of nothing but such characters makes no slug
      When a slug is made from the name "𝿟𝿑"
      Then it is refused for breaking "Slug.Empty"

    Scenario Outline: Each character found by comparing every one with the old site is a break
      When a slug is made from the name with the character <code point> between two letters
      Then the slug is written "a-b"

      Examples:
        | code point |
        | U+0558 |
        | U+058B |
        | U+058C |
        | U+209D |
        | U+209E |
        | U+209F |
        | U+A7DD |
        | U+A7E2 |
        | U+AB6C |
        | U+AB6D |
        | U+107BB |
        | U+107BC |
        | U+107BD |
        | U+107BE |
        | U+107BF |
        | U+1B123 |
        | U+1B124 |
        | U+1B125 |
        | U+1B126 |
        | U+1D6A6 |
        | U+1DF95 |
        | U+1DFD0 |
        | U+1DFD1 |
        | U+1DFD2 |
        | U+1DFD3 |
        | U+1DFD4 |
        | U+1DFD5 |
        | U+1DFD6 |
        | U+1DFD9 |
        | U+1DFDA |
        | U+1DFDC |
        | U+1DFDD |
        | U+1DFDE |
        | U+1DFDF |
        | U+1DFE1 |
        | U+1DFE2 |
        | U+1DFE3 |
        | U+1DFE5 |
        | U+1DFE6 |
        | U+1DFE7 |
        | U+1DFE8 |
        | U+1DFE9 |
        | U+1DFEA |
        | U+1DFEB |
        | U+1DFEC |
        | U+1DFED |
        | U+1DFEE |
        | U+1DFEF |
        | U+1DFF0 |
        | U+1DFF1 |
        | U+1DFF2 |
        | U+1DFF3 |
        | U+1DFF4 |
        | U+1DFF5 |
        | U+1DFF6 |
        | U+1DFF7 |
        | U+1DFF8 |
        | U+1DFF9 |
        | U+1DFFA |
        | U+1DFFB |
        | U+1DFFC |
        | U+1DFFD |
        | U+1DFFE |
        | U+1DFFF |

  Rule: Only what making a slug would give is read as one

    Scenario: A slug read from its writing is written the same way
      When a slug is read from "block-a"
      Then the slug is written "block-a"

    Scenario Outline: A writing that making a slug would not give is refused
      When a slug is read from "<written>"
      Then it is refused for breaking "Slug.Malformed"

      Examples:
        | written  | because |
        | Block-A  | it has capitals |
        | block a  | it has a space |
        | -block-a | it begins with a hyphen |
        | block-a- | it ends with a hyphen |
        | block--a | it has two hyphens in a row |
        | böck-cup | it has an accent |
        | block_a  | it has an underscore |
        | block-ａ  | it has a full-width letter |
        | ﬁne-open | it has a ligature |

    Scenario Outline: A writing with a character Unicode 17.0 does not know is refused
      When a slug is read from "<written>"
      Then it is refused for breaking "Slug.Malformed"

      Examples:
        | written | because |
        | a՘b     | it would be broken at it |
        | cup-꟝   | it would be broken at it, and left with no hyphen |

    Scenario Outline: A slug with a letter that Unicode has added lately is read
      When a slug is read from "<written>"
      Then the slug is written "<written>"

      Examples:
        | written |
        | cup-࢏ |
        | open-౜ |
        | cup-𞛀 |
        | cup-𖺻 |
        | cup-𐥀 |
        | cup-𑭠 |

    Scenario: An empty writing is refused
      When a slug is read from ""
      Then it is refused for breaking "Slug.Empty"
