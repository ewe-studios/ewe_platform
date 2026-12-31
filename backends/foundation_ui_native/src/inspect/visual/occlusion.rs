//! One-pass `O(n log n)` Depth-First Search (DFS) paint-order occlusion index.
//!
//! Each node in a rendered snapshot receives a pre-order `start` index and a
//! post-order `end` index during one DFS traversal. A node `B` is painted after
//! node `A` and is not a descendant of `A` if and only if `B.start > A.end`.
//! A segment tree over opaque occluder bounding boxes prunes non-overlapping
//! subtrees so point-occlusion queries run in `O(log n)` time on typical trees.

use std::collections::HashMap;

/// Axis-aligned rectangle in logical or device pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OcclusionRect {
    /// Left coordinate in pixels.
    pub x: f64,
    /// Top coordinate in pixels.
    pub y: f64,
    /// Rectangle width in pixels.
    pub width: f64,
    /// Rectangle height in pixels.
    pub height: f64,
}

impl OcclusionRect {
    /// Create a rectangle from origin and size.
    #[must_use]
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Return `true` when the rectangle has positive finite area.
    #[must_use]
    pub fn is_non_empty(self) -> bool {
        self.x.is_finite()
            && self.y.is_finite()
            && self.width.is_finite()
            && self.height.is_finite()
            && self.width > 0.0
            && self.height > 0.0
    }

    /// Return `true` when `(px, py)` lies inside this rectangle (`[x, x+w) x [y, y+h)`).
    #[must_use]
    pub fn contains_point(self, px: f64, py: f64) -> bool {
        self.is_non_empty()
            && px >= self.x
            && px < self.x + self.width
            && py >= self.y
            && py < self.y + self.height
    }

    /// Return the right edge (`x + width`).
    #[must_use]
    pub fn right(self) -> f64 {
        self.x + self.width
    }

    /// Return the bottom edge (`y + height`).
    #[must_use]
    pub fn bottom(self) -> f64 {
        self.y + self.height
    }
}

/// Input node in a rendered snapshot tree used to build an [`OcclusionIndex`].
#[derive(Clone, Debug, PartialEq)]
pub struct OcclusionNodeInput {
    /// Unique identifier for this node inside the snapshot.
    pub id: String,
    /// Painted bounds of this node.
    pub bounds: OcclusionRect,
    /// Whether this node can occlude earlier-painted nodes beneath it.
    pub opaque: bool,
    /// Child nodes painted in order inside this node.
    pub children: Vec<Self>,
}

impl OcclusionNodeInput {
    /// Create a leaf node input with no children.
    #[must_use]
    pub fn leaf(id: impl Into<String>, bounds: OcclusionRect, opaque: bool) -> Self {
        Self {
            id: id.into(),
            bounds,
            opaque,
            children: Vec::new(),
        }
    }

    /// Attach child nodes in paint order.
    #[must_use]
    pub fn with_children(mut self, children: Vec<Self>) -> Self {
        self.children = children;
        self
    }
}

/// Describing an opaque node that covers a queried point on an earlier-painted target.
#[derive(Clone, Debug, PartialEq)]
pub struct OcclusionHit {
    /// Identifier of the covering node.
    pub occluder_id: String,
    /// Pre-order DFS paint index of the covering node.
    pub paint_order: usize,
    /// Painted bounding rectangle of the covering node.
    pub bounds: OcclusionRect,
}

#[derive(Clone, Copy, Debug)]
struct BBox {
    min_x: f64,
    min_y: f64,
    max_x: f64,
    max_y: f64,
}

impl BBox {
    fn from_rect(rect: OcclusionRect) -> Self {
        Self {
            min_x: rect.x,
            min_y: rect.y,
            max_x: rect.right(),
            max_y: rect.bottom(),
        }
    }

    fn union(self, other: Self) -> Self {
        Self {
            min_x: self.min_x.min(other.min_x),
            min_y: self.min_y.min(other.min_y),
            max_x: self.max_x.max(other.max_x),
            max_y: self.max_y.max(other.max_y),
        }
    }

    fn contains_point(self, px: f64, py: f64) -> bool {
        px >= self.min_x && px < self.max_x && py >= self.min_y && py < self.max_y
    }
}

/// One-pass DFS occlusion index with bounding-box segment-tree pruning.
#[derive(Clone, Debug)]
pub struct OcclusionIndex {
    intervals: HashMap<String, (usize, usize)>,
    occluders: Vec<OcclusionHit>,
    tree: Vec<Option<BBox>>,
}

impl OcclusionIndex {
    /// Build an occlusion index from snapshot roots in one DFS pass.
    ///
    /// Build complexity is `O(n log n)` worst-case and `O(n)` when roots are
    /// already in paint order.
    #[must_use]
    pub fn from_roots(roots: &[OcclusionNodeInput]) -> Self {
        let mut intervals = HashMap::new();
        let mut occluders = Vec::new();
        let mut clock: usize = 0;

        for root in roots {
            visit_node(root, &mut clock, &mut intervals, &mut occluders);
        }

        // Guarantee monotonic paint-order sort for binary search (`O(n log n)`).
        occluders.sort_by_key(|hit| hit.paint_order);

        let tree = if occluders.is_empty() {
            Vec::new()
        } else {
            let mut nodes = vec![None; occluders.len().saturating_mul(4).max(1)];
            build_segment_tree(&occluders, &mut nodes, 1, 0, occluders.len() - 1);
            nodes
        };

        Self {
            intervals,
            occluders,
            tree,
        }
    }

    /// Return the DFS `(start, end)` paint interval recorded for `id`.
    #[must_use]
    pub fn node_interval(&self, id: &str) -> Option<(usize, usize)> {
        self.intervals.get(id).copied()
    }

    /// Return the number of opaque occluders indexed in this snapshot.
    #[must_use]
    pub fn occluder_count(&self) -> usize {
        self.occluders.len()
    }

    /// Return the topmost (latest-painted) non-descendant occluder covering `(x, y)`
    /// over `target_id`, or `None` when the point is unobstructed.
    #[must_use]
    pub fn occluder_at(&self, target_id: &str, x: f64, y: f64) -> Option<&OcclusionHit> {
        if !x.is_finite() || !y.is_finite() || self.occluders.is_empty() {
            return None;
        }
        let (_, target_end) = self.intervals.get(target_id).copied()?;
        let first_after = self
            .occluders
            .partition_point(|hit| hit.paint_order <= target_end);
        if first_after >= self.occluders.len() {
            return None;
        }
        let last_idx = self.occluders.len() - 1;
        let hit_idx = self.query_topmost(1, 0, last_idx, first_after, last_idx, x, y)?;
        self.occluders.get(hit_idx)
    }

    /// Return `true` when any later-painted non-descendant opaque node covers `(x, y)`
    /// on `target_id`.
    #[must_use]
    pub fn is_occluded(&self, target_id: &str, x: f64, y: f64) -> bool {
        self.occluder_at(target_id, x, y).is_some()
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Recursive segment-tree query threads index bounds and point coordinates"
    )]
    fn query_topmost(
        &self,
        node: usize,
        left: usize,
        right: usize,
        query_left: usize,
        query_right: usize,
        px: f64,
        py: f64,
    ) -> Option<usize> {
        if query_left > right || query_right < left {
            return None;
        }
        let bbox = self.tree.get(node).copied().flatten()?;
        if !bbox.contains_point(px, py) {
            return None;
        }
        if left == right {
            return self.occluders[left]
                .bounds
                .contains_point(px, py)
                .then_some(left);
        }
        let mid = left + (right - left) / 2;
        // Visit the right child first so the latest-painted (topmost) occluder wins.
        if let Some(found) = self.query_topmost(
            node * 2 + 1,
            mid + 1,
            right,
            query_left,
            query_right,
            px,
            py,
        ) {
            return Some(found);
        }
        self.query_topmost(node * 2, left, mid, query_left, query_right, px, py)
    }
}

fn visit_node(
    node: &OcclusionNodeInput,
    clock: &mut usize,
    intervals: &mut HashMap<String, (usize, usize)>,
    occluders: &mut Vec<OcclusionHit>,
) {
    let start = *clock;
    *clock = clock.saturating_add(1);

    if node.opaque && node.bounds.is_non_empty() {
        occluders.push(OcclusionHit {
            occluder_id: node.id.clone(),
            paint_order: start,
            bounds: node.bounds,
        });
    }

    for child in &node.children {
        visit_node(child, clock, intervals, occluders);
    }

    let end = clock.saturating_sub(1);
    intervals.insert(node.id.clone(), (start, end));
}

fn build_segment_tree(
    occluders: &[OcclusionHit],
    tree: &mut [Option<BBox>],
    node: usize,
    left: usize,
    right: usize,
) -> Option<BBox> {
    let bbox = if left == right {
        Some(BBox::from_rect(occluders[left].bounds))
    } else {
        let mid = left + (right - left) / 2;
        let left_box = build_segment_tree(occluders, tree, node * 2, left, mid);
        let right_box = build_segment_tree(occluders, tree, node * 2 + 1, mid + 1, right);
        match (left_box, right_box) {
            (Some(a), Some(b)) => Some(a.union(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        }
    };
    if let Some(slot) = tree.get_mut(node) {
        *slot = bbox;
    }
    bbox
}
