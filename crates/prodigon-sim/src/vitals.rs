//! Base health and the regenerating plating buffer.

use crate::tuning::player::{HEALTH, PLATING, REGEN_DELAY, REGEN_FILL};

/// The player's health and regenerating plating buffer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vitals {
    pub health: f32,
    pub plating: f32,
    /// Most plating it can hold.
    pub capacity: f32,
    /// Seconds since the last damage of any size.
    pub undamaged: f32,
    pub regenerating: bool,
}

impl Default for Vitals {
    fn default() -> Self {
        Self {
            health: HEALTH,
            plating: PLATING,
            capacity: PLATING,
            undamaged: 0.0,
            regenerating: false,
        }
    }
}

/// How one hit was split between plating and health.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DamageResult {
    pub absorbed: f32,
    pub bled: f32,
}

/// A change in plating regeneration worth announcing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Regen {
    Started,
    Completed,
}

impl Vitals {
    /// Whether health has run out.
    pub fn is_dead(&self) -> bool {
        self.health <= 0.0
    }

    /// Plating takes the hit first, the overflow reaches health.
    pub fn damage(&mut self, amount: f32) -> DamageResult {
        if amount <= 0.0 || self.is_dead() {
            return DamageResult::default();
        }
        let absorbed = amount.min(self.plating);
        let bled = (amount - absorbed).min(self.health);
        self.plating -= absorbed;
        self.health -= bled;
        self.undamaged = 0.0;
        self.regenerating = false;
        DamageResult { absorbed, bled }
    }

    /// Restores base health only. Plating is never refilled by kills.
    pub fn heal(&mut self, amount: f32) -> f32 {
        let restored = amount.min(HEALTH - self.health).max(0.0);
        self.health += restored;
        restored
    }

    /// Advances plating regeneration and reports when it starts or finishes.
    pub fn tick(&mut self, dt: f32) -> Option<Regen> {
        self.undamaged += dt;
        if self.undamaged < REGEN_DELAY || self.plating >= self.capacity || self.is_dead() {
            return None;
        }
        let started = !self.regenerating;
        self.regenerating = true;
        self.plating = (self.plating + self.capacity / REGEN_FILL * dt).min(self.capacity);
        if self.plating >= self.capacity {
            self.regenerating = false;
            return Some(Regen::Completed);
        }
        started.then_some(Regen::Started)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plating_absorbs_before_health() {
        let mut v = Vitals::default();
        let hit = v.damage(30.0);
        assert_eq!(hit.absorbed, PLATING);
        assert_eq!(hit.bled, 30.0 - PLATING);
        assert_eq!(v.health, HEALTH - 5.0);
    }

    /// Even a tiny hit makes plating wait the full delay again.
    #[test]
    fn any_hit_resets_the_regen_delay() {
        let mut v = Vitals::default();
        v.damage(10.0);
        v.tick(REGEN_DELAY - 0.1);
        v.damage(1.0);
        assert_eq!(v.tick(0.2), None);
        assert_eq!(v.plating, PLATING - 11.0);
        assert_eq!(v.tick(REGEN_DELAY), Some(Regen::Completed));
        assert_eq!(v.plating, PLATING);
    }

    #[test]
    fn heals_never_refill_plating() {
        let mut v = Vitals::default();
        v.damage(50.0);
        v.heal(1000.0);
        assert_eq!(v.health, HEALTH);
        assert_eq!(v.plating, 0.0);
    }
}
