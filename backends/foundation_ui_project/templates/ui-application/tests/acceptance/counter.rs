use super::drivers::{self, Driver, Result, Scenario};

fn count_one_activation_at_a_time(driver: Driver) -> Result {
    static POOL: std::sync::OnceLock<foundation_core::valtron::PoolGuard> = std::sync::OnceLock::new();
    POOL.get_or_init(|| foundation_core::valtron::initialize_pool(0, None));
    driver(Scenario {
        title: app_identity::TITLE.trim(),
        button: "Increment",
        counts: &["0", "1", "2"],
    })
}
{% for target in RESOURCE_TARGETS %}
#[test]
{% if target != "web" %}#[ignore = "requires the {{ target }} host described in TESTING.md"]
{% endif %}fn {{ target }}() -> Result {
    count_one_activation_at_a_time(drivers::{{ target }}::run)
}
{% endfor %}
