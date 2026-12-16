Feature: LayoutDirection in the component gallery

  Scenario: Open Layout Direction
    Given I have the component gallery open
    When I open Layout Direction
    Then Direction shows Left to right beside Switch to Right to Left
    And no Overview, Details, Reset or result appears
    And Arabic Form contains three tabs with only الحساب underlined, name, notification setting, volume and remember choice

  Scenario: Choose Switch to Right to Left
    Given the layout reads left to right
    When I choose Switch to Right to Left
    Then the global status reads Right to left
    And the whole application mirrors and the button reads Switch to Left to Right
    And الحساب, الملف الشخصي and الإعدادات follow the reading direction without reversing their letters

  Scenario: Enter مرحبا بالعالم in the name field
    Given the Arabic form is visible
    And clearing the initial greeting reveals الاسم الكامل
    When I enter مرحبا بالعالم in the name field
    Then the text remains readable and the name label stays associated with the field

  Scenario: Switch back to Left to Right
    Given I select الملف الشخصي and then الإعدادات
    And I turn off الإشعارات and check تذكرني
    And I move the volume to 0 and then 100
    And I replace the name with ليلى and type كتاب in search
    And I change direction without moving focus
    When I switch back to Left to Right
    Then the previous arrangement returns and the Arabic name, notification setting and volume stay intact
    And الإعدادات stays selected and تذكرني stays checked after both changes
    And search keeps focus and كتاب after both changes

  Scenario: Compare the visible headings and descriptions
    Given the gallery example is open in English
    When I read the descriptions below their headings
    Then each heading has this text
      | Heading | Description |
      | Layout Direction | Right-to-left layout follows one global direction for the whole app. |
      | Direction | One global setting; components never take a per-instance direction. |

  Scenario: Read its original controls
    Given the Arabic form opens
    When I read its original controls
    Then الاسم shows مرحبا بالعالم and the search placeholder reads بحث…
    And الإشعارات starts on with the hint “تلقي التحديثات حول نشاط حسابك.”
    And تذكرني is clear and مستوى الصوت shows the slider at 30
    And حفظ, إلغاء and التالي appear as separate actions
    And both inputs and the volume track span the same 560 logical pixels

  Scenario: Inspect التالي
    Given the form reads right to left
    When I inspect التالي
    Then ChevronLeft points left and the search symbol stays at the leading edge

  Scenario: Inspect the restored التالي
    Given I switch to right to left and then back to left to right
    When I inspect the restored التالي
    Then ChevronRight points right and the search symbol returns to the left
    And the volume fill returns from the rightmost 30 percent to the leftmost 30 percent
    And the name and search text return to the left inset after aligning right
