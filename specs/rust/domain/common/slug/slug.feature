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

  The port is on a newer Unicode than the old site. Which characters are part of
  a word is taken from the old site's own runtime and not from a library's table,
  which was older and would have refused a slug the old site made, so a letter
  the old site keeps is kept here. What is left is a handful of characters added
  to Unicode since: a name with one of them is given another slug, where the old
  site writes a hyphen for it, and each of the two slugs is read by the other.
  That difference is not specified here, on purpose: it would pin what changes
  with every release of Unicode. The old site was compared with the port on
  thirty thousand names of characters from across Unicode, and on those alone.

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

    Scenario Outline: A letter that Unicode has added lately is kept
      When a slug is made from the name "<name>"
      Then the slug is written "<slug>"

      Examples:
        | name   | slug   | because |
        | Cup ࢏  | cup-࢏  | added in Unicode 16 or 17 |
        | Open ౜ | open-౜ | added in Unicode 16 or 17 |
        | Cup 𞛀  | cup-𞛀  | a letter of a script new in Unicode 17 |
        | Cup 𖺠  | cup-𖺻  | its lower case is another letter |
        | Cup 𐥀  | cup-𐥀  | added in Unicode 16 or 17 |
        | Cup 𑭠  | cup-𑭠  | added in Unicode 16 or 17 |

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
