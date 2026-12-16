#[cfg(feature = "serde")]
use ::serde::{Deserialize, Serialize};
#[cfg(feature = "postcard")]
use postcard::experimental::max_size::MaxSize;
#[cfg(feature = "sequential-storage")]
use sequential_storage::map::PostcardValue;

use super::{
    RxFrame,
    protocols::{CrsfDecoder, IbusDecoder, SbusDecoder},
};

#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "postcard", derive(MaxSize))]
pub enum RadioType {
    #[default]
    Crsf,
    Ibus,
    Sbus,
}

#[cfg(feature = "sequential-storage")]
impl PostcardValue<'_> for RadioType {}

impl_try_from_u8!(RadioType);

impl RadioType {
    /// Forgiving conversion from u8 to `RadioType`, converts invalid values to default.
    #[must_use]
    pub fn from_u8(value: u8) -> Self {
        match value {
            0 => Self::Crsf,
            1 => Self::Ibus,
            2 => Self::Sbus,
            _ => Self::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Radio {
    Crsf(CrsfDecoder),
    Ibus(IbusDecoder),
    Sbus(SbusDecoder),
}

impl Radio {
    /// Constructor.
    #[must_use]
    pub const fn new(radio_type: RadioType) -> Radio {
        match radio_type {
            RadioType::Crsf => Self::Crsf(CrsfDecoder::new()),
            RadioType::Ibus => Self::Ibus(IbusDecoder::new()),
            RadioType::Sbus => Self::Sbus(SbusDecoder::new()),
        }
    }
}

impl Radio {
    pub fn on_byte_received(&mut self, byte: u8) -> Option<RxFrame> {
        match self {
            // CRSF can return different types of frames.
            Self::Crsf(decoder) => decoder.on_byte_received(byte),
            // IBUS always returns channels and link status, so convert to an RxFrame.
            Self::Ibus(decoder) => {
                if let Some((channels, link_status)) = decoder.on_byte_received(byte) {
                    Some(RxFrame::ChannelsLinkStatus { channels, link_status })
                } else {
                    None
                }
            }
            // SBUS always returns channels and link status, so convert to an RxFrame.
            Self::Sbus(decoder) => {
                if let Some((channels, link_status)) = decoder.on_byte_received(byte) {
                    Some(RxFrame::ChannelsLinkStatus { channels, link_status })
                } else {
                    None
                }
            }
        }
    }
}

#[cfg(test)]
mod test_traits {
    use super::*;

    fn is_full_no_default<T: Sized + Send + Sync + Unpin + Copy + Clone + PartialEq>() {}
    fn is_full<T: Sized + Send + Sync + Unpin + Copy + Clone + Default + PartialEq>() {}
    #[cfg(feature = "serde")]
    fn is_serde<T: Serialize + for<'a> Deserialize<'a>>() {}
    #[cfg(feature = "postcard")]
    fn is_postcard<T: MaxSize>() {}
    #[cfg(feature = "sequential-storage")]
    fn is_storage<T: for<'a> PostcardValue<'a>>() {}

    #[test]
    fn normal_types() {
        is_full_no_default::<Radio>();
        is_full::<RadioType>();
        #[cfg(feature = "serde")]
        is_serde::<RadioType>();
        #[cfg(feature = "sequential-storage")]
        is_storage::<RadioType>();
    }
}
