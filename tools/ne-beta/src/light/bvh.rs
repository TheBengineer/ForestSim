//! Bounding-volume hierarchy over axis-aligned boxes, queried with rays (T12).
//!
//! The R0 tracer builds one BVH over the crowns of the base torus block. A ray
//! is tested against the boxes in its own (translated) frame, so the hierarchy
//! is never copied for the periodic images of the block. The query is conservative:
//! it returns every item whose box the segment `o + t·d, 0 ≤ t ≤ t_max` touches,
//! and the caller then tests the exact crown geometry.

/// Axis-aligned box, m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    /// Lower corner, m.
    pub min: [f64; 3],
    /// Upper corner, m.
    pub max: [f64; 3],
}

impl Aabb {
    /// Box spanning two corners in any order.
    pub fn new(a: [f64; 3], b: [f64; 3]) -> Self {
        Aabb {
            min: [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])],
            max: [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])],
        }
    }

    /// Smallest box containing both.
    pub fn union(&self, other: &Aabb) -> Aabb {
        Aabb {
            min: [
                self.min[0].min(other.min[0]),
                self.min[1].min(other.min[1]),
                self.min[2].min(other.min[2]),
            ],
            max: [
                self.max[0].max(other.max[0]),
                self.max[1].max(other.max[1]),
                self.max[2].max(other.max[2]),
            ],
        }
    }

    /// Box centre, m.
    fn centre(&self) -> [f64; 3] {
        [
            0.5 * (self.min[0] + self.max[0]),
            0.5 * (self.min[1] + self.max[1]),
            0.5 * (self.min[2] + self.max[2]),
        ]
    }

    /// Whether the segment `o + t·d` for `t ∈ [0, t_max]` touches the box (slab test).
    pub fn hit_by_segment(&self, o: [f64; 3], d: [f64; 3], t_max: f64) -> bool {
        let mut t0 = 0.0_f64;
        let mut t1 = t_max;
        for axis in 0..3 {
            if d[axis].abs() < 1e-300 {
                if o[axis] < self.min[axis] || o[axis] > self.max[axis] {
                    return false;
                }
            } else {
                let inv = 1.0 / d[axis];
                let mut ta = (self.min[axis] - o[axis]) * inv;
                let mut tb = (self.max[axis] - o[axis]) * inv;
                if ta > tb {
                    std::mem::swap(&mut ta, &mut tb);
                }
                t0 = t0.max(ta);
                t1 = t1.min(tb);
                if t0 > t1 {
                    return false;
                }
            }
        }
        true
    }
}

/// Leaves hold at most this many items.
const LEAF_MAX: usize = 4;

#[derive(Clone, Copy, Debug)]
enum Node {
    /// Items `items[start..start + count]`.
    Leaf { bounds: Aabb, start: usize, count: usize },
    /// Children are node indices.
    Inner { bounds: Aabb, left: usize, right: usize },
}

/// Bounding-volume hierarchy over `n` items, each with one box. Items are
/// referred to by their index in the slice given to [`Bvh::build`].
#[derive(Clone, Debug)]
pub struct Bvh {
    nodes: Vec<Node>,
    items: Vec<usize>,
}

impl Bvh {
    /// Build by median split along the longest axis of the centroids.
    /// An empty input gives an empty hierarchy.
    pub fn build(boxes: &[Aabb]) -> Self {
        let mut bvh = Bvh {
            nodes: Vec::new(),
            items: (0..boxes.len()).collect(),
        };
        if !boxes.is_empty() {
            let n = boxes.len();
            bvh.build_range(boxes, 0, n);
        }
        bvh
    }

    /// Number of stored items.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether the hierarchy stores no items.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Bounds of the whole hierarchy, or `None` when empty.
    pub fn bounds(&self) -> Option<Aabb> {
        match self.nodes.last() {
            Some(Node::Leaf { bounds, .. }) | Some(Node::Inner { bounds, .. }) => Some(*bounds),
            None => None,
        }
    }

    /// Append the indices of items whose box the segment `o + t·d`, `t ∈ [0, t_max]`,
    /// may touch. `out` is not cleared. Conservative: a superset of the exact hits.
    pub fn query_segment(&self, boxes: &[Aabb], o: [f64; 3], d: [f64; 3], t_max: f64, out: &mut Vec<usize>) {
        if self.nodes.is_empty() {
            return;
        }
        let mut stack = vec![self.nodes.len() - 1];
        while let Some(idx) = stack.pop() {
            match self.nodes[idx] {
                Node::Leaf { bounds, start, count } => {
                    if bounds.hit_by_segment(o, d, t_max) {
                        for &item in &self.items[start..start + count] {
                            if boxes[item].hit_by_segment(o, d, t_max) {
                                out.push(item);
                            }
                        }
                    }
                }
                Node::Inner { bounds, left, right } => {
                    if bounds.hit_by_segment(o, d, t_max) {
                        stack.push(left);
                        stack.push(right);
                    }
                }
            }
        }
    }

    /// Build the node for `items[lo..hi]`; returns its node index.
    fn build_range(&mut self, boxes: &[Aabb], lo: usize, hi: usize) -> usize {
        let bounds = self.items[lo..hi]
            .iter()
            .map(|&i| boxes[i])
            .reduce(|a, b| a.union(&b))
            .expect("range is non-empty");
        if hi - lo <= LEAF_MAX {
            self.nodes.push(Node::Leaf {
                bounds,
                start: lo,
                count: hi - lo,
            });
            return self.nodes.len() - 1;
        }
        // Longest axis of the centroid spread.
        let mut cmin = [f64::INFINITY; 3];
        let mut cmax = [f64::NEG_INFINITY; 3];
        for &i in &self.items[lo..hi] {
            let c = boxes[i].centre();
            for a in 0..3 {
                cmin[a] = cmin[a].min(c[a]);
                cmax[a] = cmax[a].max(c[a]);
            }
        }
        let axis = (0..3)
            .max_by(|&a, &b| (cmax[a] - cmin[a]).partial_cmp(&(cmax[b] - cmin[b])).expect("finite boxes"))
            .expect("three axes");
        let mid = (lo + hi) / 2;
        self.items[lo..hi].select_nth_unstable_by(mid - lo, |&a, &b| {
            boxes[a].centre()[axis]
                .partial_cmp(&boxes[b].centre()[axis])
                .expect("finite boxes")
        });
        let left = self.build_range(boxes, lo, mid);
        let right = self.build_range(boxes, mid, hi);
        self.nodes.push(Node::Inner { bounds, left, right });
        self.nodes.len() - 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Deterministic pseudo-random boxes in `[0, 64)²` with heights in `[0, 30)`.
    fn boxes(n: usize) -> Vec<Aabb> {
        let mut s: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut next = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 11) as f64 / (1u64 << 53) as f64
        };
        (0..n)
            .map(|_| {
                let c = [64.0 * next(), 64.0 * next(), 30.0 * next()];
                let r = 0.5 + 3.0 * next();
                Aabb::new([c[0] - r, c[1] - r, c[2] - r], [c[0] + r, c[1] + r, c[2] + r])
            })
            .collect()
    }

    #[test]
    fn query_is_a_superset_of_brute_force_hits() {
        let bs = boxes(300);
        let bvh = Bvh::build(&bs);
        assert_eq!(bvh.len(), 300);
        let mut s: u64 = 12345;
        let mut next = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 11) as f64 / (1u64 << 53) as f64
        };
        for _ in 0..200 {
            let o = [64.0 * next(), 64.0 * next(), 0.0];
            let d = {
                let v = [next() - 0.5, next() - 0.5, 0.2 + next()];
                let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                [v[0] / n, v[1] / n, v[2] / n]
            };
            let tmax = 40.0;
            let mut got = Vec::new();
            bvh.query_segment(&bs, o, d, tmax, &mut got);
            got.sort_unstable();
            got.dedup();
            // Brute force with the same slab test on every box.
            let brute: Vec<usize> = (0..bs.len()).filter(|&i| bs[i].hit_by_segment(o, d, tmax)).collect();
            for i in &brute {
                assert!(got.binary_search(i).is_ok(), "BVH missed item {i}");
            }
            assert_eq!(got, brute, "BVH returns exactly the boxes the segment touches");
        }
    }

    #[test]
    fn empty_hierarchy_and_single_item() {
        let empty = Bvh::build(&[]);
        assert!(empty.is_empty() && empty.bounds().is_none());
        let mut out = Vec::new();
        empty.query_segment(&[], [0.0; 3], [0.0, 0.0, 1.0], 10.0, &mut out);
        assert!(out.is_empty());

        let one = [Aabb::new([-1.0, -1.0, 2.0], [1.0, 1.0, 4.0])];
        let bvh = Bvh::build(&one);
        bvh.query_segment(&one, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 10.0, &mut out);
        assert_eq!(out, vec![0]);
        out.clear();
        // Segment stops short of the box.
        bvh.query_segment(&one, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 1.0, &mut out);
        assert!(out.is_empty());
    }

    #[test]
    fn slab_test_handles_axis_parallel_rays() {
        let b = Aabb::new([0.0, 0.0, 0.0], [1.0, 1.0, 1.0]);
        assert!(b.hit_by_segment([0.5, 0.5, -5.0], [0.0, 0.0, 1.0], 10.0));
        assert!(!b.hit_by_segment([1.5, 0.5, -5.0], [0.0, 0.0, 1.0], 10.0));
        assert!(!b.hit_by_segment([0.5, 0.5, 2.0], [0.0, 0.0, 1.0], 10.0));
    }
}
