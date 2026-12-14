#[test]
fn application_uses_the_generated_title() {
    let resource = include_str!("../../assets/title.txt");
    assert_eq!(resource.trim(), "{{ PROJECT_NAME }}");
    assert_eq!(app_identity::TITLE, resource);
}
