use std::error::Error;
use std::fmt;

/// A distance in the units of the shape: finite, and 0 or more.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Distance(f32);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InvalidDistance(pub f32);

impl Distance {
    /// # Errors
    ///
    /// When `value` is negative, infinite or not a number.
    pub fn new(value: f32) -> Result<Self, InvalidDistance> {
        if value.is_finite() && value >= 0.0 {
            Ok(Self(value))
        } else {
            Err(InvalidDistance(value))
        }
    }

    #[must_use]
    pub fn get(self) -> f32 {
        self.0
    }
}

impl fmt::Display for InvalidDistance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} is not a distance of 0 or more", self.0)
    }
}

impl Error for InvalidDistance {}
