//! Which frame to show while a scene plays.

/// Counts from the time that has passed, so a slow picture skips frames instead of slowing down.
#[derive(Clone, Copy, Debug)]
pub struct Clock { from: u32, start: f64,
    /// How many times it went round.
    pub round: u32 }

impl Clock {
    /// Starts on a frame. Times are in seconds, from any fixed moment.
    pub fn new(from: u32, now: f64) -> Self { Clock { from: from.max(1), start: now, round: 0 } }

    /// The frame to show now, and whether the scene has ended. A loop never ends.
    pub fn at(&mut self, now: f64, fps: f32, length: u32, looped: bool) -> (u32, bool) {
        let (fps, length) = (fps as f64, length.max(1) as u64);
        // Also when a start time was rounded to just after now.
        let ahead = self.from as u64 - 1 + ((now - self.start) * fps) as u64;
        if ahead < length { return (ahead as u32 + 1, false) }
        if !looped { return (length as u32, true) }
        // Counted again from the start of this round, so turning the loop off lets it finish.
        let rounds = ahead / length;
        self.start += (rounds * length - (self.from as u64 - 1)) as f64 / fps;
        (self.from, self.round) = (1, self.round.wrapping_add(rounds as u32));
        ((ahead % length) as u32 + 1, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goes_round_or_stops_at_the_end() {
        let mut c = Clock::new(7, 100.0);
        assert_eq!(c.at(100.0, 10.0, 10, true), (7, false));
        assert_eq!(c.at(100.35, 10.0, 10, true), (10, false));
        assert_eq!((c.at(100.45, 10.0, 10, true), c.round), ((1, false), 1));
        assert_eq!((c.at(103.55, 10.0, 10, true), c.round), ((2, false), 4));
        // Turned off in the middle: this round is played to its end.
        assert_eq!(c.at(104.25, 10.0, 10, false), (9, false));
        assert_eq!(c.at(109.0, 10.0, 10, false), (10, true));
        assert_eq!(Clock::new(1, 0.0).at(0.2, 24.0, 1, false), (1, true));
    }
}
