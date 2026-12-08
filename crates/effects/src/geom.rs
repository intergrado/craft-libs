// Copyright (c) 2026 ArtCraft Team and the craft-libs contributors. MIT OR Apache-2.0.

//! The anchor-and-handle path model the solids are built on, kept private: the public functions take
//! and return [`kurbo::BezPath`].
//!
//! The types and their conversions to and from `BezPath` are the parts the solids use of the path
//! model of storytold/craft-libs `crates/geom/src/path.rs` (itself carved from VectorCraft), at
//! 91e416000a06d4bab34a2ad94e2de47a59b0a904, the revision VectorCraft's `three-d` was built against.

pub use craft_pathops::FillRule;
pub use kurbo::{Affine, BezPath, CubicBez, ParamCurve, ParamCurveExtrema, PathEl, PathSeg, Point, Rect, Shape, Vec2};

/// A subpath's anchors, as the tests carved from VectorCraft write them.
#[cfg(test)]
macro_rules! anchors {
    ($($t:tt)*) => {
        vec![$($t)*]
    };
}
#[cfg(test)]
pub(crate) use anchors;

/// Handles closer to their anchor than this count as no handle.
const EPS: f64 = 1e-9;

/// A segment with a control point past this in x or y is measured by its control points: its
/// extrema cannot be computed without overflowing.
const EXTREMA_LIMIT: f64 = f64::MAX / 16.0;

/// How an anchor's handles behave.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnchorKind {
    /// Handles move independently (or there are none).
    #[default]
    Corner,
    /// Handles stay collinear.
    Smooth,
}

/// One anchor point with absolute handle positions. A handle equal to `p` means "no handle".
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anchor {
    pub p: Point,
    pub h_in: Point,
    pub h_out: Point,
    pub kind: AnchorKind,
}

impl Anchor {
    /// A corner anchor without handles.
    pub fn corner(p: Point) -> Self {
        Self { p, h_in: p, h_out: p, kind: AnchorKind::Corner }
    }

    /// A smooth anchor with a symmetric out handle `out` (the in handle is mirrored).
    #[cfg(test)]
    pub fn smooth(p: Point, out: Point) -> Self {
        Self { p, h_in: p - (out - p), h_out: out, kind: AnchorKind::Smooth }
    }

    pub fn with_handles(p: Point, h_in: Point, h_out: Point) -> Self {
        let (a, b) = (h_in - p, h_out - p);
        let collinear = a.cross(b).abs() <= 1e-6 * a.hypot().max(1.0) * b.hypot().max(1.0) && a.dot(b) < 0.0;
        let kind = if collinear && h_in.distance(p) > EPS && h_out.distance(p) > EPS { AnchorKind::Smooth } else { AnchorKind::Corner };
        Self { p, h_in, h_out, kind }
    }

    fn has_in(&self) -> bool {
        self.h_in.distance(self.p) > EPS
    }

    fn has_out(&self) -> bool {
        self.h_out.distance(self.p) > EPS
    }
}

/// An open or closed run of anchors.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SubPath {
    pub anchors: Vec<Anchor>,
    pub closed: bool,
}

impl SubPath {
    pub fn new(anchors: Vec<Anchor>, closed: bool) -> Self {
        Self { anchors, closed }
    }

    /// Polyline from points.
    pub fn polyline(points: &[Point], closed: bool) -> Self {
        Self { anchors: points.iter().map(|&p| Anchor::corner(p)).collect(), closed }
    }

    /// Number of segments (a closed path has one more, back to the start).
    pub fn segment_count(&self) -> usize {
        let n = self.anchors.len();
        match (n, self.closed) {
            (0 | 1, _) => 0,
            (_, true) => n,
            (_, false) => n - 1,
        }
    }

    /// The anchors that segment `i` joins, `i` taken round the path.
    fn ends(&self, i: usize) -> (Anchor, Anchor) {
        let n = self.anchors.len().max(1);
        let at = |k: usize| self.anchors.get(k % n).copied().unwrap_or(Anchor::corner(Point::ZERO));
        (at(i), at(i % n + 1))
    }

    /// Segment `i` as a cubic (lines are cubics with handles on the anchors).
    pub fn segment(&self, i: usize) -> CubicBez {
        let (a, b) = self.ends(i);
        CubicBez::new(a.p, a.h_out, b.h_in, b.p)
    }

    /// True if segment `i` is a straight line.
    pub fn segment_is_line(&self, i: usize) -> bool {
        let (a, b) = self.ends(i);
        !a.has_out() && !b.has_in()
    }

    pub fn to_bezpath_into(&self, out: &mut BezPath) {
        let Some(first) = self.anchors.first() else { return };
        out.move_to(first.p);
        for i in 0..self.segment_count() {
            let c = self.segment(i);
            if self.segment_is_line(i) {
                out.line_to(c.p3);
            } else {
                out.curve_to(c.p1, c.p2, c.p3);
            }
        }
        if self.closed {
            out.close_path();
        }
    }
}

/// A (possibly multi-subpath) path.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PathData {
    pub subpaths: Vec<SubPath>,
}

impl PathData {
    pub fn new(subpaths: Vec<SubPath>) -> Self {
        Self { subpaths }
    }

    pub fn single(sp: SubPath) -> Self {
        Self { subpaths: vec![sp] }
    }

    pub fn to_bezpath(&self) -> BezPath {
        let mut bp = BezPath::new();
        for sp in &self.subpaths {
            sp.to_bezpath_into(&mut bp);
        }
        bp
    }

    /// Convert a kurbo path to anchors. Quadratics are elevated to cubics.
    pub fn from_bezpath(bp: &BezPath) -> Self {
        let mut subpaths: Vec<SubPath> = Vec::new();
        let mut cur: Option<SubPath> = None;
        let mut last = Point::ZERO;
        for el in bp.elements() {
            match *el {
                PathEl::MoveTo(p) => {
                    if let Some(sp) = cur.take()
                        && !sp.anchors.is_empty()
                    {
                        subpaths.push(sp);
                    }
                    cur = Some(SubPath::new(vec![Anchor::corner(p)], false));
                    last = p;
                }
                PathEl::LineTo(p) => {
                    let sp = cur.get_or_insert_with(|| SubPath::new(vec![Anchor::corner(last)], false));
                    sp.anchors.push(Anchor::corner(p));
                    last = p;
                }
                PathEl::QuadTo(q, p) => {
                    let c1 = last + (q - last) * (2.0 / 3.0);
                    let c2 = p + (q - p) * (2.0 / 3.0);
                    push_curve(&mut cur, last, c1, c2, p);
                    last = p;
                }
                PathEl::CurveTo(c1, c2, p) => {
                    push_curve(&mut cur, last, c1, c2, p);
                    last = p;
                }
                PathEl::ClosePath => {
                    if let Some(mut sp) = cur.take() {
                        close(&mut sp);
                        last = sp.anchors.first().map(|a| a.p).unwrap_or(last);
                        subpaths.push(sp);
                    }
                }
            }
        }
        if let Some(mut sp) = cur
            && !sp.anchors.is_empty()
        {
            classify(&mut sp);
            subpaths.push(sp);
        }
        Self { subpaths }
    }

    /// Tight geometric bounds (curve extrema, not control points). A subpath of one anchor has no
    /// segment, and the box also holds that anchor's point.
    pub fn bounds(&self) -> Option<Rect> {
        let mut bbox: Option<Rect> = None;
        let mut add = |r: Rect| bbox = Some(bbox.map_or(r, |bb| bb.union(r)));
        for sp in &self.subpaths {
            if sp.segment_count() == 0
                && let Some(a) = sp.anchors.first()
            {
                add(Rect::from_points(a.p, a.p));
            }
            for i in 0..sp.segment_count() {
                let c = sp.segment(i);
                add(segment_bounds(if sp.segment_is_line(i) { PathSeg::Line(kurbo::Line::new(c.p0, c.p3)) } else { PathSeg::Cubic(c) }));
            }
        }
        bbox
    }
}

/// Close `sp` as a `ClosePath` does: a closing anchor that repeats the start is merged into it.
fn close(sp: &mut SubPath) {
    // A loop of one curve has only two anchors: merging it would leave no segment, erasing the
    // loop. A contour whose anchors and handles all sit on one point has zero length, and becomes
    // that one point.
    if let Some(p) = sp.anchors.first().map(|a| a.p)
        && sp.anchors.iter().all(|a| [a.p, a.h_in, a.h_out].iter().all(|q| *q == p))
    {
        sp.anchors.truncate(1);
    } else if sp.anchors.len() > 2
        && let (Some(first), Some(lastp)) = (sp.anchors.first().map(|a| a.p), sp.anchors.last().map(|a| a.p))
        && first.distance(lastp) < 1e-7
        && let Some(l) = sp.anchors.pop()
        && let Some(a0) = sp.anchors.first_mut()
    {
        a0.h_in = l.h_in;
    }
    sp.closed = true;
    classify(sp);
}

/// Set each anchor's kind from where its handles are.
fn classify(sp: &mut SubPath) {
    for a in &mut sp.anchors {
        *a = Anchor::with_handles(a.p, a.h_in, a.h_out);
    }
}

/// The box of `seg` as kurbo measures it (start, end and extrema), except that a segment with a
/// control point too far out to measure that way is measured by its control points.
fn segment_bounds(seg: PathSeg) -> Rect {
    let pts = match seg {
        PathSeg::Line(l) => [l.p0, l.p1, l.p1, l.p1],
        PathSeg::Quad(q) => [q.p0, q.p1, q.p2, q.p2],
        PathSeg::Cubic(c) => [c.p0, c.p1, c.p2, c.p3],
    };
    if pts.iter().all(|p| p.x.abs() <= EXTREMA_LIMIT && p.y.abs() <= EXTREMA_LIMIT) {
        ParamCurveExtrema::bounding_box(&seg)
    } else {
        pts.iter().fold(Rect::from_points(pts[0], pts[0]), |r, &p| r.union_pt(p))
    }
}

fn push_curve(cur: &mut Option<SubPath>, last: Point, c1: Point, c2: Point, p: Point) {
    let sp = cur.get_or_insert_with(|| SubPath::new(vec![Anchor::corner(last)], false));
    if let Some(a) = sp.anchors.last_mut() {
        a.h_out = c1;
    }
    sp.anchors.push(Anchor { p, h_in: c2, h_out: p, kind: AnchorKind::Corner });
}
