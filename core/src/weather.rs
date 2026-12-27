//! A small, deterministic policy layer for optional weather-reactive effects.
//!
//! This module deliberately does not fetch location or weather data. A platform adapter must obtain a
//! user-approved city/coordinate and a fresh observation, then pass it here. Stale or disabled observations
//! must never override the user's manually selected mode or wind.

use crate::simulation::Mode;
use crate::wind::Wind;

/// Weather fields needed by the desktop effect policy. Wind direction is clockwise from north, in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Observation {
    pub weather_code: u16,
    pub precipitation_mm: f32,
    pub wind_speed_mps: f32,
    pub wind_direction_degrees: u16,
    pub temperature_c: f32,
    pub observed_at_unix: u64,
}

/// The effect recommendation derived from one observation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Effect {
    pub mode: Option<Mode>,
    pub wind: Wind,
}

/// Whether an observation is recent enough to influence the desktop.
pub fn is_fresh(observed_at_unix: u64, now_unix: u64, max_age_seconds: u64) -> bool {
    observed_at_unix <= now_unix && now_unix - observed_at_unix <= max_age_seconds
}

/// Convert Open-Meteo/WMO weather codes into the existing effect families.
/// Clear/cloudy weather returns None, preserving the user's selected effect.
pub fn recommended_mode(weather_code: u16, precipitation_mm: f32) -> Option<Mode> {
    // WMO 71–77, 85–86: snow and snow showers.
    if matches!(weather_code, 71..=77 | 85..=86) {
        return Some(Mode::Snow);
    }
    // WMO 51–67, 80–82, 95–99: drizzle, rain, showers and thunderstorms.
    if matches!(weather_code, 51..=67 | 80..=82 | 95..=99) || precipitation_mm >= 0.2 {
        return Some(Mode::Rain);
    }
    None
}

/// Convert a weather observation to a safe, bounded wind suggestion.
/// Open-Meteo's meteorological direction uses the same clockwise-from-north convention as core::Wind.
pub fn effect(observation: Observation) -> Effect {
    let speed = if observation.wind_speed_mps.is_finite() {
        observation.wind_speed_mps.clamp(0.0, 15.0)
    } else {
        0.0
    };
    let strength = ((speed / 15.0) * 100.0).round() as u32;
    Effect {
        mode: recommended_mode(observation.weather_code, observation.precipitation_mm),
        wind: Wind::new(strength, observation.wind_direction_degrees as u32 % 360),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snow_codes_select_snow() {
        for code in [71, 73, 75, 77, 85, 86] {
            assert_eq!(recommended_mode(code, 0.0), Some(Mode::Snow));
        }
    }

    #[test]
    fn rain_codes_select_rain() {
        for code in [51, 53, 55, 61, 63, 65, 80, 81, 82, 95, 96, 99] {
            assert_eq!(recommended_mode(code, 0.0), Some(Mode::Rain));
        }
    }

    #[test]
    fn dry_clear_weather_does_not_override_manual_mode() {
        assert_eq!(recommended_mode(0, 0.0), None);
        assert_eq!(recommended_mode(3, 0.0), None);
    }

    #[test]
    fn measurable_precipitation_selects_rain_even_with_clear_code() {
        assert_eq!(recommended_mode(0, 0.2), Some(Mode::Rain));
    }

    #[test]
    fn wind_is_bounded_and_direction_is_normalized() {
        let e = effect(Observation {
            weather_code: 0,
            precipitation_mm: 0.0,
            wind_speed_mps: 50.0,
            wind_direction_degrees: 450,
            temperature_c: 10.0,
            observed_at_unix: 100,
        });
        assert_eq!(e.wind, Wind::new(100, 90));
    }

    #[test]
    fn invalid_wind_speed_falls_back_to_calm() {
        let e = effect(Observation {
            weather_code: 0,
            precipitation_mm: 0.0,
            wind_speed_mps: f32::NAN,
            wind_direction_degrees: 0,
            temperature_c: 10.0,
            observed_at_unix: 100,
        });
        assert_eq!(e.wind.strength, 0);
    }

    #[test]
    fn stale_or_future_observations_are_rejected() {
        assert!(is_fresh(950, 1000, 600));
        assert!(!is_fresh(300, 1000, 600));
        assert!(!is_fresh(1001, 1000, 600));
    }
}
