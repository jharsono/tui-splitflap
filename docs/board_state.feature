Feature: Board State

  FlapBoardState owns all per-cell animation state. It is driven externally
  by the consumer's render loop via tick() and set_message(). The widget
  itself is stateless — it reads from FlapBoardState at render time.

  Background:
    Given a FlapBoardState initialized with a default FlapConfig

  # --- Tick ---

  Scenario: Tick advances all actively animating cells
    Given 3 cells are currently mid-flip
    When tick(delta_ms: 40) is called
    Then each animating cell's flip_progress advances proportionally
    And cells that are not animating are unchanged

  Scenario: Tick completes cells that reach progress 1.0
    Given a cell with 10ms remaining in its flip
    When tick(delta_ms: 50) is called
    Then that cell's flip_progress is clamped to 1.0
    And the cell's current_char is updated to to_char
    And the cell is marked as idle

  Scenario: Tick with zero delta is a no-op
    Given any board state
    When tick(delta_ms: 0) is called
    Then no cell state changes

  Scenario: Tick returns whether any cells are still animating
    Given some cells are animating and some are idle
    When tick() is called
    Then it returns true if any cells remain in-flight
    And returns false when all cells have settled

  # --- set_message ---

  Scenario: Setting a message queues flips for changed characters only
    Given the board currently displays "HELLO     "
    When set_message("WORLD     ") is called
    Then only cells whose character differs from the current display are queued for animation
    And cells already showing the correct character are not animated

  Scenario: Setting a message shorter than board width pads with spaces
    Given a board with 10 tile columns
    When set_message("HI") is called
    Then columns 0-1 animate to "H" and "I"
    And columns 2-9 animate to space

  Scenario: Interrupting a Sequential flip starts from the current display character
    Given cell 3 is mid-flip from "A" to "Z" using FlipStyle::Sequential
    And the cell's display character is currently "M"
    When set_message is called targeting "B" for column 3
    Then cell 3 begins a new Sequential flip from "M" to "B"
    And the CharSet distance is computed from "M" not from "A"
    And there is no visual snap back to "A"

  Scenario: Interrupting a Mechanical flip resolves to nearest logical character
    Given cell 3 is mid-flip from "A" to "Z" using FlipStyle::Mechanical { frames: 4 }
    And the cell is currently on frame 1 (early — closer to source)
    When set_message is called targeting "B" for column 3
    Then the cell resolves its display to "A" (the settled character)
    And begins a new flip from "A" to "B"

  Scenario: Interrupting a Mechanical flip past the midpoint resolves to target
    Given cell 3 is mid-flip from "A" to "Z" using FlipStyle::Mechanical { frames: 4 }
    And the cell is currently on frame 3 (late — closer to target)
    When set_message is called targeting "B" for column 3
    Then the cell resolves its display to "Z" (the in-flight target)
    And begins a new flip from "Z" to "B"

  Scenario: Interrupting a Combined flip during mechanical phase resolves like Mechanical
    Given cell 3 is mid-flip using FlipStyle::Combined { frames: 3 }
    And the cell is still in the mechanical phase
    When set_message is called for column 3
    Then the cell resolves to nearest logical character (settled or target)
    And begins a new flip from that resolved character

  Scenario: Interrupting a Combined flip during sequential phase starts from display
    Given cell 3 is mid-flip using FlipStyle::Combined { frames: 3 }
    And the cell has passed into the sequential roll phase
    And the cell's display character is currently "D"
    When set_message is called targeting "B" for column 3
    Then the cell begins a new flip from "D" directly
    And no mechanical phase resolution is needed

  Scenario: Stagger delay offsets when each cell begins its flip
    Given stagger_ms is set to 20
    And a message with 5 changed characters
    When set_message is called
    Then column 0 begins flipping at t=0ms
    And column 1 begins flipping at t=20ms
    And column 2 begins flipping at t=40ms
    And column 3 begins flipping at t=60ms
    And column 4 begins flipping at t=80ms

  Scenario: Stagger of 0 means all cells begin simultaneously
    Given stagger_ms is set to 0
    And a message with multiple changed characters
    When set_message is called
    Then all cells begin their flip on the same tick

  # --- Multi-row boards ---

  Scenario: Multi-row board maps message rows to cell rows
    Given a board with 2 rows and 10 columns
    And a FlapMessage with row 0 text "DEPARTING " and row 1 text "GATE 7B   "
    When set_message is called
    Then row 0 cells animate to "DEPARTING "
    And row 1 cells animate to "GATE 7B   "

  Scenario: Rows animate independently
    Given a 2-row board
    When row 0 completes its flip and row 1 is still animating
    Then row 0 renders its settled characters
    And row 1 continues to animate without interference

  # --- State reset ---

  Scenario: Resetting state clears all cells to space immediately
    Given a board displaying "HELLO WORLD"
    When reset() is called
    Then all cells immediately display space
    And no animation plays
    And all flip_progress values are 0.0
