use std::fmt;

#[derive(Debug, PartialEq)]
pub enum MXError {
    InvalidDimension,
    InvalidElementCount,
    NonFiniteValue,
}

impl fmt::Display for MXError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MXError::InvalidDimension => write!(f, "Dimension mismatch"),
            MXError::InvalidElementCount => write!(f, "Element count is invalid"),
            MXError::NonFiniteValue => write!(f, "An element is not finite")
        }
    }
}
impl std::error::Error for MXError {}