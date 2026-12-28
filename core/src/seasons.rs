//! Calendar-based season selection, independent of location and network access.
use crate::simulation::Mode;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Season {
    Winter,
    Spring,
    Summer,
    Autumn,
}

/// Northern-hemisphere calendar seasons used by the desktop's local date.
pub fn from_date(month: u8, day: u8) -> Option<Season> {
    if !(1..=12).contains(&month) || day == 0 || day > 31 {
        return None;
    }
    Some(match month {
        12 | 1 | 2 => Season::Winter,
        3 | 4 | 5 => Season::Spring,
        6 | 7 | 8 => Season::Summer,
        _ => Season::Autumn,
    })
}

/// Map the calendar to effects already supported by the current renderer.
/// Summer uses the existing rain effect until a dedicated summer shader is added.
pub fn mode(season: Season) -> Mode {
    match season {
        Season::Winter => Mode::Snow,
        Season::Spring => Mode::Blossom,
        Season::Summer => Mode::Rain,
        Season::Autumn => Mode::Autumn,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calendar_covers_the_whole_year_and_boundaries() {
        assert_eq!(from_date(12, 21), Some(Season::Winter));
        assert_eq!(from_date(3, 1), Some(Season::Spring));
        assert_eq!(from_date(6, 1), Some(Season::Summer));
        assert_eq!(from_date(9, 1), Some(Season::Autumn));
        assert_eq!(from_date(13, 1), None);
        assert_eq!(from_date(2, 0), None);
    }
    #[test]
    fn seasons_map_only_to_existing_renderer_modes() {
        assert_eq!(mode(Season::Winter), Mode::Snow);
        assert_eq!(mode(Season::Spring), Mode::Blossom);
        assert_eq!(mode(Season::Summer), Mode::Rain);
        assert_eq!(mode(Season::Autumn), Mode::Autumn);
    }
}
