use std::ops;

#[derive(Clone, Copy, Hash, Eq, PartialEq, Debug)]
pub struct Vector {
    pub x: i64,
    pub y: i64,
}

impl Vector {
    pub const ZERO: Vector = { Vector { x: 0, y: 0 } };
    pub const UP: Vector = Vector { x: 0, y: -1 };
    pub const DOWN: Vector = { Vector { x: 0, y: 1 } };
    pub const LEFT: Vector = { Vector { x: -1, y: 0 } };
    pub const RIGHT: Vector = { Vector { x: 1, y: 0 } };
}

impl ops::Add<Vector> for Vector {
    type Output = Vector;

    fn add(self, rhs: Vector) -> Self::Output {
        Vector {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl ops::Sub<Vector> for Vector {
    type Output = Vector;

    fn sub(self, rhs: Vector) -> Self::Output {
        Vector {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl ops::Div<i64> for Vector {
    type Output = Vector;

    fn div(self, rhs: i64) -> Self::Output {
        Vector {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}
