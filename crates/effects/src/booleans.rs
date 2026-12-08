//! The path booleans the solids need, from `craft-pathops`, on the crate's own path model.
//! `craft-pathops` bounds its own work and returns an error for input it refuses.

#[cfg(test)]
pub(crate) use craft_pathops::PathOpsError;
pub(crate) use craft_pathops::{BoolOp, DEFAULT_PRECISION};

use crate::geom::{BezPath, FillRule, PathData};

/// The union of the filled areas of `paths`, each read with its fill rule.
pub(crate) fn try_unite_all_with(paths: &[(&PathData, FillRule)], precision: f64) -> Result<PathData, craft_pathops::PathOpsError> {
    let owned: Vec<(BezPath, FillRule)> = paths.iter().map(|(p, rule)| (p.to_bezpath(), *rule)).collect();
    let borrowed: Vec<(&BezPath, FillRule)> = owned.iter().map(|(p, rule)| (p, *rule)).collect();
    craft_pathops::try_unite_all_with(&borrowed, precision).map(|u| PathData::from_bezpath(&u))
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
    craft_pathops::try_boolean(&a.to_bezpath(), a_rule, &b.to_bezpath(), b_rule, op, precision).map(|p| PathData::from_bezpath(&p))
}

/// The exact filled area of `path`.
#[cfg(test)]
pub(crate) fn area(path: &PathData, rule: FillRule) -> f64 {
    craft_pathops::area(&path.to_bezpath(), rule)
}
