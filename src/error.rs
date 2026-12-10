use std::fmt;

#[derive(Debug, PartialEq)]
pub enum MXError {
    InvalidDimension,
    InvalidElementCount,
    NonFiniteValue,
    EmptyData,
    OverFlow,
    InvalidData,
    InvalidOpt,
    ZeroRange,
    InvalidRange,
    CommandFailed,
}

impl fmt::Display for MXError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MXError::InvalidDimension => write!(f, "Dimension mismatch"),
            MXError::InvalidElementCount => write!(f, "Element count is invalid"),
            MXError::NonFiniteValue => write!(f, "An element is not finite"),
            MXError::EmptyData => write!(f, "Element is empty"),
            MXError::OverFlow => write!(f, "Numerical Overflow"),
            MXError::InvalidData => write!(f, "Cords Element too big compared to Shapes"),
            MXError::InvalidOpt => write!(f, "Opt element is invalid"),
            MXError::ZeroRange => write!(f, "Cannot normalize a zero-width range"),
            MXError::InvalidRange => write!(f, "Cannot normalize a negative-width range"),
            MXError::CommandFailed => write!(f, "Command execution failed"),
        }
    }
}
impl std::error::Error for MXError {}
