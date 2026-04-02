Feature: Flip Animation

  A FlapCell animates from one character to another using one of three
  FlipStyles. The animation is driven externally via tick(delta_ms) calls.

  # --- FlipStyle::Sequential ---

  Scenario: Sequential flip cycles through intermediate characters
    Given a FlapCell with FlipStyle::Sequential
    And the cell is transitioning from "A" to "F"
    When the animation progresses frame by frame
    Then the cell displays "B", then "C", then "D", then "E" in order
    And the cell finally lands on "F"

  Scenario: Sequential flip duration scales with character distance
    Given a FlapCell with FlipStyle::Sequential and flip_speed_ms of 80
    And cell A is transitioning from "A" to "B" (distance 1)
    And cell B is transitioning from "A" to "Z" (distance 25)
    Then cell A completes its animation faster than cell B

  Scenario: Sequential flip on identical characters does nothing
    Given a FlapCell with FlipStyle::Sequential
    And the cell is transitioning from "A" to "A"
    Then no animation frames are produced
    And the cell remains displaying "A"

  Scenario: Sequential flip wraps forward through the CharSet
    Given the default CharSet
    And a FlapCell transitioning from "Z" to "A"
    Then the flip cycles forward through "0", "1" ... "9", punctuation, space, "A"
    And does not animate backwards

  # --- FlipStyle::Mechanical ---

  Scenario: Mechanical flip shows split-block frames for a fixed count
    Given a FlapCell with FlipStyle::Mechanical { frames: 4 }
    And the cell is transitioning from "A" to "Z"
    When the animation plays
    Then exactly 4 intermediate frames are shown
    And each frame displays a split-block glyph (▀, ▄, or █) on the center row
    And the total duration equals flip_speed_ms regardless of character distance

  Scenario: Mechanical flip frame sequence
    Given a FlapCell with FlipStyle::Mechanical { frames: 4 }
    When the flip begins
    Then frame 1 shows the top half of the outgoing char with ▄ on the split row
    And frame 2 shows █ on the split row (full occlusion)
    And frame 3 shows ▀ on the split row with the bottom half of the incoming char
    And frame 4 shows the fully resolved incoming char

  Scenario: Mechanical flip duration is always constant
    Given a FlapCell with FlipStyle::Mechanical { frames: 4 } and flip_speed_ms of 80
    When cell A transitions from "A" to "B" (distance 1)
    And cell B transitions from "A" to "Z" (distance 25)
    Then both cells complete their animation in exactly 80ms

  # --- FlipStyle::Combined ---

  Scenario: Combined flip shows mechanical frames then sequential roll
    Given a FlapCell with FlipStyle::Combined { frames: 3 }
    And the cell is transitioning from "A" to "F"
    When the animation plays
    Then the first phase shows 3 mechanical split-block frames
    And the second phase cycles through "B", "C", "D", "E"
    And the cell finally lands on "F"

  Scenario: Combined flip feels heavier for distant characters
    Given a FlapCell with FlipStyle::Combined { frames: 3 } and flip_speed_ms of 80
    And cell A transitions from "A" to "B" (distance 1)
    And cell B transitions from "A" to "Z" (distance 25)
    Then both cells spend the same time on the mechanical phase
    And cell B spends more time on the sequential roll phase

  # --- General animation behavior ---

  Scenario: A cell that is not animating renders its current character
    Given a FlapCell that has completed its flip
    Then it renders its resolved character without any split-block glyphs

  Scenario: Flip progress is expressed as a normalized float
    Given any animating FlapCell
    Then flip_progress is always in the range [0.0, 1.0]
    And 0.0 means the flip has not started
    And 1.0 means the flip is complete

  Scenario: Ticking past completion clamps at done
    Given an animating FlapCell
    When tick() is called with a delta larger than the remaining animation time
    Then the cell completes and does not overshoot or panic
