use crate::Flags;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reading {
    pub co2_ppm: u16,
    pub temp_c: f32,
    pub rh_pct: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sample {
    pub ms_since_boot: u64,
    pub reading: Option<Reading>,
    pub flags: Flags,
}
