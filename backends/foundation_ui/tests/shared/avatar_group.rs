use std::num::NonZeroUsize;

use foundation_ui::components::visuals::{Avatar, AvatarGroup};

#[test]
fn avatar_group_keeps_the_first_three_and_counts_only_hidden_people() {
    let members = [
        "Ada Lee", "Ben Ray", "Cam Wu", "Dan Yu", "Eve Jin", "Flo Sun",
    ]
    .map(|name| (Avatar::new(name, name), None));
    let group = AvatarGroup::new("team", NonZeroUsize::new(3).unwrap());
    let counted = group.clone().with_overflow("remaining");
    for (view, expected) in [
        (group.render(&members), &["AL", "BR", "CW"][..]),
        (counted.render(&members[..3]), &["AL", "BR", "CW"]),
        (counted.render(&members), &["AL", "BR", "CW", "+3"]),
    ] {
        let labels = view
            .children
            .iter()
            .map(|child| child.children[0].text.as_ref().unwrap().as_ref())
            .collect::<Vec<_>>();
        assert_eq!(labels, expected);
    }
}
