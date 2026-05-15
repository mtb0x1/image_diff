/// Errors that can occur when computing image difference metrics.
#[derive(Debug, PartialEq, Eq)]
pub enum ImageDiffError {
    DimensionMismatch { expected: usize, found: usize },
    EmptyImage,
    ButteraugliFailed,
}

impl std::fmt::Display for ImageDiffError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DimensionMismatch { expected, found } => write!(
                f,
                "dimension mismatch: expected {expected} bytes, found {found}"
            ),
            Self::EmptyImage => write!(f, "image buffer is empty"),
            Self::ButteraugliFailed => write!(f, "butteraugli comparison failed"),
        }
    }
}

impl std::error::Error for ImageDiffError {}
