//! A deterministic policy layer for optional weather-reactive effects.
//!
//! A platform adapter must obtain user-approved approximate coordinates and a fresh observation.
//! This module performs no location access or network requests.

use crate::simulation::Mode;
use crate::wind::Wind;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Observation {
    pub weather_code: u16,
    pub precipitation_mm: f32,
    pub wind_speed_mps: f32,
    pub wind_direction_degrees: u16,
    pub temperature_c: f32,
    pub observed_at_unix: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Effect {
    pub mode: Option<Mode>,
    pub wind: Wind,
}

pub fn is_fresh(observed_at_unix: u64, now_unix: u64, max_age_seconds: u64) -> bool {
    observed_at_unix <= now_unix && now_unix - observed_at_unix <= max_age_seconds
}

/// WMO snow codes select Snow; rain/drizzle/showers select Rain.
/// Clear/cloudy weather returns None, preserving the user's manual mode.
pub fn recommended_mode(weather_code: u16, precipitation_mm: f32) -> Option<Mode> {
    if matches!(weather_code, 71..=77 | 85..=86) {
        return Some(Mode::Snow);
    }
    if matches!(weather_code, 51..=67 | 80..=82 | 95..=99)
        || (precipitation_mm.is_finite() && precipitation_mm >= 0.2)
    {
        return Some(Mode::Rain);
    }
    None
}

pub fn effect(observation: Observation) -> Effect {
    let speed = if observation.wind_speed_mps.is_finite() {
        observation.wind_speed_mps.clamp(0.0, 15.0)
    } else {
        0.0
    };
    let strength = ((speed / 15.0) * 100.0).round() as u32;
    Effect {
        mode: recommended_mode(observation.weather_code, observation.precipitation_mm),
        wind: Wind::new(strength, u32::from(observation.wind_direction_degrees) % 360),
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
    fn dry_clear_weather_preserves_manual_mode() {
        assert_eq!(recommended_mode(0, 0.0), None);
        assert_eq!(recommended_mode(3, 0.0), None);
    }

    #[test]
    fn measurable_rain_selects_rain_and_nan_does_not() {
        assert_eq!(recommended_mode(0, 0.2), Some(Mode::Rain));
        assert_eq!(recommended_mode(0, f32::NAN), None);
    }

    #[test]
    fn wind_is_bounded_and_direction_normalized() {
        let result = effect(Observation {
            weather_code: 0,
            precipitation_mm: 0.0,
            wind_speed_mps: 50.0,
            wind_direction_degrees: 450,
            temperature_c: 10.0,
            observed_at_unix: 100,
        });
        assert_eq!(result.wind, Wind::new(100, 90));
    }

    #[test]
    fn invalid_wind_falls_back_to_calm() {
        let result = effect(Observation {
            weather_code: 0,
            precipitation_mm: 0.0,
            wind_speed_mps: f32::NAN,
            wind_direction_degrees: 0,
            temperature_c: 10.0,
            observed_at_unix: 100,
        });
        assert_eq!(result.wind.strength, 0);
    }

    #[test]
    fn stale_and_future_observations_are_rejected() {
        assert!(is_fresh(950, 1000, 600));
        assert!(!is_fresh(300, 1000, 600));
        assert!(!is_fresh(1001, 1000, 600));
    }
}
