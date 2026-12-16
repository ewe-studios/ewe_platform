Feature: Shell in the component gallery

  Scenario: Open Shell
    Given I have the component gallery open
    When I open Shell
    Then Rust and JavaScript quote boards share the same market
    And Render frequency, Native motion and Where the boundary is follow
    And the initial feed updates quotes every 50 milliseconds

  Scenario: Read the company and symbol pairs
    Given the market is visible
    When I read the company and symbol pairs
    Then Apple AAPL.US, NVIDIA NVDA.US, Microsoft MSFT.US, Tesla TSLA.US and Amazon AMZN.US appear first
    And Alphabet GOOGL.US, Meta META.US, Tencent 700.HK, Alibaba 9988.HK and HSBC 0005.HK follow

  Scenario: Compare each quote
    Given the boards show the same update
    When I compare each quote
    Then the last price, signed change, percentage, volume, direction and watched state match across both boards

  Scenario: Watch Apple
    Given the watchlist is empty
    When I watch Apple
    Then both boards mark only Apple and the watchlist gains AAPL.US once

  Scenario: Choose Watch all
    Given one quote is watched
    When I choose Watch all
    Then all ten symbols appear once and both boards agree

  Scenario: Choose Clear
    Given all quotes are watched
    When I choose Clear
    Then both boards clear their marks and Nothing on the watchlist appears

  Scenario: Pause the board
    Given quotes are moving
    When I pause the board
    Then the view stops updating and Resume replaces Pause

  Scenario: Choose Resume
    Given the board is paused
    When I choose Resume
    Then the board catches up to the live values

  Scenario: Choose Off
    Given the feed is active
    When I choose Off
    Then price changes stop

  Scenario: Choose Repaint only at 16 milliseconds
    Given the feed is off
    When I choose Repaint only at 16 milliseconds
    Then the frame count increases while prices stay unchanged

  Scenario: Choose Quotes at 16 milliseconds
    Given the feed is repainting
    When I choose Quotes at 16 milliseconds
    Then prices and update counters change again

  Scenario: Reload script
    Given a watchlist exists
    When I reload script
    Then the script view returns with the same watched symbols and current quote data

  Scenario: Reload motion
    Given the motion example is visible
    When I reload motion
    Then the motion restarts without clearing the watchlist

  Scenario: Change the motion mode
    Given the quote feed is active
    When I change the motion mode
    Then a check appears beside the chosen motion mode and the feed choice stays unchanged

  Scenario: Read the settled repaint counters
    Given Repaint only · 16 ms is selected and no other input changes the view
    When I observe the next complete reporting interval
    Then Frames drawn shows a positive rate while Script renders reads 0/s
    And the feed reads “the view is redrawn every 16 ms”
