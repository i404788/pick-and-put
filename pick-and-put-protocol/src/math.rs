use std::ops::{Add, Neg, RangeInclusive, Sub};

#[derive(Debug)]
pub struct RangeFieldF32<'a>(f32, &'a RangeInclusive<f32>);

impl<'a> RangeFieldF32<'a> {
    pub fn new(val: f32, range: &'a RangeInclusive<f32>) -> Self {
        Self(val, range).resolve_self()
    }

    #[inline]
    fn size(&self) -> f32 {
        -self.1.start() + self.1.end()
    }

    #[inline]
    fn resolve_self(mut self) -> Self {
        if self.0 < *self.1.start() {
            self.0 += (self.0 / self.size()).abs().ceil() * self.size();
        }

        if self.0 > *self.1.end() {
            self.0 -= (self.0 / self.size()).abs().ceil() * self.size();
        }

        self
    }

    #[inline]
    fn resolve(&self, mut val: f32) -> f32 {
        if val < *self.1.start() {
            val += (val / self.size()).abs().ceil() * self.size();
        }

        if val > *self.1.end() {
            val -= (val / self.size()).abs().ceil() * self.size();
        }

        val
    }
}

impl<'a> Add for RangeFieldF32<'a> {
    type Output = RangeFieldF32<'a>;

    fn add(self, rhs: Self) -> Self::Output {
        debug_assert!(
            std::ptr::eq(self.1, rhs.1),
            "FiniteField add not between equal fields"
        );

        let res = self.0 + rhs.0;
        let res = self.resolve(res);

        RangeFieldF32(res, self.1)
    }
}

impl<'a> Sub for RangeFieldF32<'a> {
    type Output = RangeFieldF32<'a>;

    fn sub(self, rhs: Self) -> Self::Output {
        debug_assert!(
            std::ptr::eq(self.1, rhs.1),
            "FiniteField add not between equal fields"
        );

        let res = self.0 - rhs.0;
        let res = self.resolve(res);

        RangeFieldF32(res, self.1)
    }
}

impl<'a> Neg for RangeFieldF32<'a> {
    type Output = RangeFieldF32<'a>;

    fn neg(self) -> Self::Output {
        RangeFieldF32::new(-self.0, self.1)
    }
}

impl<'a> From<RangeFieldF32<'a>> for f32 {
    fn from(value: RangeFieldF32<'a>) -> Self {
        value.0
    }
}

#[derive(Debug)]
pub struct RangeFieldF64<'a>(f64, &'a RangeInclusive<f64>);

impl<'a> RangeFieldF64<'a> {
    pub fn new(val: f64, range: &'a RangeInclusive<f64>) -> Self {
        Self(val, range).resolve_self()
    }

    #[inline]
    fn size(&self) -> f64 {
        -self.1.start() + self.1.end()
    }

    #[inline]
    fn resolve_self(mut self) -> Self {
        if self.0 < *self.1.start() {
            self.0 += (self.0 / self.size()).abs().ceil() * self.size();
        }

        if self.0 > *self.1.end() {
            self.0 -= (self.0 / self.size()).abs().ceil() * self.size();
        }

        self
    }

    #[inline]
    fn resolve(&self, mut val: f64) -> f64 {
        if val < *self.1.start() {
            val += (val / self.size()).abs().ceil() * self.size();
        }

        if val > *self.1.end() {
            val -= (val / self.size()).abs().ceil() * self.size();
        }

        val
    }
}

impl<'a> Add for RangeFieldF64<'a> {
    type Output = RangeFieldF64<'a>;

    fn add(self, rhs: Self) -> Self::Output {
        debug_assert!(
            std::ptr::eq(self.1, rhs.1),
            "FiniteField add not between equal fields"
        );

        let res = self.0 + rhs.0;
        let res = self.resolve(res);

        RangeFieldF64(res, self.1)
    }
}

impl<'a> Sub for RangeFieldF64<'a> {
    type Output = RangeFieldF64<'a>;

    fn sub(self, rhs: Self) -> Self::Output {
        debug_assert!(
            std::ptr::eq(self.1, rhs.1),
            "FiniteField add not between equal fields"
        );

        let res = self.0 - rhs.0;
        let res = self.resolve(res);

        RangeFieldF64(res, self.1)
    }
}

impl<'a> Neg for RangeFieldF64<'a> {
    type Output = RangeFieldF64<'a>;

    fn neg(self) -> Self::Output {
        RangeFieldF64::new(-self.0, self.1)
    }
}

impl<'a> From<RangeFieldF64<'a>> for f64 {
    fn from(value: RangeFieldF64<'a>) -> Self {
        value.0
    }
}
