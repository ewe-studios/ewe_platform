//! Desktop fields that name their input purpose and compose search actions.
use super::{button, Ctx, Html, InputFormat, InputGroup, TextInput};
use foundation_ui::shared::input_format::InputPurpose;

pub(super) fn render<const SERVER: bool>(ctx: &Ctx, action: &str, size_class: &str) -> Html {
    let heading = foundation_i18n::text!(ctx, "Content type");
    let fields = [
        ("input-content-name", foundation_i18n::text!(ctx, "Name"),InputPurpose::Name,"Jane Doe"),
        ("input-content-username", foundation_i18n::text!(ctx, "Username"),InputPurpose::Username,"jane.doe"),
        ("input-content-password", foundation_i18n::text!(ctx, "Password"),InputPurpose::Password,"sample-only"),
        ("input-content-new-password", foundation_i18n::text!(ctx, "New password"),InputPurpose::NewPassword,"example-only"),
        ("input-content-one-time-code", foundation_i18n::text!(ctx, "One-time code"),InputPurpose::OneTimeCode,"123456"),
        ("input-content-email", foundation_i18n::text!(ctx, "Email"),InputPurpose::Email,"jane@example.com"),
        ("input-content-telephone", foundation_i18n::text!(ctx, "Telephone"),InputPurpose::Telephone,"+1 415 555 0198"),
        ("input-content-url", foundation_i18n::text!(ctx, "URL"),InputPurpose::Url,"https://example.com"),
        ("input-content-card", foundation_i18n::text!(ctx, "Credit card number"),InputPurpose::CreditCardNumber,"4242 4242 4242 4242"),
        ("input-content-expiration", foundation_i18n::text!(ctx, "Credit card expiration"),InputPurpose::CreditCardExpiration,"12/28"),
        ("input-content-security-code", foundation_i18n::text!(ctx, "Credit card security code"),InputPurpose::CreditCardSecurityCode,"842"),
        ("input-content-postal-code", foundation_i18n::text!(ctx, "Postal code"),InputPurpose::PostalCode,"94107"),
    ].into_iter().map(|(name,label,purpose,initial)|{
        let field = TextInput::new(name,label.clone())
            .with_purpose(purpose)
            .with_utility_classes(size_class.to_owned())
            .render(initial);
        foundation_ui_runtime::html! {<Stack class="explorer-input-row"><Text>{label}</Text>{field}</Stack>}
    }).collect::<Vec<_>>();
    let search_heading = foundation_i18n::text!(ctx, "Search fields");
    let search_label = foundation_i18n::text!(ctx, "Search text");
    let search = TextInput::new("input-search", search_label.clone())
        .with_search_icon()
        .with_placeholder(search_label)
        .with_utility_classes(size_class.to_owned())
        .render("");
    let filter = foundation_i18n::text!(ctx, "Letters and digits");
    let filtered = TextInput::new("input-search-filtered", filter.clone())
        .with_placeholder(filter)
        .with_search_icon()
        .with_format(InputFormat::AsciiAlphanumeric)
        .with_utility_classes(size_class.to_owned())
        .render("");
    let select = foundation_i18n::text!(ctx, "Select all");
    let editable = TextInput::new(
        "input-search-composed",
        foundation_i18n::text!(ctx, "Search with actions"),
    )
    .with_search_icon()
    .with_utility_classes(size_class.to_owned());
    let clear = foundation_i18n::text!(ctx, "Clear text");
    let composed = InputGroup::new("input-search-composed-group", editable)
        .with_select_all("input-search-composed-select", select.clone())
        .with_clear_action(button::<SERVER>(
            "input-search-composed-clear",
            clear.clone(),
            action,
        ))
        .render("jane@example.com", true);
    let locked = TextInput::new(
        "input-search-disabled",
        foundation_i18n::text!(ctx, "Disabled search"),
    )
    .with_search_icon()
    .with_utility_classes(size_class.to_owned());
    let disabled = InputGroup::new("input-search-disabled-group", locked)
        .with_select_all("input-search-disabled-select", select)
        .with_clear_action(button::<SERVER>(
            "input-search-disabled-clear",
            clear,
            action,
        ))
        .render("disabled@example.com", false);
    foundation_ui_runtime::html! {
        <Stack spacing="12">
            <Text class="explorer-detail-label">{heading}</Text>{fields}
            <Text class="explorer-detail-label">{search_heading}</Text>
            {search}{filtered}{composed}{disabled}
        </Stack>
    }
}
