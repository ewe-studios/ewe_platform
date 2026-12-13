---
acceptance-source: backends/foundation_ui_native/examples/ui_gallery/tests/acceptance/gallery/mod.rs
acceptance-package: ui_gallery
acceptance-target: gallery_spec
---

# Feature: Show and browse the gallery

Context: I browse Server images and private Local images in one gallery.
I can return to my place, add Local images, and keep browsing when a Server update fails.
See [Browse an image gallery](../STORY.md).

## Scenarios

```gherkin
Feature: Show and browse the gallery

  Rule: The gallery shows the current image, side arrows, and thumbnails

    Scenario: Open the gallery
      Given the gallery has three images
      When I open the gallery
      Then I see one large current image
      And I see Previous to its left and Next to its right
      And I see one horizontal row of faded thumbnails below the current image
      And I see the sync ring and crescent next to each other in the top-right corner

    Scenario: Open a gallery without images
      Given the gallery has no Server or Local images available
      When I open the gallery
      Then I see "No images available, load them"
      And there is no current image

  Rule: Arrows move one image and thumbnails open their images

    Scenario: Move to the next image
      Given I am viewing the first of three images
      When I select Next
      Then the second image slides in from the right and becomes current
      And the first image slides out to the left

    Scenario: Move to the previous image
      Given I am viewing the second of three images
      When I select Previous
      Then the first image slides in from the left and becomes current
      And the second image slides out to the right

    Scenario: Select an image by its thumbnail
      Given I am viewing the first of three images
      When I select the third thumbnail
      Then the third image slides in from the right and becomes current
      And the first image slides out to the left
      And the third thumbnail indicates the current image

    Scenario: Select an earlier image by its thumbnail
      Given I am viewing the third of three images
      When I select the first thumbnail
      Then the first image slides in from the left and becomes current
      And the third image slides out to the right
      And the first thumbnail indicates the current image

    Scenario: Select the current thumbnail again
      Given I am viewing the image for the selected thumbnail
      When I select that thumbnail again
      Then the same image stays in place without a slide

    Scenario: Select an image beyond the first visible thumbnails
      Given the gallery holds more thumbnails than the row can show at one time
      When I browse the row and select a thumbnail beyond the initial view
      Then its corresponding image becomes current
      And its thumbnail indicates the current image

  Rule: The gallery disables arrows at the ends

    Scenario: Previous is unavailable at the first image
      Given I am viewing the first of three images
      When I try to select Previous
      Then Previous is faded and disabled
      And the first image remains current

    Scenario: Next is unavailable at the last image
      Given I am viewing the last of three images
      When I try to select Next
      Then Next is faded and disabled
      And the last image remains current

    Scenario: Both arrows are unavailable for a single image
      Given the gallery has one image
      When I open the gallery
      Then both arrows are faded and disabled
      And the image remains current

  Rule: The gallery keeps the order and source of each image

    Scenario: Browse Server images before Local images
      Given the server lists Coast then Forest
      And my Local images are Dunes then Lake
      When I browse from the first image to the last
      Then I see Coast, Forest, Dunes, and Lake in that order

    Scenario: Cross the Server and Local boundary in both directions
      Given I am viewing the last Server image and a Local image follows it
      When I select Next and then Previous
      Then I see the first Local image after Next
      And I see the last Server image again after Previous

    Scenario: Keep Server and Local images with the same filename
      Given a Server image and a Local image have the same filename
      When I open the gallery and browse both images
      Then both images are available in their respective source groups
      And the Server image has a cloud badge and the Local image has a folder badge

    Scenario: Recognise the source of an image
      Given the gallery has a cached copy of Coast and a Local image named Dunes
      When I select Coast and then Dunes
      Then Coast has a translucent cloud badge in its lower-right corner
      And Dunes has a translucent folder badge in its lower-right corner

    Scenario: Read the source badge after a theme change
      Given I am viewing a Local image in the light theme
      When I select the crescent control
      Then the folder badge remains visible in the dark theme
      And its background matches the dark theme

  Rule: The gallery restores the theme and the closest available selection

    Scenario: Change the theme with the crescent
      Given I am browsing in the light theme
      When I select the crescent control
      Then the gallery shows the dark theme
      And the current image remains selected

    Scenario: Restore the same image after its position changes
      Given I closed the gallery with Forest selected in the dark theme
      And Forest is now at a different position in the gallery
      When I reopen the gallery
      Then Forest is current in the dark theme

    Scenario: Restore the previous position when the image is gone
      Given I closed the gallery with Forest selected at the second position
      And Forest is gone but the gallery still has a second image
      When I reopen the gallery
      Then the image now in the second position is current

    Scenario: Restore the first image when the previous position is gone
      Given I closed the gallery with its third image selected
      And the gallery now has only two images and neither is that image
      When I reopen the gallery
      Then the first available image is current

    Scenario: Keep my place in each gallery
      Given I close one gallery with Forest selected and another with Dunes selected
      When I reopen both galleries
      Then Forest is current in the first gallery
      And Dunes is current in the second gallery

  Rule: The sync ring shows status and lets me request a refresh

    Scenario: Refresh when the gallery opens
      Given the gallery has saved copies of Server images
      When I reopen the gallery
      Then I can browse the available copies while the sync ring pulses
      And the ring glows steadily after the Server update succeeds

    Scenario: Refresh every fifteen minutes
      Given the gallery stays open after a successful refresh
      When 15 minutes pass
      Then the gallery checks for Server changes
      And the ring pulses during the check

    Scenario: Request a refresh from the sync ring
      Given the gallery is open between scheduled checks
      When I select the sync ring
      Then the gallery checks for Server changes at once
      And I can continue browsing during the check

  Rule: A refresh changes the Server group together and preserves Local images

    Scenario: Replace the Server image group
      Given I see Server images Coast and Forest followed by my Local image Dunes
      When the gallery receives the replacement Server list Forest then Canyon
      Then the Server group changes in one update to Forest then Canyon
      And Dunes remains after the Server group

    Scenario: Keep the selected thumbnail when the Server group grows
      Given I am viewing my Local image Dunes after the Server images
      When a refresh inserts a new Server image ahead of Dunes
      Then Dunes stays current
      And its selected thumbnail moves along the row to its new position

    Scenario: Keep a Server copy visible while its replacement arrives
      Given a saved Server copy of Coast is current
      When the server supplies a changed Coast image
      Then I see the saved copy while the new image loads
      And the gallery shows the new Coast image when it is ready

    Scenario: Keep an unchanged Server copy visible
      Given a saved Server copy of Coast is current
      When the gallery refreshes and Coast is unchanged
      Then Coast remains current without a blank image

    Scenario: See that new Server images are available
      Given the gallery is open
      When a refresh adds new Server images
      Then I see a message that new images are available
      And I can continue using the gallery while the message is visible

  Rule: Sync failure leaves available images and browsing controls available

    Scenario: Continue browsing during a Server outage
      Given the gallery has saved Server image copies and available Local images
      When the gallery cannot sync with the server
      Then I can still browse the available Server and Local images
      And the sync ring stays unlit
      And I see "unable to sync with server, retry later"

    Scenario: Recover through an automatic retry
      Given a Server refresh fails
      And the server becomes available before the next automatic retry
      When the gallery retries
      Then the sync ring glows steadily after the update
      And my Local images remain in the gallery

    Scenario: Hide a Server image that still cannot load
      Given a Server image cannot load after the permitted retries
      And the server can now supply it
      When I continue browsing without closing the gallery
      Then that image stays out of the available images
      And my Local images are still available

    Scenario: Try a hidden Server image again on reopen
      Given a Server image is hidden after its load attempts fail
      And the server can now supply it
      When I close and reopen the gallery
      Then the gallery makes the Server image available again

  Rule: I can dismiss a gallery message or wait for it to disappear

    Scenario: Dismiss a message by selecting it
      Given the gallery shows a message about new images
      When I select that message
      Then the message disappears
      And the current image stays selected

    Scenario: Dismiss a sync failure message by selecting it
      Given the gallery shows a sync failure message
      When I select that message
      Then the message disappears
      And the current image stays selected

    Scenario: Let a message disappear on its own
      Given the gallery shows a message about new images
      When I leave the message alone
      Then the message disappears after two to three seconds
      And the current image stays selected

    Scenario: Let a sync failure message disappear
      Given the gallery shows a sync failure message
      When I leave the message alone
      Then the message disappears after two to three seconds
      And the current image stays selected

  Rule: Add Images adds the files I select from one folder

    Scenario: Add several selected images
      Given one folder contains Cliff, Beach, and Canyon
      And my gallery already has the Local image Dunes
      When I choose Add Images from the File menu and select Cliff and Beach
      Then the gallery adds Cliff and Beach after its existing Local images
      And Canyon stays out of the gallery
      And my current image stays selected

    Scenario: Exclude a selected Local file that cannot load
      Given one eligible Local image and one image that cannot load are in the same folder
      When I choose both images with Add Images
      Then I see an error for the image that cannot load
      And only the eligible image appears in my gallery

    Scenario: Select the same Local file again
      Given I have already added a Local file
      When I select that same file again with Add Images
      Then the Local file appears only once
      And the current image stays selected

    Scenario: Add the first image to an empty gallery
      Given I open a gallery and see "No images available, load them"
      When I add one eligible Local file with Add Images
      Then the empty message disappears
      And the added image becomes current and shows a folder badge

  Rule: Add Folder scans eligible images within a configurable depth

    Scenario: Keep browsing during a folder scan
      Given the gallery is open and a folder contains new images
      When I choose Add Folder from the File menu and select the folder
      Then I can select another available image while the scan runs
      And the new images appear after the existing Local images
      And the image I selected during the scan stays current

    Scenario: Apply the default depth limit for a folder scan
      Given one image is 15 folder levels below the folder I select
      And another image is 16 folder levels below it
      When I add the folder with the default scan settings
      Then the gallery adds the image at level 15
      And the image at level 16 stays out of the gallery

    Scenario: Apply a different depth limit for a folder scan
      Given the folder scan limit is set to two levels below the selected folder
      And the folder contains one eligible image at level two and one at level three
      When I add the folder
      Then the gallery adds the image at level two
      And the image at level three stays out of the gallery

    Scenario: Skip symbolic links, hidden names, and existing images
      Given the folder holds a symbolic link to an image and a symbolic link back to the folder
      And it holds a dot-prefixed file and an image inside a dot-prefixed folder
      And it holds a picture that is already in my gallery and one eligible new image
      When I add the folder
      Then the scan finishes and adds only the eligible new image
      And the existing image appears once

    Scenario: Append each Local batch in the order received
      Given my gallery has the Local image Dunes
      When the gallery receives a Local batch with Cliff then Beach
      And it receives another Local batch with Lake
      Then the Local images are Dunes, Cliff, Beach, and Lake in that order

  Rule: A change to a nearby Local file updates its picture in place

    Scenario: Show a changed Local picture when I return to it
      Given I viewed a Local picture and browsed several images away
      And I changed the Local file while I was away from it
      When I browse back to that picture
      Then I see its updated picture in the same gallery position
      And its thumbnail still opens that picture

    Scenario: Open the gallery after deleting its selected Local file
      Given I closed the gallery with a Local picture selected at the second position
      And I deleted that file while the gallery was closed
      And another image is now at the second position
      When I reopen the gallery
      Then the deleted file is absent from the gallery
      And the other image at the second position becomes current
```

## Verbs

| Action | Observable result |
| --- | --- |
| Open or reopen | The gallery shows the available images and restores my selection and theme. |
| Move or jump | An available arrow or a thumbnail changes the current image. |
| Change the theme | The crescent switches the gallery between light and dark. |
| Refresh the gallery | The ring shows sync status. A successful update replaces only the Server group. |
| Add images or a folder | New Local images follow the existing Local images. |
| Dismiss a message | The message disappears and leaves browsing available. |

## Scope

These outcomes apply to the Gallery example on desktop, web, iOS, and Android.
The gallery displays private Local images alongside Server images. The gallery keeps the origin of each image visible.
The sync ring and crescent sit next to each other in the top-right corner. The theme also applies to the translucent source badges.

## Laws

| Law | Kind | Statement |
| --- | --- | --- |
| L1 | Layout | One current image sits between its arrows, above one row of thumbnails. An empty gallery shows its empty message. |
| L2 | Selection | An available arrow slides one image into view. A thumbnail selects its exact image. The current thumbnail causes no movement. |
| L3 | Bounds | An unavailable arrow is faded and disabled. A single image disables both arrows. |
| L4 | Order and origin | Server order comes first. Local images follow. The badge identifies each image's origin. |
| L5 | Restore | Restore the theme. Restore the selected image by identity, previous position, or first available image in that order. |
| L6 | Refresh | Refresh on open, every 15 minutes, and on demand. The ring shows the current sync status. |
| L7 | Update | Replace Server images together. Keep Local images and keep a saved Server copy visible until its replacement is ready. |
| L8 | Recovery | Continue browsing available images through a failed update. Retry and hide a Server image that still cannot load until reopen. |
| L9 | Message lifetime | A new-image or failure message leaves browsing available and dismisses on selection or after two to three seconds. |
| L10 | File selection | Add Images adds only the images I select from one folder. A file that fails to load gives an error and stays out. |
| L11 | Folder selection | Add Folder scans in the background and appends eligible images in received batch order. |
| L12 | Local refresh | A changed Local file keeps its entry and shows its updated picture. On reopen, a deleted Local file is absent. |

## Invariants

| Invariant | Statement |
| --- | --- |
| I1 | When at least one image is available, the gallery has one current image and its matching thumbnail. |
| I2 | Server updates preserve Local images. Cached Server images keep their Server origin. |
| I3 | Adding Local images preserves my current selection. |
| I4 | The selected folder is level zero. The default scan visits folders through level 15. |
| I5 | The folder scan skips symbolic links, dot-prefixed names, and images already in the gallery. It visits each directory once. |

## Verification

The [feature plan](../plans/01-show-and-browse-the-gallery.md) records the design and acceptance approach.
Run [scenario parity](../../../checks/03-scenario-parity/check.md) and the [Rust stack checks](../../../checks/10-stack-rust/check.md) after the host tests are registered.
The expected evidence is one passing result per scenario on each supported host, with capture evidence for the visual cases.
The `gallery_spec` Cargo test in the `ui_gallery` package uses the `browser-tests` feature.
The acceptance entry point is `backends/foundation_ui_native/examples/ui_gallery/tests/acceptance/gallery/mod.rs`.
The Rust host passes 96 tests in headless Chromium on macOS.
The table lists all 48 scenario methods. Each runs with the `local::web::web::` and `remote::web::web::` prefixes.
The local browser mounts the named view. The remote browser loads the initial frame from the same Rust view.
Both modes use the shared Rust services in WebAssembly (Wasm) and a real Server snapshot endpoint.
The source scenarios use the File menu and Chromium file input to import real files.
The cached badge scenario reopens the gallery and receives a snapshot with no changed images.
The restore scenarios use browser storage and a changed Server snapshot.
The folder scenarios use Chromium's directory input, real files, and symbolic links.

The 12 startup checks exercise both runtime bundles, database rollback, private-file reopening, and missing private resources.
The Rust fixture captures the image before, during, and after a slide in both modes.
It measures motion, image readiness, and pixel samples through the shared browser tools.

Desktop, iOS, and Android still need host registrations.
The scenario parity check requires one Rust test name for each scenario title. It cannot account for both browser modes. [Issue #2188](https://github.com/ewe-studios/ewe_platform/issues/2188).
See the [browser run guide](../../../../../backends/foundation_ui_native/examples/ui_gallery/web/README.md) for exact commands.

| Scenario | Shared browser test method |
| --- | --- |
| Open the gallery | `open_the_gallery` |
| Open a gallery without images | `open_a_gallery_without_images` |
| Move to the next image | `move_to_the_next_image` |
| Move to the previous image | `move_to_the_previous_image` |
| Select an image by its thumbnail | `select_an_image_by_its_thumbnail` |
| Select an earlier image by its thumbnail | `select_an_earlier_image_by_its_thumbnail` |
| Select the current thumbnail again | `select_the_current_thumbnail_again` |
| Select an image beyond the first visible thumbnails | `select_an_image_beyond_the_first_visible_thumbnails` |
| Previous is unavailable at the first image | `previous_is_unavailable_at_the_first_image` |
| Next is unavailable at the last image | `next_is_unavailable_at_the_last_image` |
| Both arrows are unavailable for a single image | `both_arrows_are_unavailable_for_a_single_image` |
| Browse Server images before Local images | `browse_server_images_before_local_images` |
| Cross the Server and Local boundary in both directions | `cross_the_server_and_local_boundary_in_both_directions` |
| Keep Server and Local images with the same filename | `keep_server_and_local_images_with_the_same_filename` |
| Recognise the source of an image | `recognise_the_source_of_an_image` |
| Read the source badge after a theme change | `read_the_source_badge_after_a_theme_change` |
| Change the theme with the crescent | `change_the_theme_with_the_crescent` |
| Restore the same image after its position changes | `restore_the_same_image_after_its_position_changes` |
| Restore the previous position when the image is gone | `restore_the_previous_position_when_the_image_is_gone` |
| Restore the first image when the previous position is gone | `restore_the_first_image_when_the_previous_position_is_gone` |
| Keep my place in each gallery | `keep_my_place_in_each_gallery` |
| Refresh when the gallery opens | `refresh_when_the_gallery_opens` |
| Refresh every fifteen minutes | `refresh_every_fifteen_minutes` |
| Request a refresh from the sync ring | `request_a_refresh_from_the_sync_ring` |
| Replace the Server image group | `replace_the_server_image_group` |
| Keep the selected thumbnail when the Server group grows | `keep_the_selected_thumbnail_when_the_server_group_grows` |
| Keep a Server copy visible while its replacement arrives | `keep_a_server_copy_visible_while_its_replacement_arrives` |
| Keep an unchanged Server copy visible | `keep_an_unchanged_server_copy_visible` |
| See that new Server images are available | `see_that_new_server_images_are_available` |
| Continue browsing during a Server outage | `continue_browsing_during_a_server_outage` |
| Recover through an automatic retry | `recover_through_an_automatic_retry` |
| Hide a Server image that still cannot load | `hide_a_server_image_that_still_cannot_load` |
| Try a hidden Server image again on reopen | `try_a_hidden_server_image_again_on_reopen` |
| Dismiss a message by selecting it | `dismiss_a_message_by_selecting_it` |
| Dismiss a sync failure message by selecting it | `dismiss_a_sync_failure_message_by_selecting_it` |
| Let a message disappear on its own | `let_a_message_disappear_on_its_own` |
| Let a sync failure message disappear | `let_a_sync_failure_message_disappear` |
| Add several selected images | `add_several_selected_images` |
| Exclude a selected Local file that cannot load | `exclude_a_selected_local_file_that_cannot_load` |
| Select the same Local file again | `select_the_same_local_file_again` |
| Add the first image to an empty gallery | `add_the_first_image_to_an_empty_gallery` |
| Keep browsing during a folder scan | `keep_browsing_during_a_folder_scan` |
| Apply the default depth limit for a folder scan | `apply_the_default_depth_limit_for_a_folder_scan` |
| Apply a different depth limit for a folder scan | `apply_a_different_depth_limit_for_a_folder_scan` |
| Skip symbolic links, hidden names, and existing images | `skip_symbolic_links_hidden_names_and_existing_images` |
| Append each Local batch in the order received | `append_each_local_batch_in_the_order_received` |
| Show a changed Local picture when I return to it | `show_a_changed_local_picture_when_i_return_to_it` |
| Open the gallery after deleting its selected Local file | `open_the_gallery_after_deleting_its_selected_local_file` |

## Research

- [Selection across child views](../research/01-child-selection.md)
