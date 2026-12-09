//! Frame time and fixed-step accumulation.

#[derive(Debug, Clone, Copy, Default)]
pub struct Time {
    delta: f32,
    elapsed: f64,
    frame: u64,
}

impl Time {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn advance(&mut self, delta: f32) {
        let delta = if delta.is_finite() && delta > 0.0 {
            delta
        } else {
            0.0
        };
        self.delta = delta;
        self.elapsed += delta as f64;
        self.frame += 1;
    }

    pub fn delta(&self) -> f32 {
        self.delta
    }

    pub fn elapsed(&self) -> f64 {
        self.elapsed
    }

    pub fn frame(&self) -> u64 {
        self.frame
    }
}

/// Converts variable frame deltas into a bounded number of fixed steps.
#[derive(Debug, Clone, Copy)]
pub struct FixedTimestep {
    step: f32,
    accumulator: f32,
    max_steps: u32,
}

impl FixedTimestep {
    pub fn new(step: f32) -> Self {
        assert!(
            step > 0.0 && step.is_finite(),
            "fixed step must be positive"
        );
        Self {
            step,
            accumulator: 0.0,
            max_steps: 8,
        }
    }

    pub fn with_max_steps(mut self, max_steps: u32) -> Self {
        self.max_steps = max_steps.max(1);
        self
    }

    pub fn step(&self) -> f32 {
        self.step
    }

    pub fn accumulator(&self) -> f32 {
        self.accumulator
    }

    /// Returns how many fixed steps should run for this frame.
    pub fn advance(&mut self, delta: f32) -> u32 {
        if !delta.is_finite() || delta <= 0.0 {
            return 0;
        }
        self.accumulator += delta;
        let mut steps = (self.accumulator / self.step).floor() as u32;
        if steps > self.max_steps {
            steps = self.max_steps;
            self.accumulator = 0.0;
        } else {
            self.accumulator -= steps as f32 * self.step;
        }
        steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_advances_and_ignores_invalid_deltas() {
        let mut time = Time::new();
        time.advance(0.5);
        time.advance(-1.0);
        time.advance(f32::NAN);
        assert_eq!(time.frame(), 3);
        assert_eq!(time.delta(), 0.0);
        assert!((time.elapsed() - 0.5).abs() < 1e-9);
    }

    #[test]
    fn fixed_timestep_accumulates() {
        let mut fixed = FixedTimestep::new(0.25);
        assert_eq!(fixed.advance(0.10), 0);
        assert_eq!(fixed.advance(0.20), 1);
        assert!((fixed.accumulator() - 0.05).abs() < 1e-6);
        assert_eq!(fixed.advance(0.20), 1);
    }

    #[test]
    fn fixed_timestep_caps_large_deltas() {
        let mut fixed = FixedTimestep::new(0.01).with_max_steps(3);
        assert_eq!(fixed.advance(10.0), 3);
        assert_eq!(fixed.accumulator(), 0.0);
    }
}
