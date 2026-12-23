use crate::{
    float::{compatible::FloatPointCompatible, point::FloatPoint},
    int::point::IntPoint,
};

impl FloatPointCompatible for godot::builtin::Vector2 {
    type Scalar = godot::builtin::real;

    #[inline(always)]
    fn from_xy(x: Self::Scalar, y: Self::Scalar) -> Self {
        godot::builtin::Vector2::new(x, y)
    }

    #[inline(always)]
    fn x(&self) -> Self::Scalar {
        self.x
    }

    #[inline(always)]
    fn y(&self) -> Self::Scalar {
        self.y
    }
}

impl From<FloatPoint<godot::builtin::real>> for godot::builtin::Vector2 {
    #[inline(always)]
    fn from(point: FloatPoint<godot::builtin::real>) -> Self {
        godot::builtin::Vector2::new(point.x, point.y)
    }
}

impl From<godot::builtin::Vector2> for FloatPoint<godot::builtin::real> {
    #[inline(always)]
    fn from(point: godot::builtin::Vector2) -> Self {
        FloatPoint::new(point.x, point.y)
    }
}

impl From<IntPoint> for godot::builtin::Vector2i {
    #[inline(always)]
    fn from(point: IntPoint) -> Self {
        godot::builtin::Vector2i::new(point.x, point.y)
    }
}

impl From<godot::builtin::Vector2i> for IntPoint {
    #[inline(always)]
    fn from(point: godot::builtin::Vector2i) -> Self {
        IntPoint::new(point.x, point.y)
    }
}
