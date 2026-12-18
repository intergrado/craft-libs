//! What the builders take as a shape.

use std::borrow::Cow;

use crate::geom::{BezPath, FillRule, PathData};

/// A path a solid is built from: a [`kurbo::BezPath`]. Open subpaths are closed by a straight line
/// where a filled shape is needed, as a renderer fills them. The trait is sealed: the other
/// implementation is the crate's own path model.
pub trait SolidPath: sealed::Sealed {}

impl SolidPath for BezPath {}
impl SolidPath for PathData {}

mod sealed {
    use std::borrow::Cow;

    use crate::geom::{BezPath, PathData};

    pub trait Sealed {
        /// The path in the model the builders read.
        fn data(&self) -> Cow<'_, PathData>;
    }

    impl Sealed for BezPath {
        fn data(&self) -> Cow<'_, PathData> {
            Cow::Owned(PathData::from_bezpath(self))
        }
    }

    impl Sealed for PathData {
        fn data(&self) -> Cow<'_, PathData> {
            Cow::Borrowed(self)
        }
    }
}

/// `path` in the model the builders read.
pub(crate) fn data<P: SolidPath + ?Sized>(path: &P) -> Cow<'_, PathData> {
    sealed::Sealed::data(path)
}

/// Each of `shapes` in the model the builders read.
pub(crate) fn each<'a, P: SolidPath + ?Sized>(shapes: &[(&'a P, FillRule)]) -> Vec<(Cow<'a, PathData>, FillRule)> {
    shapes.iter().map(|(path, rule)| (data(*path), *rule)).collect()
}

/// `owned` ([`each`]) as the builders take it.
pub(crate) fn refs<'a>(owned: &'a [(Cow<'_, PathData>, FillRule)]) -> Vec<(&'a PathData, FillRule)> {
    owned.iter().map(|(path, rule)| (&**path, *rule)).collect()
}
