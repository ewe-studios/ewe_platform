# Rapid thumbnail selection

The [Gallery screenshot](gallery.png) shows the selection marker and main image.
The [slide screenshot](gallery-slide.png) shows an image change.
The layout stays the same.

The last click selects the final photo when several clicks arrive during one change.

```mermaid
sequenceDiagram
    participant User
    participant Gallery
    participant Store
    User->>Gallery: Select Forest
    Gallery->>Store: Start Forest immediately
    User->>Gallery: Select Coast
    Note over Gallery: Keep Coast
    User->>Gallery: Select Dunes
    Note over Gallery: Replace Coast with Dunes
    Store-->>Gallery: Forest completes
    Gallery->>Store: Start Dunes immediately
    Store-->>Gallery: Dunes completes
    Gallery-->>User: Show Dunes and mark its thumbnail
```

| First selection | Pending selection | Expected final image |
| --- | --- | --- |
| Forest | None | ![Forest](forest.jpg) |
| Forest | Coast | ![Coast](coast.jpg) |
| Forest | Coast, then Dunes | ![Dunes](dunes.jpg) |

```gherkin
Scenario: The last thumbnail click selects the saved image
  Given I see Coast
  When I click Forest
  And I click Coast and then Dunes before Forest finishes
  Then I see Dunes with its title and selection marker
  And I see no Busy error
  And I still see Dunes after I reload the Gallery
```
