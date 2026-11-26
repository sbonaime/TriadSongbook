#[derive(Debug, Clone)]
pub struct Tuning {
    pub open_midi: [u8; 6],
}

pub static STANDARD_TUNING: Tuning = Tuning {
    open_midi: [64, 59, 55, 50, 45, 40],
};
