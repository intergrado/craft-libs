//! The crate as an app uses it: `kurbo` paths in, faces with their shading out. The tests carved from
//! VectorCraft, beside the sources, feed the builders the crate's private path model.

use craft_effects::kurbo::{Circle, PathEl, Shape};
use craft_effects::{
    BezPath, Extrude, FillRule, PlanarFace, Rect, Revolve, Shadow, ShadowCaster, View, extrude, extrude_shadowed, revolve, visible_faces,
};

const SQUARE: Rect = Rect::new(0.0, 0.0, 100.0, 100.0);

fn square() -> BezPath {
    SQUARE.to_path(0.1)
}

fn turned() -> View {
    View { rotation_x: 20.0, rotation_y: 30.0, rotation_z: 0.0, perspective: 0.0, ..View::default() }
}

fn deep() -> Extrude {
    Extrude { depth: 40.0, ..Extrude::default() }
}

#[test]
fn a_square_is_extruded_and_projected() {
    let facets = extrude(&square(), FillRule::NonZero, SQUARE, deep(), turned()).unwrap();

    // Back to front, so the front cap is painted last.
    assert!(facets.windows(2).all(|pair| pair[0].depth <= pair[1].depth));
    let front = facets.last().unwrap();
    assert_eq!(front.end, Some(PlanarFace::Front));
    // Without perspective the cap's area shrinks by how far it is turned from the viewer.
    let facing = 20.0_f64.to_radians().cos() * 30.0_f64.to_radians().cos();
    assert!((front.normal[2] - facing).abs() < 1e-9, "{:?}", front.normal);
    assert!((front.path().area().abs() - 10_000.0 * facing).abs() < 1e-6, "{}", front.path().area());

    // The turn shows two walls beside the front cap.
    assert_eq!(facets.iter().filter(|f| f.side).count(), 2);
    assert_eq!(facets.len(), 3);
    for facet in &facets {
        assert!(facet.brightness.is_finite() && facet.brightness >= 0.0);
        assert!(facet.path().is_finite());
    }
}

#[test]
fn a_curve_stays_a_curve() {
    let circle = Circle::new((50.0, 50.0), 50.0).to_path(0.1);
    let facets = extrude(&circle, FillRule::NonZero, SQUARE, deep(), turned()).unwrap();
    let front = facets.iter().find(|f| f.end == Some(PlanarFace::Front)).unwrap();
    assert!(front.path().elements().iter().any(|el| matches!(el, PathEl::CurveTo(..))));
}

#[test]
fn a_revolved_profile_gives_visible_faces() {
    let options = Revolve { rotation_x: 20.0, ..Revolve::default() };
    let faces = revolve(&square(), SQUARE, options).unwrap();
    assert!(!faces.is_empty());
    let visible = visible_faces(&faces).unwrap();
    assert!(!visible.is_empty() && visible.len() <= faces.len());
    assert!(visible.iter().all(|f| !f.path().elements().is_empty() && f.path().is_finite()));
}

#[test]
fn a_cast_shadow_is_a_path() {
    let (_, solid) = extrude_shadowed(&square(), FillRule::NonZero, SQUARE, deep(), turned()).unwrap();
    let mut caster = ShadowCaster::new();
    caster.add_solid(solid).unwrap();
    let shadow = caster.path(Shadow::default()).unwrap();
    assert!(shadow.is_finite() && shadow.area().abs() > 0.0);
}

#[test]
fn coordinates_that_are_not_finite_are_refused() {
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.line_to((f64::NAN, 0.0));
    path.line_to((100.0, 100.0));
    path.close_path();
    assert!(extrude(&path, FillRule::NonZero, SQUARE, deep(), turned()).is_err());
    assert!(revolve(&path, SQUARE, Revolve::default()).is_err());
    let nowhere = Rect::new(0.0, 0.0, f64::INFINITY, 100.0);
    assert!(extrude(&square(), FillRule::NonZero, nowhere, deep(), turned()).is_err());
}

#[test]
fn an_empty_path_gives_no_faces() {
    let empty = BezPath::new();
    assert!(extrude(&empty, FillRule::NonZero, SQUARE, deep(), turned()).map_or(true, |faces| faces.is_empty()));
    assert!(revolve(&empty, SQUARE, Revolve::default()).map_or(true, |faces| faces.is_empty()));
}
