//! Types shared across the workspace.

/// Identifies one simulated bus.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BusId(pub u8);

/// A classic CAN-style frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanFrame {
    pub id: u32,
    pub dlc: u8,
    pub data: [u8; 8],
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_holds_fields() {
        let frame = CanFrame { id: 0x123, dlc: 2, data: [1, 2, 0, 0, 0, 0, 0, 0] };
        assert_eq!(frame.id, 0x123);
        assert_eq!(BusId(1), BusId(1));
    }
}
