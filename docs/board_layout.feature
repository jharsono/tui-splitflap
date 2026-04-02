Feature: Board Layout

  The FlapBoard computes its grid dimensions from the available terminal
  area at render time. Layout is dynamic and reflows on resize.

  Background:
    Given CellWidth::Normal (3 terminal columns per tile, 3 rows tall)
    And default padding of 1 column and 1 row on each side

  Scenario: Board fills available terminal area by default
    Given a terminal area of 80 columns by 24 rows
    And no max_rows or max_cols set
    When the board renders
    Then cols = floor((80 - 2) / 3) = 26
    And rows = floor((24 - 2) / 3) = 7

  Scenario: Board respects max_cols cap
    Given a terminal area of 120 columns by 30 rows
    And max_cols is set to 22
    When the board renders
    Then at most 22 columns of tiles are rendered
    And the board is horizontally centered in the remaining space

  Scenario: Board respects max_rows cap
    Given a terminal area of 80 columns by 40 rows
    And max_rows is set to 4
    When the board renders
    Then at most 4 rows of tiles are rendered
    And the board is vertically centered in the remaining space

  Scenario: Board reflows on terminal resize
    Given a board currently rendering at 26x7 tiles
    When the terminal is resized to 40 columns by 12 rows
    Then the board recomputes to the new tile dimensions on the next render
    And no explicit resize call is required

  Scenario: Terminal too small to render any tiles
    Given a terminal area smaller than one cell plus padding
    When the board renders
    Then nothing is drawn
    And no panic or error is raised

  Scenario: Compact cell width uses 1 column per tile
    Given CellWidth::Compact
    And a terminal area of 80 columns by 24 rows
    When the board renders
    Then cols = floor((80 - 2) / 1) = 78

  Scenario: Cell height is always 3 rows
    Given any CellWidth
    Then each tile occupies 3 terminal rows:
      | row | content                        |
      | 0   | top border / top half of glyph |
      | 1   | split-block animation row      |
      | 2   | bottom border / bottom half    |

  Scenario: Padding is applied before dimension computation
    Given horizontal padding of 4 (2 each side) and vertical padding of 2 (1 each side)
    And a terminal area of 80x24
    When the board renders
    Then usable width = 76, usable height = 22
    And tile dimensions are computed from those values

  Scenario: Message text is truncated to fit board columns
    Given a board with 10 tile columns
    And a message of 15 characters
    When the message is set
    Then only the first 10 characters are displayed
    And no error is raised for the remaining characters
