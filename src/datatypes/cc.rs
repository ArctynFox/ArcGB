/**
 * An enum representing a condition code.
 */
#[derive(Debug, Copy, Clone)]
pub enum CC {
    Z,
    NZ,
    C,
    NC,
}