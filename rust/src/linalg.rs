#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AABB {
    pub from: Vec2i,
    pub to: Vec2i,
    size: Vec2i,
}

impl AABB {
    pub fn new(from: Vec2i, to: Vec2i) -> AABB {
        AABB {
            from: from,
            to: to,
            size: to - from,
        }
    }

    /// Both corners are inclusive; expects `from` <= `to` on both axes.
    pub fn contains(&self, point: Vec2i) -> bool {
        if point.x < self.from.x || point.x > self.to.x {
            return false;
        }

        if point.y < self.from.y || point.y > self.to.y {
            return false;
        }

        true
    }
    pub fn size(&self) -> Vec2i {
        self.size
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Vec2i {
    pub x: i32,
    pub y: i32,
}

impl Vec2i {
    pub fn new(x: i32, y: i32) -> Self {
        Vec2i { x, y }
    }

    pub fn abs(self) -> f32 {
        ((self.x.pow(2) + self.y.pow(2)) as f32).sqrt()
    }
}

impl std::ops::Add for Vec2i {
    type Output = Vec2i;

    fn add(self, rhs: Vec2i) -> Vec2i {
        Vec2i {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl std::ops::Sub for Vec2i {
    type Output = Vec2i;

    fn sub(self, rhs: Vec2i) -> Vec2i {
        Vec2i {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add() {
        let a = Vec2i { x: 1, y: 2 };
        let b = Vec2i { x: 3, y: -5 };
        assert_eq!(a + b, Vec2i { x: 4, y: -3 });
    }

    #[test]
    fn sub() {
        let a = Vec2i { x: 1, y: 2 };
        let b = Vec2i { x: 3, y: -5 };
        assert_eq!(a - b, Vec2i { x: -2, y: 7 });
    }

    #[test]
    fn abs() {
        assert_eq!(Vec2i { x: -3, y: 4 }.abs(), 5.0);
        assert_eq!(Vec2i { x: 3, y: -4 }.abs(), 5.0);
        assert_eq!(Vec2i { x: 0, y: 0 }.abs(), 0.0);
    }

    #[test]
    fn aabb_contains() {
        let b = AABB::new(Vec2i::new(0, 0), Vec2i::new(4, 3));
        assert!(b.contains(Vec2i::new(2, 1)));
        assert!(b.contains(Vec2i::new(0, 0)));
        assert!(b.contains(Vec2i::new(4, 3)));
        assert!(!b.contains(Vec2i::new(5, 1)));
        assert!(!b.contains(Vec2i::new(2, -1)));
    }
}
