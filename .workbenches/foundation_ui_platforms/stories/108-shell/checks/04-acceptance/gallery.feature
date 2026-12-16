Feature: Shell in the component gallery

  Background:
    Given a fresh desktop session in Local or in-process Server mode

  Scenario: Open Shell
    Given I have the component gallery open
    When I open Shell
    Then Rust and JavaScript quote boards share the same market
    And Render frequency, Native motion · gpui-shell and Where the boundary is follow in order
    And no Activity or Events feed appears
    And the initial feed updates quotes every 50 milliseconds

  Scenario: Read the company and symbol pairs
    Given the market is visible
    When I read the company and symbol pairs
    Then Apple AAPL.US, NVIDIA NVDA.US, Microsoft MSFT.US, Tesla TSLA.US and Amazon AMZN.US appear first
    And Alphabet GOOGL.US, Meta META.US, Tencent 700.HK, Alibaba 9988.HK and HSBC 0005.HK follow

  Scenario: Compare each quote
    Given the boards show the same update
    When I compare each quote
    Then both boards show the same Last, signed percentage under Change, Volume, direction and watched state
    And the first tick shows AAPL.US 214.46 +0.08% 1,408 and TSLA.US 249.55 -0.11% 77
    And no separate amount column appears

  Scenario: Watch Apple
    Given the watchlist is empty
    When I watch Apple
    Then both boards show 1 / 10 watched and one dot beside AAPL.US

  Scenario: Choose Watch all
    Given one quote is watched
    When I choose Watch all
    Then both boards show 10 / 10 watched with one dot per row and Watch all disabled

  Scenario: Choose Clear
    Given all quotes are watched
    When I choose Clear
    Then both boards clear their marks and show Nothing on the watchlist with Clear disabled

  Scenario: Pause the board
    Given quotes are moving
    When I pause the board
    Then Resume replaces Pause only on that board
    And its tick and quotes stay fixed while the other board advances

  Scenario: Choose Resume
    Given the board is paused
    When I choose Resume
    Then Pause returns and the board matches the live tick and quotes before another tick

  Scenario: Choose Off
    Given the feed is active
    When I choose Off
    Then both ticks, prices and volumes stay fixed and the detail reads “nothing is driving the board”
    And the panel explains “No feed: hovering the script panel draws frames and runs no script.”

  Scenario: Choose Repaint only at 16 milliseconds
    Given the feed is off
    When I choose Repaint only at 16 milliseconds
    Then the frame count increases while prices stay unchanged

  Scenario: Choose Quotes at 16 milliseconds
    Given the feed is repainting
    When I choose Quotes at 16 milliseconds
    Then only Quotes · 16 ms is selected and the next tick arrives after 16 milliseconds
    And selecting it again keeps two boards and one feed

  Scenario: Reload script
    Given I watch Apple and stop the feed at tick 1
    And Summary shows “MSFT.US +0.08% · TSLA.US -0.11% · avg +0.02%”
    When I reload script
    Then the script summary clears and both boards keep Apple watched at tick 1

  Scenario: Reload motion
    Given I watch Apple and run Spring to LIVE TICK
    When I reload motion
    Then Transition ✓ and Run motion return with the card at OPEN and Apple still watched

  Scenario: Change the motion mode
    Given the quote feed is active
    When I change the motion mode
    Then only the chosen mode shows ✓ and neither the card nor feed changes

  Scenario: Read the settled repaint counters
    Given Repaint only · 16 ms is selected and no other input changes the view
    When I observe the next complete reporting interval
    Then Frames drawn shows a positive rate while Script renders reads 0/s
    And the feed reads “the view is redrawn every 16 ms”
