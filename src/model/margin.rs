use crate::model::Length;

/// Represents a box margin.
#[derive(Clone, Copy, Debug, Default)]
pub struct Margin {
    /// The distance between the content and the bottom.
    pub bottom: Length,

    /// The distance between the content and the left.
    pub left: Length,

    /// The distance between the content and the right.
    pub right: Length,

    /// The distance between the content and the top.
    pub top: Length,
}

impl Margin {
    /// Creates a new circumferential [Margin] where all sides have the specified `margin`.
    pub fn circumferential(margin: Length) -> Self {
        Self {
            bottom: margin,
            left: margin,
            right: margin,
            top: margin,
        }
    }

    /// Creates a new symmetric [Margin] where the left and right (`horizontal`) as well as the top and bottom (`vertical`) margins are equal.
    pub fn symmetric(horizontal: Length, vertical: Length) -> Self {
        Self {
            bottom: vertical,
            left: horizontal,
            right: horizontal,
            top: vertical,
        }
    }

    /// Creates a new [Margin] from the margins specified for the `left`, `top`, `right` and `bottom` sides.
    pub fn from_ltrb(left: Length, top: Length, right: Length, bottom: Length) -> Self {
        Self {
            bottom,
            left,
            right,
            top,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Returns the margins in inches in the order left, top, right, bottom.
    fn ltrb(margin: Margin) -> [f64; 4] {
        [margin.left, margin.top, margin.right, margin.bottom]
            .map(|length| length.to_inches().round())
    }

    #[test]
    fn circumferential_applies_to_all_sides() {
        let margin = Margin::circumferential(Length::from_inches(3.0));
        assert_eq!(ltrb(margin), [3.0, 3.0, 3.0, 3.0]);
    }

    #[test]
    fn symmetric_separates_horizontal_and_vertical() {
        let margin = Margin::symmetric(Length::from_inches(1.0), Length::from_inches(2.0));
        assert_eq!(ltrb(margin), [1.0, 2.0, 1.0, 2.0]);
    }

    #[test]
    fn from_ltrb_assigns_each_side() {
        let [left, top, right, bottom] = [1.0, 2.0, 3.0, 4.0].map(Length::from_inches);
        let margin = Margin::from_ltrb(left, top, right, bottom);
        assert_eq!(ltrb(margin), [1.0, 2.0, 3.0, 4.0]);
    }
}
