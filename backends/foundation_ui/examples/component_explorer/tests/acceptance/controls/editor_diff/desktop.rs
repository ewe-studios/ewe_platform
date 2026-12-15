//! Register each comparison with a fresh simulated desktop fixture.

use super::{infra::SimulatedEditorDiff, spec::EditorDiffSpec};
use foundation_core::valtron::{block_on_future_scoped, valtron_test};

macro_rules! register_case {
    ($scenario:ident, $server:literal, $width:literal) => {
        #[valtron_test]
        fn $scenario() {
            block_on_future_scoped(async {
                let mut fixture = SimulatedEditorDiff::setup($server, $width).await;
                EditorDiffSpec::new(fixture.driver()).$scenario().await;
            });
        }
    };
}

macro_rules! register_scenarios {
    ($($scenario:ident),+ $(,)?) => {
        mod desktop_local {
            mod wide {
                use super::super::*;
                $(register_case!($scenario, false, 1320.);)+
            }

            mod narrow {
                use super::super::*;
                $(register_case!($scenario, false, 640.);)+
            }
        }

        mod desktop_in_process_server {
            mod wide {
                use super::super::*;
                $(register_case!($scenario, true, 1320.);)+
            }

            mod narrow {
                use super::super::*;
                $(register_case!($scenario, true, 640.);)+
            }
        }
    };
}

register_scenarios!(
    showing_line_numbers_preserves_labeled_source_rows,
    hiding_line_numbers_preserves_labeled_source_rows,
    scrolling_down_moves_both_sources_under_fixed_headings,
    scrolling_up_returns_both_sources_to_the_start,
);
