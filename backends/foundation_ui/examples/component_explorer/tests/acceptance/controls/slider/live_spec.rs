//! Define the shared live `Slider` acceptance scenarios covering every card and variant.

use super::{
    live_dsl::{LiveSliderSpec, Step},
    live_protocol::{Check, Input, LiveSliderPanel, SectionCard, SliderKey},
};

const ALL_TRACKS: [&str; 12] = [
    "slider-volume",
    "slider-price-lower",
    "slider-price-upper",
    "slider-capacity",
    "slider-duration",
    "slider-temperature",
    "slider-hue",
    "slider-saturation",
    "slider-lightness",
    "slider-alpha",
    "slider-logarithmic",
    "slider-level",
];

const INITIAL_READOUTS: [(&str, &str); 13] = [
    ("slider-volume-value", "75"),
    ("slider-price-value", "$12..45"),
    ("slider-capacity-value", "5 GB"),
    ("slider-duration-value", "5"),
    ("slider-temperature-value", "3600 K"),
    ("slider-hue-value", "137"),
    ("slider-saturation-value", "50"),
    ("slider-lightness-value", "50"),
    ("slider-alpha-value", "50"),
    ("slider-hex", "#40BF6380"),
    ("slider-speed-value", "1.00×"),
    ("slider-current", "100"),
    ("slider-level-value", "0.0 dB"),
];

const EVEN_MONTHS: [(&str, &str); 7] = [
    ("slider-month-0", "0"),
    ("slider-month-2", "2"),
    ("slider-month-4", "4"),
    ("slider-month-6", "6"),
    ("slider-month-8", "8"),
    ("slider-month-10", "10"),
    ("slider-month-12", "12"),
];

const OPTIONS_UNLOCKED: &[(&str, bool)] = &[("Disabled", false)];
const OPTIONS_LOCKED: &[(&str, bool)] = &[("Disabled", true)];

pub(super) const SINGLE_RANGE_AND_REVERSE_FLOW: &[Step] = &[
    Step {
        input: Input::SetSlider {
            id: "slider-volume",
            value: 345,
            fraction: 345.0 / 510.0,
            vertical: false,
        },
        checks: &[
            Check::SliderValue("slider-volume", "345"),
            Check::TextEquals("slider-volume-value", "90"),
        ],
    },
    Step {
        input: Input::SetSlider {
            id: "slider-volume",
            value: 0,
            fraction: 0.0,
            vertical: false,
        },
        checks: &[
            Check::SliderValue("slider-volume", "0"),
            Check::TextEquals("slider-volume-value", "-255"),
        ],
    },
    Step {
        input: Input::SetSlider {
            id: "slider-volume",
            value: 510,
            fraction: 1.0,
            vertical: false,
        },
        checks: &[
            Check::SliderValue("slider-volume", "510"),
            Check::TextEquals("slider-volume-value", "255"),
        ],
    },
    Step {
        input: Input::SetSlider {
            id: "slider-price-lower",
            value: 25,
            fraction: 0.25,
            vertical: false,
        },
        checks: &[
            Check::SliderValue("slider-price-lower", "25"),
            Check::TextEquals("slider-price-value", "$25..45"),
        ],
    },
    Step {
        input: Input::SetSlider {
            id: "slider-price-upper",
            value: 80,
            fraction: 0.80,
            vertical: false,
        },
        checks: &[
            Check::SliderValue("slider-price-upper", "80"),
            Check::TextEquals("slider-price-value", "$25..80"),
        ],
    },
    Step {
        input: Input::SetSlider {
            id: "slider-capacity",
            value: 8,
            fraction: 0.8,
            vertical: false,
        },
        checks: &[
            Check::SliderValue("slider-capacity", "8"),
            Check::TextEquals("slider-capacity-value", "2 GB"),
        ],
    },
    Step {
        input: Input::SetSlider {
            id: "slider-duration",
            value: 12,
            fraction: 1.0,
            vertical: false,
        },
        checks: &[
            Check::SliderValue("slider-duration", "12"),
            Check::TextEquals("slider-duration-value", "12"),
        ],
    },
];

pub(super) const KEYBOARD_STEPPING_FLOW: &[Step] = &[
    Step {
        input: Input::KeySlider {
            id: "slider-volume",
            key: SliderKey::Right,
        },
        checks: &[Check::TextEquals("slider-volume-value", "90")],
    },
    Step {
        input: Input::KeySlider {
            id: "slider-volume",
            key: SliderKey::Home,
        },
        checks: &[Check::TextEquals("slider-volume-value", "-255")],
    },
    Step {
        input: Input::KeySlider {
            id: "slider-volume",
            key: SliderKey::Left,
        },
        checks: &[Check::TextEquals("slider-volume-value", "-255")],
    },
    Step {
        input: Input::KeySlider {
            id: "slider-volume",
            key: SliderKey::End,
        },
        checks: &[Check::TextEquals("slider-volume-value", "255")],
    },
    Step {
        input: Input::KeySlider {
            id: "slider-price-lower",
            key: SliderKey::End,
        },
        checks: &[Check::TextEquals("slider-price-value", "$45..45")],
    },
    Step {
        input: Input::KeySlider {
            id: "slider-price-upper",
            key: SliderKey::Left,
        },
        checks: &[Check::TextEquals("slider-price-value", "$45..45")],
    },
    Step {
        input: Input::KeySlider {
            id: "slider-price-upper",
            key: SliderKey::End,
        },
        checks: &[Check::TextEquals("slider-price-value", "$45..100")],
    },
    Step {
        input: Input::KeySlider {
            id: "slider-temperature",
            key: SliderKey::Up,
        },
        checks: &[Check::TextEquals("slider-temperature-value", "3700 K")],
    },
    Step {
        input: Input::KeySlider {
            id: "slider-logarithmic",
            key: SliderKey::Right,
        },
        checks: &[
            Check::TextEquals("slider-speed-value", "1.05×"),
            Check::TextEquals("slider-current", "105"),
        ],
    },
];

pub(super) const TEMPERATURE_COLOR_SPEED_AND_LEVEL_FLOW: &[Step] = &[
    Step {
        input: Input::SetSlider {
            id: "slider-duration",
            value: 12,
            fraction: 1.0,
            vertical: false,
        },
        checks: &[Check::TextEquals("slider-duration-value", "12")],
    },
    Step {
        input: Input::SetSlider {
            id: "slider-temperature",
            value: 6500,
            fraction: 1.0,
            vertical: false,
        },
        checks: &[
            Check::TextEquals("slider-temperature-value", "6500 K"),
            Check::TextEquals("slider-duration-value", "12"),
        ],
    },
    Step {
        input: Input::SetSlider {
            id: "slider-hue",
            value: 25,
            fraction: 0.25,
            vertical: true,
        },
        checks: &[Check::TextEquals("slider-hue-value", "90")],
    },
    Step {
        input: Input::SetSlider {
            id: "slider-alpha",
            value: 100,
            fraction: 1.0,
            vertical: true,
        },
        checks: &[Check::TextEquals("slider-alpha-value", "100")],
    },
    Step {
        input: Input::SetSlider {
            id: "slider-lightness",
            value: 100,
            fraction: 1.0,
            vertical: true,
        },
        checks: &[
            Check::TextEquals("slider-lightness-value", "100"),
            Check::TextEquals("slider-hex", "#FFFFFF"),
        ],
    },
    Step {
        input: Input::Tap("slider-copy"),
        checks: &[Check::TextEquals(
            "slider-copied",
            "Color copied to clipboard.",
        )],
    },
    Step {
        input: Input::SetSlider {
            id: "slider-logarithmic",
            value: 200,
            fraction: 0.75,
            vertical: false,
        },
        checks: &[
            Check::TextEquals("slider-speed-value", "2.00×"),
            Check::TextEquals("slider-current", "200"),
        ],
    },
    Step {
        input: Input::SetSlider {
            id: "slider-level",
            value: 0,
            fraction: 0.0,
            vertical: false,
        },
        checks: &[Check::TextEquals("slider-level-value", "-∞ dB")],
    },
    Step {
        input: Input::SetSlider {
            id: "slider-level",
            value: 400,
            fraction: 0.4,
            vertical: false,
        },
        checks: &[Check::TextEquals("slider-level-value", "-15.0 dB")],
    },
    Step {
        input: Input::SetSlider {
            id: "slider-level",
            value: 900,
            fraction: 0.9,
            vertical: false,
        },
        checks: &[Check::TextEquals("slider-level-value", "3.0 dB")],
    },
    Step {
        input: Input::SetSlider {
            id: "slider-level",
            value: 1000,
            fraction: 1.0,
            vertical: false,
        },
        checks: &[Check::TextEquals("slider-level-value", "6.0 dB")],
    },
];

pub(super) const THEME_TOGGLE_FLOW: &[Step] = &[
    Step {
        input: Input::Observe,
        checks: &[Check::IsDark(false)],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(true), Check::Title("Slider")],
    },
    Step {
        input: Input::ToggleTheme,
        checks: &[Check::IsDark(false), Check::Title("Slider")],
    },
];

pub(super) async fn run_all_cards_and_variants<D: LiveSliderPanel>(driver: &mut D) {
    let supports_attrs = driver.supports_scale_and_axis_inspection();
    let mut spec = LiveSliderSpec::new(driver);
    spec.perform(Input::Observe).await;
    spec.verify_check(Check::Title("Slider")).await;
    spec.verify_check(Check::ElementVisible("slider-options"))
        .await;
    spec.verify_check(Check::ElementPresent("slider-options-choices", false))
        .await;

    for section in SectionCard::ALL {
        let (heading_id, heading_text) = section.heading();
        let (desc_id, desc_text) = section.description();
        spec.verify_check(Check::TextEquals(heading_id, heading_text))
            .await;
        spec.verify_check(Check::TextEquals(desc_id, desc_text))
            .await;
        spec.verify_check(Check::ElementVisible(section.frame_id()))
            .await;
    }

    spec.verify_check(Check::TextEquals("slider-picker-heading", "Color Picker"))
        .await;
    spec.verify_check(Check::ElementVisible("slider-picker-frame"))
        .await;
    spec.verify_check(Check::ElementVisible("slider-copy"))
        .await;
    spec.verify_check(Check::ElementVisible("slider-price"))
        .await;

    for track in ALL_TRACKS {
        spec.verify_check(Check::ElementVisible(track)).await;
        spec.verify_check(Check::SliderEnabled(track, true)).await;
    }

    for (id, expected) in INITIAL_READOUTS {
        spec.verify_check(Check::TextEquals(id, expected)).await;
    }

    for (id, expected) in EVEN_MONTHS {
        spec.verify_check(Check::TextEquals(id, expected)).await;
    }

    if supports_attrs {
        spec.verify_check(Check::SliderScale("slider-capacity", "reversed"))
            .await;
        spec.verify_check(Check::SliderScale("slider-logarithmic", "logarithmic"))
            .await;
        for vertical_track in [
            "slider-hue",
            "slider-saturation",
            "slider-lightness",
            "slider-alpha",
        ] {
            spec.verify_check(Check::SliderVertical(vertical_track, true))
                .await;
        }
        spec.verify_check(Check::SliderVertical("slider-volume", false))
            .await;
    }
}

pub(super) async fn run_single_range_and_reverse<D: LiveSliderPanel>(driver: &mut D) {
    let supports_keys = driver.supports_keyboard_stepping();
    let mut spec = LiveSliderSpec::new(driver);
    if supports_keys {
        spec.run_steps(KEYBOARD_STEPPING_FLOW).await;
        // Restore volume and duration before range/reverse checks.
        spec.run_steps(&[
            Step {
                input: Input::SetSlider {
                    id: "slider-volume",
                    value: 330,
                    fraction: 330.0 / 510.0,
                    vertical: false,
                },
                checks: &[Check::TextEquals("slider-volume-value", "75")],
            },
            Step {
                input: Input::SetSlider {
                    id: "slider-price-lower",
                    value: 12,
                    fraction: 0.12,
                    vertical: false,
                },
                checks: &[],
            },
            Step {
                input: Input::SetSlider {
                    id: "slider-price-upper",
                    value: 45,
                    fraction: 0.45,
                    vertical: false,
                },
                checks: &[Check::TextEquals("slider-price-value", "$12..45")],
            },
        ])
        .await;
    }
    spec.run_steps(SINGLE_RANGE_AND_REVERSE_FLOW).await;
}

pub(super) async fn run_temperature_color_speed_and_level<D: LiveSliderPanel>(driver: &mut D) {
    LiveSliderSpec::new(driver)
        .run_steps(TEMPERATURE_COLOR_SPEED_AND_LEVEL_FLOW)
        .await;
}

pub(super) async fn run_options_and_disabled<D: LiveSliderPanel>(driver: &mut D) {
    let mut spec = LiveSliderSpec::new(driver);
    spec.run_steps(&[
        Step {
            input: Input::OpenOptions,
            checks: &[Check::OptionsMenu(OPTIONS_UNLOCKED)],
        },
        Step {
            input: Input::ToggleDisabled,
            checks: &[Check::ElementPresent("slider-options-choices", false)],
        },
    ])
    .await;

    for track in ALL_TRACKS {
        spec.verify_check(Check::SliderEnabled(track, false)).await;
    }

    spec.run_steps(&[
        Step {
            input: Input::SetDisabledSlider {
                id: "slider-volume",
                value: 150,
            },
            checks: &[Check::TextEquals("slider-volume-value", "75")],
        },
        Step {
            input: Input::OpenOptions,
            checks: &[Check::OptionsMenu(OPTIONS_LOCKED)],
        },
        Step {
            input: Input::ToggleDisabled,
            checks: &[Check::ElementPresent("slider-options-choices", false)],
        },
    ])
    .await;

    for track in ALL_TRACKS {
        spec.verify_check(Check::SliderEnabled(track, true)).await;
    }
}

pub(super) async fn run_theme_toggle<D: LiveSliderPanel>(driver: &mut D) {
    LiveSliderSpec::new(driver)
        .run_steps(THEME_TOGGLE_FLOW)
        .await;
}

/// Enumerate every shared live `Slider` acceptance scenario.
#[derive(Clone, Copy, Debug)]
pub(super) enum Scenario {
    AllCardsAndVariants,
    SingleRangeAndReverse,
    TemperatureColorSpeedAndLevel,
    OptionsAndDisabled,
    ThemeToggle,
}

/// Execute one shared `Slider` scenario on `driver`.
pub(super) async fn run_scenario<D: LiveSliderPanel>(driver: &mut D, scenario: Scenario) {
    match scenario {
        Scenario::AllCardsAndVariants => run_all_cards_and_variants(driver).await,
        Scenario::SingleRangeAndReverse => run_single_range_and_reverse(driver).await,
        Scenario::TemperatureColorSpeedAndLevel => {
            run_temperature_color_speed_and_level(driver).await;
        }
        Scenario::OptionsAndDisabled => run_options_and_disabled(driver).await,
        Scenario::ThemeToggle => run_theme_toggle(driver).await,
    }
}
