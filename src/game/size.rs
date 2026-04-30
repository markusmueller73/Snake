/// Size, representing the width and height of a region in the editor.
#[derive(Copy, Clone, Debug, Default, PartialEq, PartialOrd)]
pub struct Size {
    pub width: u16,
    pub height: u16,
}

/// Macro for creating a `Size` struct.
#[macro_export]
macro_rules! size {
    ($cols:expr, $rows:expr) => {
        Size { width: $cols, height: $rows }
    };
}
