/// Priority of a task: the letter that may open its body.
///
/// `A` is important and urgent, `D` neither — the four classes of the
/// Eisenhower matrix, in the order the OPS standard recommends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Prio {
    A,
    B,
    C,
    D,
}

impl Prio {
    /// The priority a letter names, in either case.
    pub fn from_letter(letter: char) -> Option<Self> {
        match letter.to_ascii_uppercase() {
            'A' => Some(Self::A),
            'B' => Some(Self::B),
            'C' => Some(Self::C),
            'D' => Some(Self::D),
            _ => None,
        }
    }

    /// Where a todo sorts by rank: its letter, or one after every real rank for a todo
    /// that has none. Tidy and a collection both order by this, so a file and a list
    /// built from it cannot disagree about which todo comes first.
    pub fn rank(prio: Option<Self>) -> char {
        prio.map_or('E', Self::letter)
    }

    /// The canonical, upper case letter.
    pub fn letter(self) -> char {
        match self {
            Self::A => 'A',
            Self::B => 'B',
            Self::C => 'C',
            Self::D => 'D',
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Prio;

    #[test]
    fn a_todo_with_no_rank_sorts_after_every_rank() {
        let ranked = [Some(Prio::A), Some(Prio::B), Some(Prio::C), Some(Prio::D)];
        for prio in ranked {
            assert!(
                Prio::rank(prio) < Prio::rank(None),
                "{prio:?} sorts before no rank"
            );
        }
        assert!(
            Prio::rank(Some(Prio::A)) < Prio::rank(Some(Prio::D)),
            "and the ranks keep their own order"
        );
    }

    #[test]
    fn letters_round_trip() {
        for (letter, prio) in [
            ('A', Prio::A),
            ('b', Prio::B),
            ('C', Prio::C),
            ('d', Prio::D),
        ] {
            assert_eq!(Prio::from_letter(letter), Some(prio));
            assert_eq!(prio.letter(), letter.to_ascii_uppercase());
        }
    }

    #[test]
    fn other_characters_are_not_priorities() {
        assert_eq!(Prio::from_letter('E'), None);
        assert_eq!(Prio::from_letter('1'), None);
        assert_eq!(Prio::from_letter(' '), None);
    }
}
