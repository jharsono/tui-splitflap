Feature: Character Set

  The CharSet defines the ordered sequence of characters a split-flap tile
  can display. Order matters: it determines which characters are passed through
  during a Sequential or Combined flip animation.

  Background:
    Given the default CharSet is in use

  Scenario: Default character set contains expected characters
    Then the CharSet includes a space character at index 0
    And the CharSet includes all uppercase letters A through Z
    And the CharSet includes digits 0 through 9
    And the CharSet includes punctuation: . , ! ? & # @ - ' : /

  Scenario: Default character set has a defined order
    Then the CharSet order is:
      | index | char  |
      | 0     | space |
      | 1     | A     |
      | 2     | B     |
      | ...   | ...   |
      | 26    | Z     |
      | 27    | 0     |
      | ...   | ...   |
      | 36    | 9     |

  Scenario: Characters not in the CharSet are rejected
    When a message contains a character not present in the CharSet
    Then that character is replaced with a space
    And no panic or error is raised

  Scenario: Consumer provides a custom CharSet
    Given a custom CharSet of "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789"
    When the board is configured with this CharSet
    Then only characters in the custom set are valid for display
    And flip animations cycle only through characters in the custom set

  Scenario: Custom CharSet must have at least 2 characters
    Given a custom CharSet with fewer than 2 characters
    Then configuration returns an error

  Scenario: Character lookup by index is O(1)
    Given any CharSet
    When a character is looked up by index
    Then the result is returned without iterating the full set

  Scenario: Distance between two characters is computed correctly
    Given the default CharSet
    When the distance from "A" to "F" is computed
    Then the distance is 5
    When the distance from "Z" to "A" is computed
    Then the distance wraps forward through the set
    And does not travel backwards
