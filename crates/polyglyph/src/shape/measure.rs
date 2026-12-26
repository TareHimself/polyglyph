use unicode_bidi::Level;

use super::Ink;

/// How much room a piece of a line takes, as a share of the font size.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Measure {
    pub(crate) advance: f32,
    /// The first and the last drawn edge. The left one is far to the right when nothing is drawn.
    left: f32,
    right: f32,
}

impl Measure {
    #[inline]
    pub(crate) fn new(advance: f32, ink: Option<Ink>) -> Self {
        Self {
            advance,
            left: ink.map_or(f32::INFINITY, |ink| ink.left),
            right: ink.map_or(f32::NEG_INFINITY, |ink| ink.right),
        }
    }

    /// Both pieces beside each other, with `self` at the left.
    #[inline]
    fn before(self, right: Self) -> Self {
        Self {
            advance: self.advance + right.advance,
            left: self.left.min(self.advance + right.left),
            right: self.right.max(self.advance + right.right),
        }
    }

    fn width(self) -> f32 {
        (self.right - self.left).max(0.0)
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Growth {
    AtEnd,
    AtStart,
}

/// Measures a line that gets longer piece by piece, as if its pieces were in the order they are seen.
///
/// Pieces of a higher level are read as one piece of the level around them, so they are joined as soon as
/// a piece of a lower level comes.
#[derive(Debug, Clone)]
pub(crate) struct LineMeasure {
    growth: Growth,
    /// With rising levels, all below the level of `last`. Empty while the line has one level.
    around: Vec<(Level, Measure)>,
    last: Option<(Level, Measure)>,
}

impl LineMeasure {
    #[inline]
    pub(crate) fn empty(growth: Growth) -> Self {
        Self {
            growth,
            around: Vec::new(),
            last: None,
        }
    }

    #[inline]
    pub(crate) fn add(&mut self, level: Level, piece: Measure) {
        if let Some((last_level, last)) = self.last
            && last_level == level
        {
            self.last = Some((level, self.joined(level, last, piece)));
            return;
        }
        let Some((mut inner_level, mut inner)) = self.last else {
            self.last = Some((level, piece));
            return;
        };
        if inner_level < level {
            self.around.push((inner_level, inner));
            self.last = Some((level, piece));
            return;
        }
        while let Some(outer) = self.around.pop_if(|(outer, _)| *outer >= level) {
            inner = self.joined(outer.0, outer.1, inner);
            inner_level = outer.0;
        }
        debug_assert!(inner_level >= level);
        self.last = Some((level, self.joined(level, inner, piece)));
    }

    /// `newer` was added after `older`.
    #[inline]
    fn joined(&self, level: Level, older: Measure, newer: Measure) -> Measure {
        match (self.growth, level.is_rtl()) {
            (Growth::AtEnd, false) | (Growth::AtStart, true) => older.before(newer),
            (Growth::AtEnd, true) | (Growth::AtStart, false) => newer.before(older),
        }
    }

    #[inline]
    fn total(&self) -> Option<Measure> {
        let (_, last) = self.last?;
        let around = self.around.iter().rev();
        Some(around.fold(last, |inner, &(level, outer)| {
            self.joined(level, outer, inner)
        }))
    }

    /// From the first drawn edge to the last, without the blank space beside the letters.
    #[inline]
    pub(crate) fn width(&self) -> f32 {
        self.total().map_or(0.0, Measure::width)
    }

    /// The first drawn edge, or 0 when nothing is drawn.
    pub(crate) fn left(&self) -> f32 {
        let left = self.total().map(|total| total.left);
        left.filter(|left| left.is_finite()).unwrap_or(0.0)
    }
}
