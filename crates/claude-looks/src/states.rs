//! Which states a figure is in or still comes from, so that it goes over from one into the next instead of jumping there.
//! For CYBER and Clawd in 3D; Jarvis has more of his own to keep (`hologram::Life`).

use crate::jarvis::Mood;

/// How many seconds the way from one state into the next takes.
const OVER: f32 = 0.6;

#[derive(Default)]
pub struct States {
    /// The `t` of the last picture.
    last: Option<f32>,
    clock: f64,
    /// Each with the time it began. The last one is the state it is in.
    layers: Vec<(Mood, f64)>,
}

impl States {
    /// Goes on to the time `t`. Gives how many seconds passed: none while nobody saw it, and when `t` starts again.
    pub fn go(&mut self, mood: Mood, t: f32) -> f32 {
        let passed = self.last.map_or(0.0, |last| (t - last).clamp(0.0, 0.25));
        self.last = Some(t);
        self.clock += f64::from(passed);
        if self.layers.last().is_none_or(|l| l.0 != mood) {
            self.layers.push((mood, self.clock));
        }
        // What is covered by now.
        let done = (0..self.layers.len()).rev().find(|n| self.share(*n) >= 1.0).unwrap_or(0);
        self.layers.drain(..done);
        passed
    }

    /// Is it still on its way?
    pub fn moves(&self) -> bool {
        self.layers.len() > 1
    }

    /// How much this one covers those before it, 0 to 1, slow at both ends.
    fn share(&self, n: usize) -> f32 {
        if n == 0 {
            return 1.0;
        }
        let x = ((self.clock - self.layers[n].1) as f32 / OVER).clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    }

    /// The states, the oldest first, each with how much it covers those before it: mix them in this order.
    pub fn shares(&self) -> impl Iterator<Item = (Mood, f32)> + '_ {
        self.layers.iter().enumerate().map(|(n, l)| (l.0, self.share(n)))
    }

    /// The same, each with how much of it is still to be seen. Together they are 1.
    pub fn parts(&self) -> Vec<(Mood, f32)> {
        let mut left = 1.0;
        let mut all: Vec<_> = (self.shares().collect::<Vec<_>>().into_iter().rev())
            .map(|(mood, share)| {
                let part = share * left;
                left *= 1.0 - share;
                (mood, part)
            })
            .filter(|p| p.1 > 0.0)
            .collect();
        all.reverse();
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_state_goes_over_into_the_next() {
        let mut s = States::default();
        s.go(Mood::Idle, 1.0);
        assert!(!s.moves() && s.parts() == [(Mood::Idle, 1.0)]);
        s.go(Mood::Thinking, 1.1);
        assert!(s.moves());
        let mut before = 0.0;
        for n in 1..=20 {
            s.go(Mood::Thinking, 1.1 + n as f32 * 0.05);
            let parts = s.parts();
            let new = parts.iter().find(|p| p.0 == Mood::Thinking).map_or(0.0, |p| p.1);
            assert!(new >= before && new - before < 0.2, "no jump: {before} to {new}");
            assert!((parts.iter().map(|p| p.1).sum::<f32>() - 1.0).abs() < 1e-5);
            before = new;
        }
        assert!(!s.moves() && before == 1.0);
    }
}
