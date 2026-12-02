use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Particle {
    pub pos: [f32; 2],
    pub vel: [f32; 2],
    pub color: [u8; 4],
    pub size: f32,
    pub life: f32,
    pub max_life: f32,
}

#[derive(Default)]
pub struct AnimState {
    reveal_starts: HashMap<(usize, usize), f64>,
    pub particles: Vec<Particle>,
}

impl AnimState {
    const REVEAL_DURATION: f64 = 0.16;
    const STAGGER_PER_STEP: f64 = 0.018;

    pub fn clear_tiles(&mut self) {
        self.reveal_starts.clear();
    }

    pub fn schedule_reveal(&mut self, pos: (usize, usize), now: f64, distance: u16) {
        let delay = (distance.min(20) as f64) * Self::STAGGER_PER_STEP;
        self.reveal_starts.insert(pos, now + delay);
    }

    pub fn tile_progress(&self, pos: (usize, usize), now: f64) -> f32 {
        let Some(&start) = self.reveal_starts.get(&pos) else {
            return 1.0;
        };
        if now <= start {
            return 0.0;
        }
        let t = ((now - start) / Self::REVEAL_DURATION).clamp(0.0, 1.0) as f32;
        1.0 - (1.0 - t).powi(3)
    }

    pub fn spawn_burst(
        &mut self,
        origin: [f32; 2],
        count: usize,
        palette: &[[u8; 4]],
        seed: u64,
    ) {
        if palette.is_empty() {
            return;
        }
        let mut rng = fastrand::Rng::with_seed(seed);
        for _ in 0..count {
            let angle = rng.f32() * std::f32::consts::TAU;
            let speed = 90.0 + rng.f32() * 260.0;
            let max_life = 0.55 + rng.f32() * 0.65;
            let color = palette[rng.usize(..palette.len())];
            self.particles.push(Particle {
                pos: origin,
                vel: [angle.cos() * speed, angle.sin() * speed - 90.0],
                color,
                size: 3.0 + rng.f32() * 4.0,
                life: max_life,
                max_life,
            });
        }
    }

    pub fn step(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.05);
        let gravity = 420.0;
        for p in &mut self.particles {
            p.vel[1] += gravity * dt;
            p.pos[0] += p.vel[0] * dt;
            p.pos[1] += p.vel[1] * dt;
            p.life -= dt;
        }
        self.particles.retain(|p| p.life > 0.0);
    }

    pub fn is_active(&self, now: f64) -> bool {
        !self.particles.is_empty()
            || self
                .reveal_starts
                .values()
                .any(|&start| now < start + Self::REVEAL_DURATION)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reveal_progress_is_staggered_and_clamped() {
        let mut anim = AnimState::default();
        anim.schedule_reveal((0, 0), 10.0, 0);
        anim.schedule_reveal((0, 3), 10.0, 3);

        assert_eq!(anim.tile_progress((0, 3), 10.01), 0.0);
        assert!(anim.tile_progress((0, 0), 10.08) > 0.3);
        assert_eq!(anim.tile_progress((0, 0), 11.0), 1.0);
    }

    #[test]
    fn particles_move_and_expire_after_max_life() {
        let mut anim = AnimState::default();
        anim.spawn_burst([100.0, 100.0], 12, &[[255, 100, 100, 255]], 7);
        assert_eq!(anim.particles.len(), 12);

        anim.step(0.05);
        assert!(!anim.particles.is_empty());

        for _ in 0..40 {
            anim.step(0.05);
        }
        assert!(anim.particles.is_empty());
    }
}
