use foundation_ui_traits::{ATTR_NAMES, TAG_NAMES};
use foundation_ui_wire::{
    vocab::{
        vocab_version, VocabVersion, MOBILE_VOCABULARY_VERSION, VOCABULARY_VERSION, VOCAB_VERSIONS,
    },
    writer::ClientCaps,
    BehaviourId, EventId, MobileBehaviourId, NativeCommandId, NodeKind, Platform, PropId,
    WebBehaviourId,
};

#[test]
fn last_row_matches_the_enums() {
    let current = VocabVersion {
        version: VOCABULARY_VERSION,
        max_node_kind: NodeKind::ENUM_MAX,
        max_prop_id: PropId::ENUM_MAX,
        max_event_id: EventId::ENUM_MAX,
        max_tag_id: u16::try_from(TAG_NAMES.len()).unwrap(),
        max_attr_id: u16::try_from(ATTR_NAMES.len()).unwrap(),
        max_native_command: NativeCommandId::ENUM_MAX,
        max_behaviour: BehaviourId::ENUM_MAX,
        max_web_behaviour: WebBehaviourId::ENUM_MAX,
        max_mobile_behaviour: MobileBehaviourId::ENUM_MAX,
    };
    assert_eq!(VOCAB_VERSIONS.last(), Some(&current));
    assert_eq!(vocab_version(VOCABULARY_VERSION), Some(&current));
}

#[test]
fn unknown_version_has_no_row() {
    assert_eq!(vocab_version(0), None);
    assert_eq!(vocab_version(99), None);
}

#[test]
fn rows_never_decrease() {
    assert_eq!(
        vocab_version(1),
        Some(&VocabVersion {
            version: 1,
            max_node_kind: 10,
            max_prop_id: 16,
            max_event_id: 5,
            max_tag_id: 114,
            max_attr_id: 81,
            max_native_command: 3,
            max_behaviour: 0,
            max_web_behaviour: 0,
            max_mobile_behaviour: 0,
        }),
    );
    for rows in VOCAB_VERSIONS.windows(2) {
        let previous = &rows[0];
        let next = &rows[1];
        assert!(previous.version < next.version);
        assert!(previous.max_node_kind <= next.max_node_kind);
        assert!(previous.max_prop_id <= next.max_prop_id);
        assert!(previous.max_event_id <= next.max_event_id);
        assert!(previous.max_tag_id <= next.max_tag_id);
        assert!(previous.max_attr_id <= next.max_attr_id);
        assert!(previous.max_native_command <= next.max_native_command);
        assert!(previous.max_behaviour <= next.max_behaviour);
        assert!(previous.max_web_behaviour <= next.max_web_behaviour);
        assert!(previous.max_mobile_behaviour <= next.max_mobile_behaviour);
    }
}

#[test]
fn native_mobile_caps_advertise_drawing_and_scroll_viewport() {
    for platform in [Platform::Ios, Platform::Android] {
        let caps = ClientCaps::native_current(platform);
        assert_eq!(caps.vocabulary_version, MOBILE_VOCABULARY_VERSION);
        assert_eq!(caps.vocabulary_version, 18);
        let vocabulary = vocab_version(caps.vocabulary_version).unwrap();
        assert_eq!(vocabulary.max_node_kind, NodeKind::RANGE_SLIDER.0);
        assert_eq!(vocabulary.max_node_kind, 36);
        assert_eq!(vocabulary.max_prop_id, PropId::DRAWING.0);
        assert_eq!(vocabulary.max_prop_id, 28);
        assert_eq!(vocabulary.max_event_id, EventId::SCROLL_VIEWPORT.0);
        assert_eq!(vocabulary.max_event_id, 6);
    }
    let desktop = ClientCaps::native_current(Platform::Desktop);
    assert_eq!(desktop.vocabulary_version, VOCABULARY_VERSION);
    assert_eq!(
        vocab_version(desktop.vocabulary_version)
            .unwrap()
            .max_node_kind,
        NodeKind::ENUM_MAX
    );
}

#[test]
fn range_slider_and_non_linear_scale_extend_version_sixteen() {
    let previous = vocab_version(16).unwrap();
    assert_eq!(previous.max_node_kind, NodeKind::COMMAND.0);
    assert_eq!(previous.max_prop_id, PropId::EXPANDED.0);
    let released = vocab_version(17).unwrap();
    assert_eq!(released.max_node_kind, NodeKind::RANGE_SLIDER.0);
    assert_eq!(released.max_prop_id, PropId::SLIDER_SCALE.0);
    assert_eq!(released.max_event_id, EventId::BLUR.0);
    let current = vocab_version(VOCABULARY_VERSION).unwrap();
    assert_eq!(current.max_node_kind, released.max_node_kind);
    assert_eq!(current.max_prop_id, PropId::DRAWING.0);
    assert_eq!(current.max_event_id, EventId::SCROLL_VIEWPORT.0);
}
