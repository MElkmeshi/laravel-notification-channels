//! `TelegramLocation`.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::shared::{Shared, shared_methods};

/// A point on the map, sent with `sendLocation`: the PHP package's `TelegramLocation`.
///
/// ```
/// use laravel_notification_channels::telegram::TelegramLocation;
///
/// let location = TelegramLocation::create(40.6892494, -74.0466891).live_period(3600);
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TelegramLocation {
    pub(crate) shared: Shared,
}

impl TelegramLocation {
    /// A location at these coordinates: `create`.
    #[must_use]
    pub fn create(latitude: f64, longitude: f64) -> Self {
        Self {
            shared: Shared::default(),
        }
        .latitude(latitude)
        .longitude(longitude)
    }

    /// `latitude`.
    #[must_use]
    pub fn latitude(mut self, latitude: f64) -> Self {
        self.shared.set("latitude", latitude);
        self
    }

    /// `longitude`.
    #[must_use]
    pub fn longitude(mut self, longitude: f64) -> Self {
        self.shared.set("longitude", longitude);
        self
    }

    /// The radius of uncertainty in meters, 0–1500: `horizontalAccuracy`.
    #[must_use]
    pub fn horizontal_accuracy(mut self, meters: f64) -> Self {
        self.shared.set("horizontal_accuracy", meters);
        self
    }

    /// How many seconds a live location updates for: `livePeriod`.
    #[must_use]
    pub fn live_period(mut self, seconds: i64) -> Self {
        self.shared.set("live_period", seconds);
        self
    }

    /// The direction the user moves in, 1–360 degrees: `heading`.
    #[must_use]
    pub fn heading(mut self, degrees: i64) -> Self {
        self.shared.set("heading", degrees);
        self
    }

    /// The distance in meters for proximity alerts: `proximityAlertRadius`.
    #[must_use]
    pub fn proximity_alert_radius(mut self, meters: i64) -> Self {
        self.shared.set("proximity_alert_radius", meters);
        self
    }

    /// A payload value: `getPayloadValue`.
    #[must_use]
    pub fn get_payload_value(&self, key: &str) -> Option<Value> {
        self.shared.payload.get(key).cloned()
    }

    /// The request parameters: `toArray`.
    #[must_use]
    pub fn to_array(&self) -> Map<String, Value> {
        self.shared.payload.clone()
    }

    shared_methods!();
}
