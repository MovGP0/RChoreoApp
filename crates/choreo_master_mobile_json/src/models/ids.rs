#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct DancerId(pub i32);

impl DancerId {
    pub const UNASSIGNED: Self = Self(0);

    #[must_use]
    pub const fn value(self) -> i32 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SceneId(pub i32);

impl SceneId {
    pub const FIRST: Self = Self(1);

    #[must_use]
    pub fn from_zero_based_index(index: usize) -> Self {
        let value = i32::try_from(index).unwrap_or(i32::MAX - 1);
        Self(value.saturating_add(1))
    }

    #[must_use]
    pub const fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }

    #[must_use]
    pub const fn value(self) -> i32 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_id_from_zero_based_index_starts_at_first_id() {
        assert_eq!(SceneId::from_zero_based_index(0), SceneId::FIRST);
    }

    #[test]
    fn scene_id_next_saturates_at_maximum_value() {
        assert_eq!(SceneId(i32::MAX).next(), SceneId(i32::MAX));
    }

    #[test]
    fn dancer_id_unassigned_matches_legacy_zero_value() {
        assert_eq!(DancerId::UNASSIGNED.value(), 0);
    }
}
