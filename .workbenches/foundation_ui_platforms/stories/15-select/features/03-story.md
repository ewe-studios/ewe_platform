# Select gallery example

## Context

The Kit gallery registers [SelectStory](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/gallery.rs#L126) as the dedicated panel.

[Source evidence](../research/01-source.md)

[Kit visual references](../research/01-source.md#reference-images)

<!-- kit-reference-start -->
## Kit reference for Select

[Measurements and appearance](../checks/04-acceptance/visuals.md) · [Actions and outcomes](#scenarios) · [Source notes](../research/01-source.md)

Use the original Kit gallery at revision `18cbaf6b64be0cc9d06115526bec6abb172bd21d`.
The story source is `crates/story/src/stories/select_story.rs`.

Page title — **Select**

Page description — “Displays a list of options for the user to pick from—triggered by a button.”

### Section text in the Kit story

| Heading | Description |
| --- | --- |
| Search and clear | Search options and clear the value. |
| Menu width | Set trigger and menu widths independently. |
| Disabled | Keep the selected value visible. |
| Title prefix | Prefix the selected value. |
| Menu height | Limit the popup height. |
| Search | Filter options from the popup. |
| Empty | Render a custom empty state. |
| Custom appearance | Compose an appearance-free select with another control. |
| Values | Read selected values from state. |

### Local Kit artwork

Open the original vector files to inspect each outline. The control sets the final size and color.

[Search](../../../design/kit-icons/search.svg)

<details>
<summary>Original drawings at a common scale</summary>

Each preview uses 24 pixels. Use the section measurements for the final size and the screenshot for color.

| Drawing | Kit name | Original grid | Stroke width in grid units |
| --- | --- | --- | --- |
| <img src="../../../design/kit-icons/search.svg" width="24" height="24" alt="Search"> | Search | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/check.svg" width="24" height="24" alt="Check"> | Check | 24 × 24 | 2 |
| <img src="../../../design/kit-icons/inbox.svg" width="24" height="24" alt="Inbox"> | Inbox | 24 × 24 | 2 |

</details>

### Original Kit image measurements

Read coordinates in pixels from the top left of each image.
Each row number marks a thin horizontal line across the central 827 pixels of the detail area.
A line can separate sections or rows within a section. The image identifies its purpose.

| Original image | Width × height | Horizontal lines from top to bottom |
| --- | --- | --- |
| [light/60-select.jpg](../../../design/explorer-review/reference/light/60-select.jpg) | 1141 × 1399 | 243, 308, 400, 465, 557, 622, 714, 779, 871, 936, 1028, 1093, 1185, 1250, 1342 |
| [light/60-select-page2.jpg](../../../design/explorer-review/reference/light/60-select-page2.jpg) | 1141 × 1399 | 158, 223, 315, 380, 472, 537, 629, 694, 786, 851, 943, 1026, 1118, 1329 |

<details>
<summary>Text positions in the original Kit images</summary>

Measure from the top left of each image in pixels. Width and height describe the visible letters.
Use the section measurements for the surrounding controls and their hit areas.
These approximate bounds use matching readings from Vision and Tesseract. Each label also matches the Kit source.
The table omits uncertain readings. Repeated rows identify separate occurrences.

[Light · 60-select](../../../design/explorer-review/reference/light/60-select.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Select | 272 | 61 | 67 | 18 |
| Search and clear | 272 | 196 | 121 | 12 |
| Search options and clear the value. | 272 | 219 | 194 | 11 |
| Menu width | 272 | 352 | 83 | 13 |
| Set trigger and menu widths independently. | 272 | 376 | 245 | 11 |
| Disabled | 272 | 510 | 61 | 12 |
| Keep the selected value visible. | 272 | 533 | 173 | 11 |
| Title prefix | 272 | 667 | 75 | 15 |
| Prefix the selected value. | 272 | 690 | 138 | 9 |
| Menu height | 272 | 824 | 89 | 15 |
| Limit the popup height. | 272 | 838 | 126 | 28 |
| Search | 272 | 981 | 49 | 12 |
| Filter options from the popup. | 272 | 1004 | 163 | 11 |
| Language | 570 | 1056 | 62 | 13 |
| Empty | 272 | 1138 | 45 | 15 |
| Render a custom empty state. | 272 | 1161 | 168 | 11 |
| Custom appearance | 272 | 1295 | 145 | 15 |
| Compose an appearance-free select with another control. | 272 | 1318 | 321 | 11 |

[Light · 60-select-page2](../../../design/explorer-review/reference/light/60-select-page2.jpg)

| Visible text | Left | Top | Width | Height |
| --- | ---: | ---: | ---: | ---: |
| Select | 272 | 61 | 67 | 18 |
| Title prefix | 272 | 267 | 75 | 16 |
| Prefix the selected value. | 272 | 291 | 141 | 9 |
| Menu height | 272 | 424 | 89 | 16 |
| Limit the popup height. | 272 | 439 | 126 | 28 |
| Search | 272 | 582 | 49 | 12 |
| Filter options from the popup. | 272 | 605 | 163 | 11 |
| Language | 570 | 657 | 62 | 13 |
| Empty | 272 | 739 | 45 | 15 |
| Render a custom empty state. | 272 | 762 | 168 | 11 |
| Custom appearance | 272 | 896 | 145 | 15 |
| Compose an appearance-free select with another control. | 272 | 919 | 325 | 11 |
| Values | 272 | 1071 | 46 | 12 |
| Read selected values from state. | 272 | 1094 | 183 | 9 |
| This is other text. | 621 | 1293 | 124 | 13 |

</details>

### Keyboard commands by focus context

A command applies while its control has focus and the action is available.
Kit can assign different actions to the same key in different contexts.
Read each source location from the Kit `crates` directory.

| Key combination | Kit action | Desktop | Source location |
| --- | --- | --- | --- |
| `space` | Confirm | Shared | `base/src/select.rs#L18` |
| `up` | Select Up | Shared | `base/src/select.rs#L23` |
| `down` | Select Down | Shared | `base/src/select.rs#L24` |
| `enter` | Confirm | Shared | `base/src/select.rs#L25` |
| `escape` | Cancel | Shared | `base/src/select.rs#L35` |

### Clear the country without losing the fruit

Search and clear uses a 280-pixel country trigger. Group countries by their first letter. Its search prompt reads “Search…”.
Menu width uses a Search symbol on a 280-pixel fruit trigger. The popup spans 400 pixels. Its options include Apple, Orange, Banana, Grape, Pineapple, Watermelon and Avocado.

[See the scenarios for Clearing the country leaves the selected fruit in place](#scenario-reference-1).

### Open Select from the gallery

[Gallery controls and keyboard behavior](../../98-welcome/features/03-story.md#gallery-navigation-and-search) · [Selected page](../../../design/explorer-review/reference/light/60-select.jpg)

The desktop sidebar places **Select** at position 60, counting Introduction as the first page.
The filter `sel` returns Carousel, Select in that order. Initially it opens Carousel.

[See the scenarios for The exact Select title opens the selection gallery](#scenario-reference-2).

### Position the open dropdown

The default popup leaves six pixels between the trigger and the surface. It starts eight pixels above its final position.
It moves down and fades in over 150 milliseconds. Motion slows near the end. The shadow becomes visible after the surface starts to appear.
Closing removes the surface immediately. Reduced motion shows the final position on the first frame.

Kit sources under `crates` — `component/src/searchable_list/state.rs`, `component/src/popover.rs`.

### Search by the visible value

The [complete country values](#country-values-in-display-order) preserve Kit spelling and consecutive groups.
The first A contains Afghanistan. Åland Islands follows under Å. A second A begins with Albania.
The ninth item in that second A group is Argentina. Show Argentina (AR) and retain the code AR.
Match names without regard to case. Use the code for the selected value.
The Language list offers Rust, Go, C++ and JavaScript in order.

[See the scenarios for Select searches and saved values stay within their fields](#scenario-reference-3).

The exact long fruit title reads “Watermelon & This is a long long long long long long long long long title”.
Kit sources — `crates/story/src/fixtures/countries.json` and `crates/story/src/stories/select_story.rs`.

#### Country values in display order

<details>
<summary>All 242 country choices</summary>

| Group | Name and code |
| --- | --- |
| A | Afghanistan (AF) |
| Å | Åland Islands (AX) |
| A | Albania (AL) |
| A | Algeria (DZ) |
| A | American Samoa (AS) |
| A | AndorrA (AD) |
| A | Angola (AO) |
| A | Anguilla (AI) |
| A | Antarctica (AQ) |
| A | Antigua and Barbuda (AG) |
| A | Argentina (AR) |
| A | Armenia (AM) |
| A | Aruba (AW) |
| A | Australia (AU) |
| A | Austria (AT) |
| A | Azerbaijan (AZ) |
| B | Bahamas (BS) |
| B | Bahrain (BH) |
| B | Bangladesh (BD) |
| B | Barbados (BB) |
| B | Belarus (BY) |
| B | Belgium (BE) |
| B | Belize (BZ) |
| B | Benin (BJ) |
| B | Bermuda (BM) |
| B | Bhutan (BT) |
| B | Bolivia (BO) |
| B | Bosnia and Herzegovina (BA) |
| B | Botswana (BW) |
| B | Bouvet Island (BV) |
| B | Brazil (BR) |
| B | British Indian Ocean Territory (IO) |
| B | Brunei Darussalam (BN) |
| B | Bulgaria (BG) |
| B | Burkina Faso (BF) |
| B | Burundi (BI) |
| C | Cambodia (KH) |
| C | Cameroon (CM) |
| C | Canada (CA) |
| C | Cape Verde (CV) |
| C | Cayman Islands (KY) |
| C | Central African Republic (CF) |
| C | Chad (TD) |
| C | Chile (CL) |
| C | China (CN) |
| C | Christmas Island (CX) |
| C | Cocos (Keeling) Islands (CC) |
| C | Colombia (CO) |
| C | Comoros (KM) |
| C | Congo (CG) |
| C | Congo, The Democratic Republic of the (CD) |
| C | Cook Islands (CK) |
| C | Costa Rica (CR) |
| C | Cote D'Ivoire (CI) |
| C | Croatia (HR) |
| C | Cuba (CU) |
| C | Cyprus (CY) |
| C | Czech Republic (CZ) |
| D | Denmark (DK) |
| D | Djibouti (DJ) |
| D | Dominica (DM) |
| D | Dominican Republic (DO) |
| E | Ecuador (EC) |
| E | Egypt (EG) |
| E | El Salvador (SV) |
| E | Equatorial Guinea (GQ) |
| E | Eritrea (ER) |
| E | Estonia (EE) |
| E | Ethiopia (ET) |
| F | Falkland Islands (Malvinas) (FK) |
| F | Faroe Islands (FO) |
| F | Fiji (FJ) |
| F | Finland (FI) |
| F | France (FR) |
| F | French Guiana (GF) |
| F | French Polynesia (PF) |
| F | French Southern Territories (TF) |
| G | Gabon (GA) |
| G | Gambia (GM) |
| G | Georgia (GE) |
| G | Germany (DE) |
| G | Ghana (GH) |
| G | Gibraltar (GI) |
| G | Greece (GR) |
| G | Greenland (GL) |
| G | Grenada (GD) |
| G | Guadeloupe (GP) |
| G | Guam (GU) |
| G | Guatemala (GT) |
| G | Guernsey (GG) |
| G | Guinea (GN) |
| G | Guinea-Bissau (GW) |
| G | Guyana (GY) |
| H | Haiti (HT) |
| H | Heard Island and Mcdonald Islands (HM) |
| H | Holy See (Vatican City State) (VA) |
| H | Honduras (HN) |
| H | Hong Kong (HK) |
| H | Hungary (HU) |
| I | Iceland (IS) |
| I | India (IN) |
| I | Indonesia (ID) |
| I | Iran, Islamic Republic Of (IR) |
| I | Iraq (IQ) |
| I | Ireland (IE) |
| I | Isle of Man (IM) |
| I | Israel (IL) |
| I | Italy (IT) |
| J | Jamaica (JM) |
| J | Japan (JP) |
| J | Jersey (JE) |
| J | Jordan (JO) |
| K | Kazakhstan (KZ) |
| K | Kenya (KE) |
| K | Kiribati (KI) |
| K | Korea, Democratic People'S Republic of (KP) |
| K | Korea, Republic of (KR) |
| K | Kuwait (KW) |
| K | Kyrgyzstan (KG) |
| L | Lao People'S Democratic Republic (LA) |
| L | Latvia (LV) |
| L | Lebanon (LB) |
| L | Lesotho (LS) |
| L | Liberia (LR) |
| L | Libyan Arab Jamahiriya (LY) |
| L | Liechtenstein (LI) |
| L | Lithuania (LT) |
| L | Luxembourg (LU) |
| M | Macao (MO) |
| M | Macedonia, The Former Yugoslav Republic of (MK) |
| M | Madagascar (MG) |
| M | Malawi (MW) |
| M | Malaysia (MY) |
| M | Maldives (MV) |
| M | Mali (ML) |
| M | Malta (MT) |
| M | Marshall Islands (MH) |
| M | Martinique (MQ) |
| M | Mauritania (MR) |
| M | Mauritius (MU) |
| M | Mayotte (YT) |
| M | Mexico (MX) |
| M | Micronesia, Federated States of (FM) |
| M | Moldova, Republic of (MD) |
| M | Monaco (MC) |
| M | Mongolia (MN) |
| M | Montserrat (MS) |
| M | Morocco (MA) |
| M | Mozambique (MZ) |
| M | Myanmar (MM) |
| N | Namibia (NA) |
| N | Nauru (NR) |
| N | Nepal (NP) |
| N | Netherlands (NL) |
| N | Netherlands Antilles (AN) |
| N | New Caledonia (NC) |
| N | New Zealand (NZ) |
| N | Nicaragua (NI) |
| N | Niger (NE) |
| N | Nigeria (NG) |
| N | Niue (NU) |
| N | Norfolk Island (NF) |
| N | Northern Mariana Islands (MP) |
| N | Norway (NO) |
| O | Oman (OM) |
| P | Pakistan (PK) |
| P | Palau (PW) |
| P | Palestinian Territory, Occupied (PS) |
| P | Panama (PA) |
| P | Papua New Guinea (PG) |
| P | Paraguay (PY) |
| P | Peru (PE) |
| P | Philippines (PH) |
| P | Pitcairn (PN) |
| P | Poland (PL) |
| P | Portugal (PT) |
| P | Puerto Rico (PR) |
| Q | Qatar (QA) |
| R | Reunion (RE) |
| R | Romania (RO) |
| R | Russian Federation (RU) |
| R | RWANDA (RW) |
| S | Saint Helena (SH) |
| S | Saint Kitts and Nevis (KN) |
| S | Saint Lucia (LC) |
| S | Saint Pierre and Miquelon (PM) |
| S | Saint Vincent and the Grenadines (VC) |
| S | Samoa (WS) |
| S | San Marino (SM) |
| S | Sao Tome and Principe (ST) |
| S | Saudi Arabia (SA) |
| S | Senegal (SN) |
| S | Serbia and Montenegro (CS) |
| S | Seychelles (SC) |
| S | Sierra Leone (SL) |
| S | Singapore (SG) |
| S | Slovakia (SK) |
| S | Slovenia (SI) |
| S | Solomon Islands (SB) |
| S | Somalia (SO) |
| S | South Africa (ZA) |
| S | South Georgia and the South Sandwich Islands (GS) |
| S | Spain (ES) |
| S | Sri Lanka (LK) |
| S | Sudan (SD) |
| S | Suriname (SR) |
| S | Svalbard and Jan Mayen (SJ) |
| S | Swaziland (SZ) |
| S | Sweden (SE) |
| S | Switzerland (CH) |
| S | Syrian Arab Republic (SY) |
| T | Tajikistan (TJ) |
| T | Tanzania, United Republic of (TZ) |
| T | Thailand (TH) |
| T | Timor-Leste (TL) |
| T | Togo (TG) |
| T | Tokelau (TK) |
| T | Tonga (TO) |
| T | Trinidad and Tobago (TT) |
| T | Tunisia (TN) |
| T | Turkey (TR) |
| T | Turkmenistan (TM) |
| T | Turks and Caicos Islands (TC) |
| T | Tuvalu (TV) |
| U | Uganda (UG) |
| U | Ukraine (UA) |
| U | United Arab Emirates (AE) |
| U | United Kingdom (GB) |
| U | United States (US) |
| U | United States Minor Outlying Islands (UM) |
| U | Uruguay (UY) |
| U | Uzbekistan (UZ) |
| V | Vanuatu (VU) |
| V | Venezuela (VE) |
| V | Viet Nam (VN) |
| V | Virgin Islands, British (VG) |
| V | Virgin Islands, U.S. (VI) |
| W | Wallis and Futuna (WF) |
| W | Western Sahara (EH) |
| Y | Yemen (YE) |
| Z | Zambia (ZM) |
| Z | Zimbabwe (ZW) |

</details>

### Symbols by state

Show [Check](../../../design/kit-icons/check.svg) for a selected option. The default empty list uses [Inbox](../../../design/kit-icons/inbox.svg). Preserve custom empty content where the example supplies it.

Kit source under `crates/component/src` — `searchable_list/item.rs`, `select.rs`, `combobox.rs`.

### Live Kit observation on Mac

At Medium, Argentina has a separate Clear action. Two controls read “Please select”. The second one is disabled.
Two successive controls read “UI: GPUI”. Programming language has the value “Language”.
Another “Please select” precedes the country code CN, the empty “Your phone number” field and Send.


### Two distinct Clear actions

[See the scenarios for Country clearing and gallery filtering act on separate targets](#scenario-reference-4).


### Compare four sizes with the same choices

Use the [upper examples](../../../design/explorer-review/reference/light/60-select.jpg) and [lower examples](../../../design/explorer-review/reference/light/60-select-page2.jpg) for the initial Medium state.
The live Mac measurements below use a 953 × 1038 window. The page starts at its upper scroll limit.
All regular triggers span x 464–743. The first panel starts at y 243. Its field starts at y 260.
Size and Options share one 24-pixel toolbar at y 152. Only the current size has a check.

| Size | Field height | First panel height | Fruit field top | Distance between field tops |
| --- | ---: | ---: | ---: | ---: |
| XSmall | 20 | 54 | 405 | 145 |
| Small | 24 | 58 | 409 | 149 |
| Medium | 32 | 66 | 417 | 157 |
| Large | 44 | 78 | 429 | 169 |

[See the scenarios for Field sizing also applies to inactive selects](#scenario-reference-5).

### Navigate lists of different dimensions

At Medium the fruit trigger spans y 417–448. Its open list spans approximately x 463–864 and y 454–713.
The 400-pixel menu extends 120 pixels beyond the field on the right. The search row ends at y 487.
Read Apple, Orange, Banana, Grape, Pineapple, the long Watermelon title and Avocado at 31-pixel intervals.
Kit `select_story.rs` supplies “Watermelon & This is a long long long long long long long long long title”.
Clip the sixth label with an ellipsis. Keep Avocado on its own row.

Both framework menus use GPUI, Iced, egui, Makepad, Slint, QT, ImGui, Cocoa and WinUI in that order.
The shorter popup has 96 pixels inside its border. At the upper scroll limit its outer edges reach y 925 and 1022.

[See the scenarios for Fruit and framework menus keep independent choices](#scenario-reference-6).

### Separate empty results, phone codes and reported values

At the lower scroll limit the Medium language field starts at y 285. Empty starts at y 442.
Custom appearance has one 280 × 50 border at (464, 599). The prefix occupies the left 140 pixels.
Its five rows read CN, US, HK, JP and KR. The menu stays under the prefix. Send stays on the right.
The full phone placeholder reads “Your phone number”. At this width the visible text starts with “Your” and clips.

[See the scenarios for Select lists report empty results and keep their choices separate](#scenario-reference-7).

The Values panel spans y 757–968. Center the five lines as one left-aligned block with 38 pixels between lines.
The first line moves from x 515 to x 493 when JavaScript becomes the longest entry.


### Read the open country list

Open Search and clear with Argentina selected. The field retains “Argentina (AR)” and the clear cross.
The menu aligns with both field edges. A magnifier precedes “Search…”.
The muted A heading precedes Albania. The last fully visible row reads “Argentina” with a check at the right.
Only the field includes the country code. The open menu overlaps the following examples.
This frame shows an earlier choice of Iced in Title prefix.

![Argentina has the only visible check. The field includes the code.](../../../design/explorer-review/reference/states/60-select-country.jpg)

<!-- kit-reference-end -->

## Scenarios

<!-- gallery-cases-start -->

```gherkin
Feature: Select in the component gallery

  Rule: Search and clear, Menu width, Disabled, Title prefix and Menu height precede Search

    Scenario: Open Select
      Given I have the component gallery open
      When I open Select
      Then Search and clear, Menu width, Disabled, Title prefix and Menu height precede Search
      And Empty, Custom appearance and Values follow
      And Country, fruit, UI and Language have separate value reports

  Rule: Only Japan appears under J and the trigger still reads Argentina (AR)

    Scenario: Search for Japan
      Given the country menu is open
      And the empty query shows “Search…” before I type
      When I search for Japan
      Then only Japan appears under J and the trigger still reads Argentina (AR)
      And Values still shows Country: Some("AR")

  Rule: Please select and ChevronDown replace Japan (JP) and Close

    Scenario: Use Clear
      Given Japan and Orange are selected
      When I use Clear
      Then Please select and ChevronDown replace Japan (JP) and Close
      And Values shows Country: None and fruit: Some("Orange")

  Rule: Apple, Orange, Banana, Grape, Pineapple, the long Watermelon entry and Avocado appear in order

    Scenario: Read the fruit order
      Given the fruit menu is open
      When I read the fruit order
      Then Apple, Orange, Banana, Grape, Pineapple, the long Watermelon entry and Avocado appear in order

  Rule: Its label stays within the trigger and the fruit report retains the full title

    Scenario: Choose the long Watermelon entry
      Given the fruit trigger is 280 logical pixels wide and its menu is 400 logical pixels wide
      When I choose the long Watermelon entry
      Then its label stays within the trigger and the fruit report retains the full title
      And the title reads “Watermelon & This is a long long long long long long long long long title”

  Rule: The trigger reads UI: Slint and Values shows UI: Some("Slint")

    Scenario: Choose Slint
      Given the UI choices are visible
      When I choose Slint
      Then the trigger reads UI: Slint and Values shows UI: Some("Slint")
      And the UI value report matches without changing Language

  Rule: The choices scroll inside the popup while the trigger remains in place

    Scenario: Scroll to its final option
      Given the menu has limited height
      When I scroll to its final option
      Then the choices scroll inside the popup while the trigger remains in place

  Rule: Rust remains and Go, C++ and JavaScript disappear

    Scenario: Search for Rust
      Given the language menu is open
      When I search for Rust
      Then Rust remains and Go, C++ and JavaScript disappear
      And Language: None stays in Values until confirmation

  Rule: The closed trigger reads Language: Rust and Values shows Language: Some("Rust")

    Scenario: Confirm the language
      Given Rust is the only result
      When I confirm the language
      Then the closed trigger reads Language: Rust and Values shows Language: Some("Rust")

  Rule: No Data appears without a selectable result

    Scenario: Open Empty
      Given the empty example is closed
      When I open Empty
      Then No Data appears without a selectable result

  Rule: The unframed region shows JP beside 123456 and Send

    Scenario: Choose a dialing region
      Given the phone control shows CN and contains 123456
      When I change CN to JP
      Then the unframed region shows JP beside 123456 and Send

  Rule: The country, fruit, prefix, height, search and Empty controls reject changes and retain their values

    Scenario: Enable Disabled
      Given Argentina and Orange are selected
      When I enable Disabled
      Then the country, fruit, prefix, height, search and Empty controls reject changes and retain their values

  Rule: Compare the visible headings and descriptions. The headings and descriptions match the gallery text

    Scenario: Compare the visible headings and descriptions
      Given the gallery example is open in English
      When I read the descriptions below their headings
      Then each heading has this text
        | Heading | Description |
        | Page | Displays a list of options for the user to pick from—triggered by a button. |
        | Search and clear | Search options and clear the value. |
        | Menu width | Set trigger and menu widths independently. |
        | Disabled | Keep the selected value visible. |
        | Title prefix | Prefix the selected value. |
        | Menu height | Limit the popup height. |
        | Search | Filter options from the popup. |
        | Empty | Render a custom empty state. |
        | Custom appearance | Compose an appearance-free select with another control. |
        | Values | Read selected values from state. |

  Rule: No choices open and the trigger stays empty

    Scenario: Activate its empty trigger
      Given the separate Disabled example is visible
      When I activate its empty trigger
      Then no choices open and the trigger stays empty

  Rule: CN, US, HK, JP and KR appear in order without calling codes

    Scenario: Open the region list
      Given the phone field contains a number
      When I open the region list
      Then CN, US, HK, JP and KR appear in order without calling codes

  Rule: Country: Some("AR") precedes fruit: None

    Scenario: Inspect Values before choosing a new option
      Given Select has just opened
      When I read Values from top to bottom
      Then Country: Some("AR") precedes fruit: None
      And UI: Some("GPUI") precedes Language: None
      And the final line reads “This is other text.”
      And the empty phone input uses the prompt “Your phone number” within its available width

  Rule: GPUI, Iced, egui, Makepad, Slint, QT, ImGui, Cocoa and WinUI appear in order

    Scenario: Read the Title prefix choices
      Given Title prefix shows UI: GPUI
      When I open Title prefix
      Then GPUI, Iced, egui, Makepad, Slint, QT, ImGui, Cocoa and WinUI appear in order

  Rule: The scrollable menu contains GPUI, Iced, egui, Makepad, Slint, QT, ImGui, Cocoa and WinUI in order

    Scenario: Read the limited menu
      Given Menu height shows UI: GPUI
      When I open Menu height
      Then the scrollable menu contains GPUI, Iced, egui, Makepad, Slint, QT, ImGui, Cocoa and WinUI in order
      And the menu height limit is six times the root font size

  Rule: Menu height reads UI: Cocoa while Title prefix still reads UI: GPUI

    Scenario: Change the limited menu independently
      Given Title prefix and Menu height both show UI: GPUI
      When I choose Cocoa in Menu height
      Then Menu height reads UI: Cocoa while Title prefix still reads UI: GPUI
      And Values still shows UI: Some("GPUI")

  Rule: The trigger reads Japan (JP) and Values shows Country: Some("JP")

    Scenario: Confirm the country search result
      Given Japan is the only matching row
      When I choose Japan
      Then the trigger reads Japan (JP) and Values shows Country: Some("JP")
```

<!-- gallery-cases-end -->

```gherkin
Feature: Select gallery example

  Rule: The popup closes and the trigger shows Language: Rust

    Scenario: Confirm Rust
      Given the Language example is open with Go selected
      When I confirm Rust
      Then the popup closes and the trigger shows Language: Rust
```

<a id="scenario-reference-1"></a>

### Kit reference – Clearing the country leaves the selected fruit in place

```gherkin
Rule: Clearing the country leaves the selected fruit in place
Scenario: Clear the country without losing the fruit
  Given I choose Banana under Menu width and select a country under Search and clear
  When I clear the country
  Then the country trigger loses its selection
  And the fruit trigger still reads Banana
```

<a id="scenario-reference-2"></a>

### Kit reference – The exact Select title opens the selection gallery

```gherkin
Rule: The exact Select title opens the selection gallery
Scenario: Choose Select among matching titles
  Given the sidebar search contains "sel"
  When I choose the row named "Select"
  Then the highlighted row, heading and status name all read "Select"
  And the sidebar search still contains "sel"
  And the body shows the Select example
```

<a id="scenario-reference-3"></a>

### Kit reference – Select searches and saved values stay within their fields

```gherkin
Rule: Select searches and saved values stay within their fields
Scenario: Find two fruits that share a word
  Given I open Menu width
  When I search for "APPLE"
  Then Apple precedes Pineapple
  And the other five fruits disappear
  And the popup keeps its 400-pixel width

Scenario: Keep a country value separate from the language search
  Given the initial country is Argentina (AR)
  When I search for "script" under Language
  Then JavaScript is the only match
  And the country still reads Argentina (AR)
```

<a id="scenario-reference-4"></a>

### Kit reference – Country clearing and gallery filtering act on separate targets

```gherkin
Rule: Country clearing and gallery filtering act on separate targets
Scenario: Clear a country without leaving Select
  Given the gallery search contains "Select"
  And the first country shows Argentina
  When I click Clear beside Argentina
  Then the first country shows "Please select"
  And the country Clear action disappears
  And the phone prefix remains CN
  And the gallery search still contains "Select"

Scenario: Clear the gallery filter
  Given the gallery search contains "Select"
  When I click Clear in the gallery search
  Then Introduction becomes the selected page
  And the complete list of pages returns
```

<a id="scenario-reference-5"></a>

### Kit reference – Field sizing also applies to inactive selects

```gherkin
Rule: Field sizing also applies to inactive selects
Scenario: Resize the inactive fields
  Given Options has Disabled checked with Argentina and Pineapple selected
  When I change Size from Medium to Large
  Then the first two controls grow to 44 pixels high
  And Argentina (AR) keeps its dim clear cross
  And Pineapple keeps its dim magnifier
  And the fruit field starts 12 pixels lower

Scenario: Restore the regular fields
  Given Options has Disabled checked
  When I clear Disabled in Options
  Then the country, fruit, both framework fields, Search and Empty become active
  And the separate Disabled field stays pale and inactive with Please select
  And all previous choices remain visible
```

<a id="scenario-reference-6"></a>

### Kit reference – Fruit and framework menus keep independent choices

```gherkin
Rule: Fruit and framework menus keep independent choices
Scenario: Choose the second fruit match
  Given APPLE shows Apple and Pineapple in Menu width
  And I move down once from Apple
  When I press Return
  Then the list closes and the focused field reads Pineapple
  And the magnifier remains at the right edge

Scenario: Reach the last framework in the short menu
  Given Menu height shows GPUI checked above Iced and egui
  When I press Up once
  Then the menu scrolls to ImGui, Cocoa and WinUI
  And WinUI has the highlight beside the bottom of the scrollbar
  And the trigger still reads UI: GPUI

Scenario: Confirm the second framework independently
  Given Title prefix shows UI: Iced
  And Menu height highlights WinUI
  When I press Return
  Then Menu height shows UI: WinUI
  And Title prefix keeps UI: Iced
  And Values still shows UI: Some("Iced")
```

<a id="scenario-reference-7"></a>

### Kit reference – Select lists report empty results and keep their choices separate

```gherkin
Rule: Select lists report empty results and keep their choices separate
Scenario: Search for an absent language
  Given Search shows Language
  When I type xyz in its popup
  Then the search row shows the magnifier, xyz and a clear cross
  And the empty area centers a gray inbox at approximately (604, 394)
  And Values keeps Language: None

Scenario: Open an empty list with its own message
  Given the Empty field reads Please select
  When I open it
  Then the popup centers No Data at approximately (604, 529)
  And there is no search row or inbox

Scenario: Change the phone prefix while regular fields are disabled
  Given the phone prefix is HK and the input reads 42
  And Disabled is checked in Options
  When I choose JP from the phone prefix list
  Then the prefix reads JP beside 42
  And the country selector stays disabled on Argentina (AR)

Scenario: Read all reported choices in order
  Given I chose Argentina, Pineapple and Iced in the first three enabled fields
  And Menu height shows WinUI
  And script matches only JavaScript under Search
  When I confirm JavaScript
  Then the trigger reads Language: JavaScript
  And Values shows the following lines in order
    | line                       |
    | Country: Some("AR")        |
    | fruit: Some("Pineapple")   |
    | UI: Some("Iced")           |
    | Language: Some("JavaScript") |
    | This is other text.        |
```

## Verbs (actions)

I confirm Rust.

## Scope

Use a gallery fixture with the reference example. The gallery owns its route and example state.

## Laws

When I confirm Rust, the popup closes and the trigger shows Language: Rust.

## Invariants

The trigger value and the selected row agree after confirmation.

## Kit sections and images

[Section measurements, icon positions and manual checks](../checks/04-acceptance/visuals.md)

[Detailed acceptance scenarios](#scenarios) · [Kit source and images](../checks/04-acceptance/check.md)

| Section or state | Expected appearance |
| --- | --- |
| Search and clear | Close follows Argentina (AR). Clearing the value restores muted ChevronDown. The selected menu row has a trailing Check. |
| Menu width and Disabled | A small muted Search replaces ChevronDown at the end of the fruit trigger. Disabled retains a faint ChevronDown. Options uses Check for Disabled. |
| Title prefix, Menu height, Search, Empty and Custom appearance | The closed fields use a trailing muted ChevronDown. The custom field keeps the chevron inside the shared border with the text input and Send. |

### Light · Search and clear, Menu width, Disabled, Title prefix, Menu height, Search, Empty, Custom appearance (heading)

[![Light · Search and clear, Menu width, Disabled, Title prefix, Menu height, Search, Empty, Custom appearance (heading)](../../../design/explorer-review/reference/light/60-select.jpg)](../../../design/explorer-review/reference/light/60-select.jpg)

### Light · Disabled (continued), Title prefix, Menu height, Search, Empty, Custom appearance, Values

[![Light · Disabled (continued), Title prefix, Menu height, Search, Empty, Custom appearance, Values](../../../design/explorer-review/reference/light/60-select-page2.jpg)](../../../design/explorer-review/reference/light/60-select-page2.jpg)

<!-- end Kit sections -->

## Verification

Exercise the example in Local and signed Server modes with the same fixture.
Set up the scenario and record the observed result.
See the [proposed check and implementation plan](../plans/03-story.md).

## Gallery acceptance checks

- **Search and clear.** Confirm a choice and activate its clear control. The trigger returns to its placeholder. [select_story.rs:221](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L221-L232)
- **Menu width.** Open the width example and compare the popup width and trigger width. Check the longest option remains legible. [select_story.rs:235](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L235-L246)
- **Disabled.** Verify the inactive state is visible and exposed. Attempt activation and confirm the value and dispatch count stay unchanged. [select_story.rs:249](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L249-L258)
- **Title prefix.** Choose a value and verify the UI prefix remains before it. [select_story.rs:261](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L261-L272)
- **Menu height.** Reach an option below the configured popup height by scrolling. [select_story.rs:275](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L275-L287)
- **Search.** Filter the Language popup and confirm the trigger shows the chosen language. [select_story.rs:290](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L290-L302)
- **Empty.** Open Empty and confirm the No Data message. Dismiss it and confirm the stored value is unchanged. [select_story.rs:305](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L305-L321)
- **Custom appearance.** Check that the region picker keeps its selection separate from the phone number field. [select_story.rs:324](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L324-L362)
- **Values.** Confirm the reported selected value matches the trigger after choosing an option. [select_story.rs:365](https://github.com/longbridge/gpui-kit/blob/18cbaf6b64be0cc9d06115526bec6abb172bd21d/crates/story/src/stories/select_story.rs#L365-L388)
- **Unmatched query.** Type a query with no matching language. Confirm the popup shows its empty result and preserves the prior choice. Clear the query to restore the options. [Explorer coverage](../../../checks/explorer-coverage/02-settings.md#select)
