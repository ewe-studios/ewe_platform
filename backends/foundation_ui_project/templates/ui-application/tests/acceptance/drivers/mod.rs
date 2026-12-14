{% for target in RESOURCE_TARGETS %}pub mod {{ target }};
{% endfor %}
pub type Result = std::result::Result<(), Box<dyn std::error::Error>>;
pub type Driver = fn(Scenario) -> Result;

/// Observe the first count at launch. Activate the button before each later count.
pub struct Scenario {
    pub title: &'static str,
    pub button: &'static str,
    pub counts: &'static [&'static str],
}

fn captures(host: &str) -> std::io::Result<std::path::PathBuf> {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/acceptance")
        .join(host);
    std::fs::create_dir_all(&directory)?;
    Ok(directory)
}
{% if MOBILE_LAUNCH %}
fn native_context() -> foundation_tasks::TaskContext {
    let context = foundation_core::env::host();
    context.store(foundation_tasks::TaskEnv::native(&context));
    context.store(foundation_ui_native::tasks::NativeBuildEnv::from_workspace());
    foundation_tasks::TaskContext::new(context)
}
{% endif %}
