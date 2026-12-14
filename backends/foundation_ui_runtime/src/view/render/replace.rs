use super::{
    frame_tree, queue, ActionReceiver, ActionResult, Context, Html, LowerError, MountedView,
    PlaceT, PlacementKind, Serialize, Target, ViewIds, FIRST_MOUNTED_NODE,
};

impl MountedView {
    /// Replace a named subtree and track the new identities of its elements.
    /// The replacement root keeps the target name. Elements outside the subtree keep their identities.
    /// # Errors
    /// Return an error for a different mount, an absent target, a duplicate name or an invalid replacement.
    pub fn replace_named<S: Serialize + ?Sized>(
        &mut self,
        ctx: &Context,
        out: &ActionReceiver,
        name: &str,
        html: &Html,
        state: Option<&S>,
    ) -> ActionResult {
        let ids = ctx.get::<ViewIds>().ok_or(LowerError::BadTarget)?;
        if !std::sync::Arc::ptr_eq(&self.ids.0, &ids.0) {
            return Err(LowerError::BadTarget.into());
        }
        let &(target, _) = self.nodes.get(name).ok_or(LowerError::BadTarget)?;
        let tree = frame_tree(ctx, html, FIRST_MOUNTED_NODE, None)?;
        let replacement = Self::from_tree(&tree, ids);
        if replacement
            .nodes
            .get(name)
            .is_none_or(|(id, _)| *id != tree.root)
        {
            return Err(LowerError::BadTarget.into());
        }
        let is_inside = |mut id| loop {
            if id == target {
                break true;
            }
            let Some(&parent) = self.parents.get(&id) else {
                break false;
            };
            id = parent;
        };
        let mut names = self.nodes.clone();
        names.retain(|_, (id, _)| !is_inside(*id));
        for (name, node) in replacement.nodes {
            if names.insert(name, node).is_some() {
                return Err(LowerError::BadTarget.into());
            }
        }
        let mut parents = self.parents.clone();
        parents.retain(|id, _| !is_inside(*id));
        parents.extend(replacement.parents);
        if let Some(parent) = self.parents.get(&target) {
            parents.insert(tree.root, *parent);
        }
        let placement = table!(PlaceT {
            kind: PlacementKind::Swap,
            target: Some(Target::Named(format!("#{name}")).wire()?),
            root_node: tree.root
        });
        queue(out, tree, Some(placement), state)?;
        self.nodes = names;
        self.parents = parents;
        Ok(())
    }
}
