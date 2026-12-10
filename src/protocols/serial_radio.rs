#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RadioSerial {
    pub packet_is_empty: bool,
    pub received_packet_count: u32,
    pub error_packet_count: i32,
    pub packet_index: usize,
    pub start_time: u32,
}

impl Default for RadioSerial {
    fn default() -> Self {
        Self::new()
    }
}

impl RadioSerial {
    /// Constructor.
    pub const fn new() -> Self {
        Self { packet_is_empty: true, received_packet_count: 0, error_packet_count: 0, packet_index: 0, start_time: 0 }
    }
}

#[cfg(test)]
mod test_traits {
    use super::*;

    fn is_full<T: Sized + Send + Sync + Unpin + Copy + Clone + Default + PartialEq>() {}

    #[test]
    fn normal_types() {
        is_full::<RadioSerial>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new() {
        let radio = RadioSerial::new();
        assert!(radio.packet_is_empty);
    }
}
