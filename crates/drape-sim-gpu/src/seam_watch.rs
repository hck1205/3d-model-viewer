/// Tracks the asynchronous seam check: at most one is in flight, and the
/// latest answer stands until the next one arrives.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SeamWatch {
    closed: bool,
    check_pending: bool,
}

impl SeamWatch {
    /// True if a check should go out now: while sewing, and none is on its way.
    pub fn wants_check(&self, sewing: bool) -> bool {
        sewing && !self.check_pending
    }

    pub fn check_sent(&mut self) {
        self.check_pending = true;
    }

    /// Records a check that found the widest seam gap `widest_gap` metres wide.
    pub fn check_returned(&mut self, widest_gap: f32, thickness: f32) {
        self.closed = widest_gap < thickness;
        self.check_pending = false;
    }

    /// The latest answer: true once every seam was found closed.
    pub fn closed(&self) -> bool {
        self.closed
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_check_at_a_time_and_only_while_sewing() {
        let mut watch = SeamWatch::default();
        assert!(!watch.wants_check(false));
        assert!(watch.wants_check(true));
        watch.check_sent();
        assert!(!watch.wants_check(true));
        watch.check_returned(0.5, 0.01);
        assert!(watch.wants_check(true));
        assert!(!watch.closed());
    }

    #[test]
    fn seams_count_as_closed_once_the_gap_is_thinner_than_the_cloth() {
        let mut watch = SeamWatch::default();
        watch.check_sent();
        watch.check_returned(0.001, 0.01);
        assert!(watch.closed());
        watch.reset();
        assert!(!watch.closed());
    }
}
