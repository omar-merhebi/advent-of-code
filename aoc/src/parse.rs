/// Parse an input of lines, using `parse_byte`, into a `Vec<Vec<T>>`.
///
/// Allows ragged input and is best for lines that are independent (separate
/// items), rather than part of a grid. For grids, use
/// [`crate::grid::Grid::parse`].
pub fn byte_lines<T>(input: &str, parse_byte: impl Fn(u8) -> T) -> Vec<Vec<T>> {
    input
        .lines()
        .map(|line| line.bytes().map(&parse_byte).collect())
        .collect()
}
