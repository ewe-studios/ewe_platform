use foundation_browser::web::{application_stylesheet, runtime_source, Runtime};

#[test]
fn selects_the_runtime_file_names() {
    assert_eq!(Runtime::Production.file(), "bundle.js");
    assert_eq!(Runtime::Tools.file(), "bundle.tools.js");
    assert!(!Runtime::Production.is_tools());
    assert!(Runtime::Tools.is_tools());
}

#[test]
fn loads_the_bundled_runtime_sources() {
    let production = runtime_source(Runtime::Production);
    let tools = runtime_source(Runtime::Tools);
    assert!(!production.is_empty());
    assert!(!tools.is_empty());
    assert_ne!(production, tools);
}

#[test]
fn appends_the_theme_to_the_shared_stylesheet() {
    let theme = "body{color:red}";
    let stylesheet = application_stylesheet(theme);
    assert!(stylesheet.contains("#application"));
    assert!(stylesheet.contains("box-sizing:border-box"));
    assert!(stylesheet.contains(theme));
}
