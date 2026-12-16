use super::RxChannelRange;

#[cfg(feature = "serde")]
use ::serde::{Deserialize, Serialize};
#[cfg(feature = "postcard")]
use postcard::experimental::max_size::MaxSize;
#[cfg(feature = "sequential-storage")]
use sequential_storage::map::PostcardValue;

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "postcard", derive(MaxSize))]
pub struct RcAdjustmentRange {
    // when aux channel is in range...
    pub range: RxChannelRange,
    // ..then apply the adjustment function to the aux_switch_channel ...
    pub aux_channel_index: u8,
    pub adjustment_config: u8,
    pub aux_switch_channel_index: u8,
    pub adjustment_center: u8,
    pub adjustment_scale: u16,
}

#[cfg(feature = "sequential-storage")]
impl PostcardValue<'_> for RcAdjustmentRange {}

impl Default for RcAdjustmentRange {
    fn default() -> Self {
        Self::new()
    }
}

impl RcAdjustmentRange {
    /// Constructor.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            range: RxChannelRange::new(),
            aux_channel_index: 0,
            adjustment_config: 0,
            aux_switch_channel_index: 0,
            adjustment_center: 0,
            adjustment_scale: 0,
        }
    }
    /// Set the range of a newly constructed `RcAdjustmentRange`.
    #[must_use]
    pub const fn with_range(mut self, range: RxChannelRange) -> Self {
        self.range = range;
        self
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "postcard", derive(MaxSize))]
pub enum RcAdjustmentMode {
    #[default]
    Step,
    Select,
}

#[cfg(feature = "sequential-storage")]
impl PostcardValue<'_> for RcAdjustmentMode {}

impl RcAdjustmentMode {
    /// Constructor.
    #[must_use]
    pub const fn new() -> Self {
        Self::Step
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "postcard", derive(MaxSize))]
pub struct RcTimedAdjustmentState {
    pub timeout_at_milliseconds: u32,
    pub adjustment_range_index: u8,
    pub ready: u8,
}

#[cfg(feature = "sequential-storage")]
impl PostcardValue<'_> for RcTimedAdjustmentState {}

impl Default for RcTimedAdjustmentState {
    fn default() -> Self {
        Self::new()
    }
}

impl RcTimedAdjustmentState {
    /// Constructor.
    #[must_use]
    pub const fn new() -> Self {
        Self { timeout_at_milliseconds: 0, adjustment_range_index: 0, ready: 0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "postcard", derive(MaxSize))]
pub struct RcContinuosAdjustmentState {
    pub adjustment_range_index: u8,
    pub last_rc_data: u16,
}

#[cfg(feature = "sequential-storage")]
impl PostcardValue<'_> for RcContinuosAdjustmentState {}

impl RcContinuosAdjustmentState {
    /// Constructor.
    #[must_use]
    pub const fn new() -> Self {
        Self { adjustment_range_index: 0, last_rc_data: 0 }
    }
}

impl Default for RcContinuosAdjustmentState {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "postcard", derive(MaxSize))]
pub struct RcAdjustmentData {
    pub step: u8,
    pub switch_positions: u8,
}

#[cfg(feature = "sequential-storage")]
impl PostcardValue<'_> for RcAdjustmentData {}

impl RcAdjustmentData {
    /// Constructor.
    #[must_use]
    pub const fn new() -> Self {
        Self { step: 0, switch_positions: 0 }
    }
}

impl Default for RcAdjustmentData {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "postcard", derive(MaxSize))]
pub struct RcAdjustmentConfig {
    pub adjustment: u8,
    pub adjustment_mode: u8,
    pub data: u8,
}

#[cfg(feature = "sequential-storage")]
impl PostcardValue<'_> for RcAdjustmentConfig {}

impl RcAdjustmentConfig {
    /// Constructor.
    #[must_use]
    pub const fn new() -> Self {
        Self { adjustment: 0, adjustment_mode: 0, data: 0 }
    }
}

impl Default for RcAdjustmentConfig {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod test_traits {
    use super::*;

    fn _is_normal<T: Sized + Send + Sync + Unpin>() {}
    fn is_full<T: Sized + Send + Sync + Unpin + Copy + Clone + Default + PartialEq>() {}
    #[cfg(feature = "serde")]
    fn is_serde<T: Serialize + for<'a> Deserialize<'a>>() {}
    #[cfg(feature = "postcard")]
    fn is_postcard<T: MaxSize>() {}
    #[cfg(feature = "sequential-storage")]
    fn is_storage<T: for<'a> PostcardValue<'a>>() {}

    #[test]
    fn normal_types() {
        is_full::<RcAdjustmentRange>();
        is_full::<RcAdjustmentMode>();
        is_full::<RcTimedAdjustmentState>();
        is_full::<RcContinuosAdjustmentState>();
        is_full::<RcAdjustmentData>();
        is_full::<RcAdjustmentRange>();
    }
    #[cfg(feature = "serde")]
    #[test]
    fn serde_types() {
        is_serde::<RcAdjustmentRange>();
        is_serde::<RcAdjustmentMode>();
        is_serde::<RcTimedAdjustmentState>();
        is_serde::<RcContinuosAdjustmentState>();
        is_serde::<RcAdjustmentData>();
        is_serde::<RcAdjustmentRange>();
    }
    #[cfg(feature = "sequential-storage")]
    #[test]
    fn storage_types() {
        is_storage::<RcAdjustmentRange>();
        is_storage::<RcAdjustmentMode>();
        is_storage::<RcTimedAdjustmentState>();
        is_storage::<RcContinuosAdjustmentState>();
        is_storage::<RcAdjustmentData>();
        is_storage::<RcAdjustmentRange>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let config = RcAdjustmentConfig::new();
        assert_eq!(0, config.adjustment);
    }
}
