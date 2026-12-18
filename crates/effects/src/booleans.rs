//! The path booleans the solids need, from `craft-pathops`, on the crate's own path model, through
//! `craft-geom`'s path model that `craft-pathops` takes. `craft-pathops` bounds its work by its
//! `Limits` and returns an error for input it refuses.

#[cfg(test)]
pub(crate) use craft_pathops::PathOpsError;
pub(crate) use craft_pathops::{BoolOp, DEFAULT_PRECISION};

use crate::geom::{FillRule, PathData};

/// `path` in `craft-geom`'s path model, through `kurbo::BezPath`.
fn to_geom(path: &PathData) -> craft_geom::PathData {
    craft_geom::PathData::from_bezpath(&path.to_bezpath())
}

/// `path` back in the crate's own path model.
fn from_geom(path: &craft_geom::PathData) -> PathData {
    PathData::from_bezpath(&path.to_bezpath())
}

/// The union of the filled areas of `paths`, each read with its fill rule.
pub(crate) fn try_unite_all_with(paths: &[(&PathData, FillRule)], precision: f64) -> Result<PathData, craft_pathops::PathOpsError> {
    let owned: Vec<(craft_geom::PathData, FillRule)> = paths.iter().map(|(p, rule)| (to_geom(p), *rule)).collect();
    let borrowed: Vec<(&craft_geom::PathData, FillRule)> = owned.iter().map(|(p, rule)| (p, *rule)).collect();
    craft_pathops::try_unite_all_with(&borrowed, precision).map(|u| from_geom(&u))
}

/// `a op b`.
pub(crate) fn try_boolean(
    a: &PathData,
    a_rule: FillRule,
    b: &PathData,
    b_rule: FillRule,
    op: BoolOp,
    precision: f64,
) -> Result<PathData, craft_pathops::PathOpsError> {
    craft_pathops::try_boolean(&to_geom(a), a_rule, &to_geom(b), b_rule, op, precision).map(|p| from_geom(&p))
}

/// The exact filled area of `path`.
#[cfg(test)]
pub(crate) fn area(path: &PathData, rule: FillRule) -> f64 {
    craft_pathops::area(&to_geom(path), rule)
}
