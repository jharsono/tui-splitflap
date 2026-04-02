Feature: Application Modes

  The `flap` binary has two modes: Display and Edit. The board is always
  visible. Edit mode overlays a control panel without hiding the board.

  # ============================================================
  # DISPLAY MODE
  # ============================================================

  Background:
    Given the `flap` binary is running

  Scenario: Default mode on launch is Display
    When the application starts
    Then the board is shown full-screen in Display mode
    And no edit panel is visible

  Scenario: Single message via CLI argument
    Given the application is launched with --message "HELLO WORLD"
    When Display mode renders
    Then the board animates to and holds "HELLO WORLD"
    And no rotation timer is started

  Scenario: Message queue from TOML config rotates automatically
    Given a TOML config with 3 messages and their durations
    When Display mode renders
    Then the first message animates onto the board
    And after its duration elapses the board animates to the second message
    And the queue loops back to the first message after the last

  Scenario: Display mode key bindings
    Given Display mode is active
    When the user presses "e" or Tab
    Then the application transitions to Edit mode
    When the user presses "q" or Ctrl-C
    Then the application exits cleanly

  # ============================================================
  # EDIT MODE
  # ============================================================

  Scenario: Entering Edit mode shows a panel alongside the board
    Given Display mode is active
    When the user presses "e"
    Then an Edit panel slides in from the right or bottom
    And the board remains visible and continues animating

  Scenario: Edit panel shows the message queue
    Given a TOML config with 3 messages
    When Edit mode is active
    Then the panel lists all 3 messages with their text and duration
    And the currently-displaying message is highlighted

  Scenario: User can add a new message
    Given Edit mode is active
    When the user presses "a"
    Then a new blank message entry is created at the end of the queue
    And the cursor enters inline text editing for that entry

  Scenario: User can delete a message
    Given Edit mode is active and a message is selected
    When the user presses "d" or Delete
    Then the message is removed from the queue
    And the queue renumbers

  Scenario: User can reorder messages
    Given Edit mode is active and a message is selected
    When the user presses Ctrl-Up or Ctrl-Down
    Then the message moves up or down in the queue

  Scenario: Inline text editing
    Given a message entry is in edit mode
    Then the user can type freely to change the message text
    And pressing Enter confirms the edit
    And pressing Escape cancels and restores the previous text
    And the board live-previews the edited text as the user types

  Scenario: Per-message duration editing
    Given a message entry is selected in Edit mode
    When the user presses "t"
    Then an inline field appears to edit the display duration in seconds
    And only numeric input is accepted

  Scenario: Per-message color editing
    Given a message entry is selected in Edit mode
    When the user presses "c"
    Then a color picker or named color selector appears
    And the board previews the color change in real time

  Scenario: Per-message flip speed override
    Given a message entry is selected in Edit mode
    When the user presses "s"
    Then an inline field appears to set a flip_speed_ms override for that message
    And entering 0 removes the override and falls back to the global setting

  Scenario: Global settings panel
    Given Edit mode is active
    When the user presses "g"
    Then a global settings sub-panel opens showing:
      | setting        | description                        |
      | flip_style     | Sequential / Mechanical / Combined |
      | flip_speed_ms  | base flip duration                 |
      | stagger_ms     | delay between adjacent cells       |
      | cell_width     | Normal / Compact                   |

  Scenario: Edit mode key bindings summary
    Given Edit mode is active
    | key        | action                        |
    | a          | add new message               |
    | d / Delete | delete selected message       |
    | Enter      | edit selected message text    |
    | t          | edit duration                 |
    | c          | edit color                    |
    | s          | edit flip speed override      |
    | g          | open global settings          |
    | Ctrl-Up/Dn | reorder selected message      |
    | Esc        | exit Edit mode / cancel edit  |
    | q / Ctrl-C | quit application              |

  # ============================================================
  # CONFIGURATION
  # ============================================================

  Scenario: TOML config file is loaded from a default path
    Given no --config flag is passed
    When the application starts
    Then it looks for a config at ~/.config/flap/config.toml
    And if not found it starts with an empty queue and defaults

  Scenario: TOML config file path can be overridden
    Given the application is launched with --config /path/to/my.toml
    Then that file is loaded instead of the default path

  Scenario: CLI --message flag takes precedence over TOML queue
    Given a TOML config with a message queue
    And the application is launched with --message "OVERRIDE"
    When Display mode renders
    Then only "OVERRIDE" is shown
    And the TOML queue is ignored for this session

  Scenario: Config is saved on exit if changes were made in Edit mode
    Given the user made changes in Edit mode
    When the application exits
    Then the updated queue and settings are written back to the TOML config file

  Scenario: Config save is skipped if no changes were made
    Given the user opened Edit mode but made no changes
    When the application exits
    Then the TOML config file is not modified
