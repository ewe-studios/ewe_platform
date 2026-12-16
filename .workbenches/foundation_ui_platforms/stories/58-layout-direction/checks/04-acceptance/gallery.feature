Feature: LayoutDirection in the component gallery

  Scenario: Open Layout Direction
    Given I have the component gallery open
    When I open Layout Direction
    Then Direction reports the global reading direction and offers the opposite direction
    And Arabic Form contains three underlined account tabs, name, notification setting, volume and remember choice

  Scenario: Choose Switch to Right to Left
    Given the layout reads left to right
    When I choose Switch to Right to Left
    Then the whole application mirrors and the button reads Switch to Left to Right
    And الحساب, الملف الشخصي and الإعدادات follow the reading direction without reversing their letters

  Scenario: Enter مرحبا بالعالم in the name field
    Given the Arabic form is visible
    When I enter مرحبا بالعالم in the name field
    Then the text remains readable and the name label stays associated with the field

  Scenario: Switch back to Left to Right
    Given the Arabic name is set
    When I switch back to Left to Right
    Then the previous arrangement returns and the Arabic name, notification setting and volume stay intact

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Page | Right-to-left layout follows one global direction for the whole app. |
      | Direction | One global setting; components never take a per-instance direction. |

  Scenario: Read its original controls
    Given the Arabic form opens
    When I read its original controls
    Then الاسم shows مرحبا بالعالم and the search placeholder reads بحث…
    And الإشعارات starts on with the hint “تلقي التحديثات حول نشاط حسابك.”
    And تذكرني is clear and مستوى الصوت shows the slider at 30
    And حفظ, إلغاء and التالي appear as separate actions

  Scenario: Inspect التالي
    Given the form reads right to left
    When I inspect التالي
    Then the arrow points left and the search symbol stays at the leading edge

  Scenario: Inspect the restored التالي
    Given the form reads left to right
    When I inspect the restored التالي
    Then the arrow points right and the search symbol returns to the left
