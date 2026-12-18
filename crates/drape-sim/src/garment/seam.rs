/// One edge of one piece of a garment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SeamEdge {
    pub piece: usize,
    pub edge: usize,
}

impl SeamEdge {
    pub fn new(piece: usize, edge: usize) -> Self {
        Self { piece, edge }
    }
}

/// Two edges sewn together along their whole length.
///
/// Pattern outlines are counter-clockwise, so when two pieces are sewn the
/// edges meet head to tail, as a real seam does with the pieces placed face
/// to face: the start of one edge joins the end of the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seam {
    pub first: SeamEdge,
    pub second: SeamEdge,
}

impl Seam {
    pub fn new(first: SeamEdge, second: SeamEdge) -> Self {
        Self { first, second }
    }

    /// Pairs up the vertices of two edge chains of equal length, head to tail.
    pub fn stitch(first_chain: &[u32], second_chain: &[u32]) -> Vec<[u32; 2]> {
        debug_assert_eq!(
            first_chain.len(),
            second_chain.len(),
            "sewn edges need matching vertex counts"
        );
        first_chain
            .iter()
            .copied()
            .zip(second_chain.iter().rev().copied())
            .map(|(a, b)| [a, b])
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stitches_join_head_to_tail() {
        assert_eq!(Seam::stitch(&[0, 1, 2], &[10, 11, 12]), [[0, 12], [1, 11], [2, 10]]);
    }
}
